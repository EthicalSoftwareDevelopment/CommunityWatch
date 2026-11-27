//! The running mesh node: command/event API over a background libp2p swarm.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::StreamExt;
use libp2p::{
    gossipsub, identify, kad, mdns, noise, swarm::SwarmEvent, tcp, yamux, Multiaddr, PeerId, Swarm,
};
use tokio::sync::mpsc;
use tokio::sync::{broadcast, oneshot};
use tokio::task::JoinHandle;

use crate::behaviour::{self, Behaviour, BehaviourEvent};
use crate::{MeshConfig, MeshError, MeshResult};

/// State shared between the swarm task and the handle, so a late caller can
/// observe facts that already happened (listening address, connected peers,
/// DHT values, recent gossip) without racing the broadcast channel.
#[derive(Default)]
struct SharedState {
    listen_addrs: Vec<Multiaddr>,
    connected: Vec<PeerId>,
    dht_values: HashMap<Vec<u8>, Vec<Vec<u8>>>,
    subscribed: Vec<(PeerId, String)>,
    gossip: Vec<(String, PeerId, Vec<u8>)>,
}

/// How many recent gossip messages to retain for late callers.
const GOSSIP_HISTORY: usize = 64;

/// Events emitted by a running mesh node.
#[derive(Clone, Debug)]
pub enum MeshEvent {
    /// The node began listening on an address.
    Listening(Multiaddr),
    /// A peer was found via mDNS.
    Discovered { peer: PeerId, addr: Multiaddr },
    /// A connection to a peer was established.
    Connected(PeerId),
    /// A connection to a peer was closed.
    Disconnected(PeerId),
    /// A message was received on a GossipSub topic.
    Gossip {
        /// The topic the message was published to.
        topic: String,
        /// The peer that originated the message.
        from: PeerId,
        /// The raw message payload.
        data: Vec<u8>,
    },
    /// A peer subscribed to a topic (GossipSub).
    Subscribed {
        /// The subscribing peer.
        peer: PeerId,
        /// The topic it subscribed to.
        topic: String,
    },
    /// Records for a DHT key were retrieved.
    DhtValue {
        /// The DHT key that was queried.
        key: Vec<u8>,
        /// The values found so far.
        values: Vec<Vec<u8>>,
    },
}

/// Internal commands sent to the swarm task.
enum Command {
    Listen(Multiaddr, oneshot::Sender<MeshResult<()>>),
    Dial(Multiaddr, oneshot::Sender<MeshResult<()>>),
    Subscribe(String, oneshot::Sender<MeshResult<()>>),
    Publish {
        topic: String,
        data: Vec<u8>,
        ack: oneshot::Sender<MeshResult<()>>,
    },
    DhtPut {
        key: Vec<u8>,
        value: Vec<u8>,
        ack: oneshot::Sender<MeshResult<()>>,
    },
    DhtGet {
        key: Vec<u8>,
        ack: oneshot::Sender<MeshResult<()>>,
    },
    AddAddress(PeerId, Multiaddr, oneshot::Sender<MeshResult<()>>),
    Shutdown,
}

/// What the select! in the swarm loop produced.
#[allow(clippy::large_enum_variant)]
enum Select {
    Cmd(Option<Command>),
    Swarm(Option<SwarmEvent<BehaviourEvent>>),
}

/// A handle to a running libp2p mesh node.
pub struct Mesh {
    local_peer_id: PeerId,
    cmd_tx: mpsc::UnboundedSender<Command>,
    events_tx: broadcast::Sender<MeshEvent>,
    state: Arc<Mutex<SharedState>>,
    task: JoinHandle<()>,
}

impl Mesh {
    /// Start a mesh node with the given configuration.
    pub fn start(config: MeshConfig) -> MeshResult<Self> {
        let keypair = libp2p::identity::Keypair::generate_ed25519();
        let local_peer_id = keypair.public().to_peer_id();
        let enable_mdns = config.enable_mdns;

        let mut swarm = libp2p::SwarmBuilder::with_existing_identity(keypair)
            .with_tokio()
            .with_tcp(
                tcp::Config::default(),
                noise::Config::new,
                yamux::Config::default,
            )
            .map_err(|e| MeshError::Transport(e.to_string()))?
            .with_behaviour(|key| behaviour::build(key, &config))
            .map_err(|e| MeshError::Transport(e.to_string()))?
            .build();

        let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<Command>();
        let (events_tx, _) = broadcast::channel::<MeshEvent>(512);
        let ev = events_tx.clone();
        let state = Arc::new(Mutex::new(SharedState::default()));
        let shared = Arc::clone(&state);

        let task = tokio::spawn(async move {
            loop {
                let selected = tokio::select! {
                    cmd = cmd_rx.recv() => Select::Cmd(cmd),
                    event = swarm.next() => Select::Swarm(event),
                };

                // All swarm mutation happens here, after the select has dropped
                // its futures, so there is no borrow conflict.
                match selected {
                    Select::Cmd(None) | Select::Swarm(None) => return,
                    Select::Cmd(Some(Command::Shutdown)) => return,
                    Select::Cmd(Some(cmd)) => handle_command(cmd, &mut swarm, &shared),
                    Select::Swarm(Some(event)) => {
                        handle_event(event, &mut swarm, &ev, &shared, enable_mdns)
                    }
                }
            }
        });

        Ok(Self {
            local_peer_id,
            cmd_tx,
            events_tx,
            state,
            task,
        })
    }

    /// This node's libp2p peer id.
    pub fn local_peer_id(&self) -> PeerId {
        self.local_peer_id
    }

    /// Subscribe to mesh events.
    pub fn subscribe(&self) -> broadcast::Receiver<MeshEvent> {
        self.events_tx.subscribe()
    }
}

/// Apply a command to the swarm.
fn handle_command(cmd: Command, swarm: &mut Swarm<Behaviour>, shared: &Arc<Mutex<SharedState>>) {
    match cmd {
        Command::Listen(addr, ack) => {
            let result = swarm
                .listen_on(addr)
                .map(|_| ())
                .map_err(|e| MeshError::Transport(e.to_string()));
            let _ = ack.send(result);
        }
        Command::Dial(addr, ack) => {
            let result = swarm
                .dial(addr)
                .map(|_| ())
                .map_err(|e| MeshError::Dial(e.to_string()));
            let _ = ack.send(result);
        }
        Command::Subscribe(topic, ack) => {
            let ident = gossipsub::IdentTopic::new(topic);
            let result = swarm
                .behaviour_mut()
                .gossipsub
                .subscribe(&ident)
                .map(|_| ())
                .map_err(|e| MeshError::Transport(format!("gossipsub subscribe: {e}")));
            let _ = ack.send(result);
        }
        Command::Publish { topic, data, ack } => {
            let ident = gossipsub::IdentTopic::new(topic);
            let result = swarm
                .behaviour_mut()
                .gossipsub
                .publish(ident, data)
                .map(|_| ())
                .map_err(|e| MeshError::Transport(format!("gossipsub publish: {e}")));
            let _ = ack.send(result);
        }
        Command::DhtPut { key, value, ack } => {
            shared.lock().unwrap().dht_values.remove(&key);
            let record = kad::Record::new(kad::RecordKey::new(&key), value);
            let result = swarm
                .behaviour_mut()
                .kad
                .put_record(record, kad::Quorum::One)
                .map(|_| ())
                .map_err(|e| MeshError::Transport(format!("kad put: {e}")));
            let _ = ack.send(result);
        }
        Command::DhtGet { key, ack } => {
            shared.lock().unwrap().dht_values.remove(&key);
            let _ = swarm
                .behaviour_mut()
                .kad
                .get_record(kad::RecordKey::new(&key));
            let _ = ack.send(Ok(()));
        }
        Command::AddAddress(peer, addr, ack) => {
            swarm.behaviour_mut().kad.add_address(&peer, addr);
            let _ = ack.send(Ok(()));
        }
        Command::Shutdown => {}
    }
}

/// React to a swarm event, updating shared state and broadcasting domain events.
fn handle_event(
    event: SwarmEvent<BehaviourEvent>,
    swarm: &mut Swarm<Behaviour>,
    ev: &broadcast::Sender<MeshEvent>,
    shared: &Arc<Mutex<SharedState>>,
    enable_mdns: bool,
) {
    match event {
        SwarmEvent::NewListenAddr { address, .. } => {
            shared.lock().unwrap().listen_addrs.push(address.clone());
            let _ = ev.send(MeshEvent::Listening(address));
        }
        SwarmEvent::ConnectionEstablished { peer_id, .. } => {
            shared.lock().unwrap().connected.push(peer_id);
            let _ = ev.send(MeshEvent::Connected(peer_id));
        }
        SwarmEvent::ConnectionClosed { peer_id, .. } => {
            shared.lock().unwrap().connected.retain(|p| *p != peer_id);
            let _ = ev.send(MeshEvent::Disconnected(peer_id));
        }
        SwarmEvent::Behaviour(BehaviourEvent::Mdns(mdns::Event::Discovered(list))) => {
            if !enable_mdns {
                return;
            }
            for (peer, addr) in list {
                let _ = ev.send(MeshEvent::Discovered {
                    peer,
                    addr: addr.clone(),
                });
                swarm.behaviour_mut().kad.add_address(&peer, addr.clone());
                let _ = swarm.dial(addr);
            }
        }
        SwarmEvent::Behaviour(BehaviourEvent::Identify(identify::Event::Received {
            peer_id,
            info,
            ..
        })) => {
            for addr in info.listen_addrs {
                swarm.behaviour_mut().kad.add_address(&peer_id, addr);
            }
        }
        SwarmEvent::Behaviour(BehaviourEvent::Gossipsub(gossipsub::Event::Message {
            message,
            propagation_source,
            ..
        })) => {
            let from = message.source.unwrap_or(propagation_source);
            let topic = message.topic.into_string();
            {
                let mut state = shared.lock().unwrap();
                state
                    .gossip
                    .push((topic.clone(), from, message.data.clone()));
                let len = state.gossip.len();
                if len > GOSSIP_HISTORY {
                    state.gossip.drain(0..len - GOSSIP_HISTORY);
                }
            }
            let _ = ev.send(MeshEvent::Gossip {
                topic,
                from,
                data: message.data,
            });
        }
        SwarmEvent::Behaviour(BehaviourEvent::Gossipsub(gossipsub::Event::Subscribed {
            peer_id,
            topic,
        })) => {
            let topic = topic.into_string();
            shared
                .lock()
                .unwrap()
                .subscribed
                .push((peer_id, topic.clone()));
            let _ = ev.send(MeshEvent::Subscribed {
                peer: peer_id,
                topic,
            });
        }
        SwarmEvent::Behaviour(BehaviourEvent::Kad(kad::Event::OutboundQueryProgressed {
            result:
                kad::QueryResult::GetRecord(Ok(kad::GetRecordOk::FoundRecord(kad::PeerRecord {
                    record,
                    ..
                }))),
            ..
        })) => {
            let key = record.key.to_vec();
            let values = {
                let mut state = shared.lock().unwrap();
                let entry = state.dht_values.entry(key.clone()).or_default();
                entry.push(record.value.clone());
                entry.clone()
            };
            let _ = ev.send(MeshEvent::DhtValue { key, values });
        }
        _ => {}
    }
}

impl Mesh {
    /// Begin listening on `addr` (use port `0` for an ephemeral port).
    pub async fn listen_on(&self, addr: Multiaddr) -> MeshResult<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(Command::Listen(addr, tx))
            .map_err(|_| MeshError::Stopped)?;
        rx.await.map_err(|_| MeshError::Stopped)?
    }

    /// Dial a peer at `addr`.
    pub async fn dial(&self, addr: Multiaddr) -> MeshResult<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(Command::Dial(addr, tx))
            .map_err(|_| MeshError::Stopped)?;
        rx.await.map_err(|_| MeshError::Stopped)?
    }

    /// Subscribe to a GossipSub topic.
    pub async fn subscribe_topic(&self, topic: impl Into<String>) -> MeshResult<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(Command::Subscribe(topic.into(), tx))
            .map_err(|_| MeshError::Stopped)?;
        rx.await.map_err(|_| MeshError::Stopped)?
    }

    /// Publish `data` to a GossipSub topic.
    pub async fn publish(&self, topic: impl Into<String>, data: Vec<u8>) -> MeshResult<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(Command::Publish {
                topic: topic.into(),
                data,
                ack: tx,
            })
            .map_err(|_| MeshError::Stopped)?;
        rx.await.map_err(|_| MeshError::Stopped)?
    }

    /// Store a value on the DHT under `key` (bulletin-board `PutValue`).
    pub async fn dht_put(&self, key: Vec<u8>, value: Vec<u8>) -> MeshResult<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(Command::DhtPut {
                key,
                value,
                ack: tx,
            })
            .map_err(|_| MeshError::Stopped)?;
        rx.await.map_err(|_| MeshError::Stopped)?
    }

    /// Query the DHT for a key (bulletin-board `GetValue`); results arrive as
    /// [`MeshEvent::DhtValue`] events (or via [`Mesh::wait_dht_value`]).
    pub async fn dht_get(&self, key: Vec<u8>) -> MeshResult<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(Command::DhtGet { key, ack: tx })
            .map_err(|_| MeshError::Stopped)?;
        rx.await.map_err(|_| MeshError::Stopped)?
    }

    /// Register a peer's address with the Kademlia routing table.
    ///
    /// Required for bootstrap / relay peers (and for deterministic tests), since
    /// Kademlia only queries peers it knows about.
    pub async fn add_dht_address(&self, peer: PeerId, addr: Multiaddr) -> MeshResult<()> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(Command::AddAddress(peer, addr, tx))
            .map_err(|_| MeshError::Stopped)?;
        rx.await.map_err(|_| MeshError::Stopped)?
    }

    /// Wait (up to 15s) for the node to report a listening address.
    pub async fn wait_listen_addr(&self) -> MeshResult<Multiaddr> {
        self.wait_listen_addr_within(Duration::from_secs(15)).await
    }

    /// Wait (up to `timeout`) for the node to report a listening address.
    pub async fn wait_listen_addr_within(&self, timeout: Duration) -> MeshResult<Multiaddr> {
        self.wait_for(
            timeout,
            |s| s.listen_addrs.last().cloned(),
            |e| match e {
                MeshEvent::Listening(a) => Some(a.clone()),
                _ => None,
            },
        )
        .await
    }

    /// Wait (up to 15s) for a peer connection to be established.
    pub async fn wait_connected(&self) -> MeshResult<PeerId> {
        self.wait_for(
            Duration::from_secs(15),
            |s| s.connected.last().copied(),
            |e| match e {
                MeshEvent::Connected(p) => Some(*p),
                _ => None,
            },
        )
        .await
    }

    /// Wait (up to 15s) for a message on `topic`, returning its origin and data.
    pub async fn wait_gossip(&self, topic: &str) -> MeshResult<(PeerId, Vec<u8>)> {
        self.wait_for(
            Duration::from_secs(15),
            |s| {
                s.gossip
                    .iter()
                    .rev()
                    .find(|(t, _, _)| t.as_str() == topic)
                    .map(|(_, peer, data)| (*peer, data.clone()))
            },
            |e| match e {
                MeshEvent::Gossip {
                    topic: t,
                    from,
                    data,
                } if t.as_str() == topic => Some((*from, data.clone())),
                _ => None,
            },
        )
        .await
    }

    /// Wait (up to 15s) for a peer to subscribe to `topic`.
    pub async fn wait_subscribed(&self, topic: &str) -> MeshResult<PeerId> {
        self.wait_for(
            Duration::from_secs(15),
            |s| {
                s.subscribed
                    .iter()
                    .rev()
                    .find(|(_, t)| t.as_str() == topic)
                    .map(|(peer, _)| *peer)
            },
            |e| match e {
                MeshEvent::Subscribed { peer, topic: t } if t.as_str() == topic => Some(*peer),
                _ => None,
            },
        )
        .await
    }

    /// Wait (up to 15s) for DHT values for `key`.
    pub async fn wait_dht_value(&self, key: &[u8]) -> MeshResult<Vec<Vec<u8>>> {
        self.wait_for(
            Duration::from_secs(15),
            |s| match s.dht_values.get(key) {
                Some(v) if !v.is_empty() => Some(v.clone()),
                _ => None,
            },
            |e| match e {
                MeshEvent::DhtValue { key: k, values } if k.as_slice() == key => {
                    Some(values.clone())
                }
                _ => None,
            },
        )
        .await
    }

    async fn wait_for<T>(
        &self,
        timeout: Duration,
        snapshot: impl Fn(&SharedState) -> Option<T>,
        mut predicate: impl FnMut(&MeshEvent) -> Option<T>,
    ) -> MeshResult<T> {
        // Subscribe *before* checking the snapshot so no event can slip through
        // the gap between "already happened" and "will be broadcast".
        let mut rx = self.events_tx.subscribe();
        if let Some(value) = snapshot(&self.state.lock().unwrap()) {
            return Ok(value);
        }
        let fut = async move {
            loop {
                match rx.recv().await {
                    Ok(event) => {
                        if let Some(value) = predicate(&event) {
                            return Ok(value);
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return Err(MeshError::Stopped),
                }
            }
        };
        tokio::time::timeout(timeout, fut)
            .await
            .map_err(|_| MeshError::Timeout)?
    }

    /// Stop the node and wait for its task to finish.
    pub async fn shutdown(self) {
        let _ = self.cmd_tx.send(Command::Shutdown);
        let _ = self.task.await;
    }
}
