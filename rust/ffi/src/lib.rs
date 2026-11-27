//! # communitywatch-ffi
//!
//! UniFFI surface that exposes the CommunityWatch P2P core to Kotlin (Android)
//! and Swift (iOS, later). The generated Kotlin lives in
//! `android/app/src/main/java/uniffi/communitywatch/` and is produced by the
//! `uniffi-bindgen` binary (see `src/bin/uniffi-bindgen.rs`).
//!
//! The high-level networking surface (start/stop the libp2p node, subscribe to
//! alerts) is added on top of `communitywatch-net` in task 0.10; this crate
//! already exposes identity, topic derivation, and the signed alert/record
//! primitives so the Android layer can be built and tested end-to-end.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::time::Duration;

use communitywatch_core::alert::{self, AlertRequest, AlertType};
use communitywatch_core::identity::Identity;
use communitywatch_core::record::{RecordKind, SignedRecord};
use communitywatch_core::topic;
use communitywatch_net::{DhtMode, Mesh, MeshConfig, MeshEvent};

uniffi::setup_scaffolding!();

/// Errors surfaced across the FFI boundary.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    /// A caller-supplied value was invalid.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// The underlying core returned an error.
    #[error("core error: {0}")]
    Core(String),
}

impl From<communitywatch_core::CoreError> for FfiError {
    fn from(e: communitywatch_core::CoreError) -> Self {
        FfiError::Core(e.to_string())
    }
}

/// The DHT operating mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum NodeMode {
    /// Phone node (client mode).
    Client,
    /// Anchor / relay node (server mode).
    Server,
}

/// The kind of alert to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AlertKind {
    /// Emergency panic.
    Panic,
    /// Non-emergency report.
    Report,
    /// Patrol check-in.
    PatrolCheckin,
}

impl From<AlertKind> for AlertType {
    fn from(k: AlertKind) -> Self {
        match k {
            AlertKind::Panic => AlertType::Panic,
            AlertKind::Report => AlertType::Report,
            AlertKind::PatrolCheckin => AlertType::PatrolCheckin,
        }
    }
}

/// Configuration for a suburb node.
#[derive(Debug, Clone, uniffi::Record)]
pub struct SuburbConfig {
    /// Stable suburb identifier (e.g. "melville-jhb").
    pub suburb_id: String,
    /// The shared suburb secret (exchanged out-of-band).
    pub secret: Vec<u8>,
    /// Client (phone) or Server (anchor) mode.
    pub mode: NodeMode,
    /// Bootstrap/relay multiaddrs to dial on startup.
    pub bootstrap_peers: Vec<String>,
    /// Whether to enable mDNS LAN discovery.
    pub enable_mdns: bool,
}

/// A node's identity plus its suburb membership, exposed to the platform layer.
#[derive(uniffi::Object)]
pub struct WatchNode {
    identity: Identity,
    mode: NodeMode,
    gossip_topic: String,
    provider_key: Vec<u8>,
}

#[uniffi::export]
impl WatchNode {
    /// Create a node from a suburb configuration, generating a fresh identity.
    #[uniffi::constructor]
    pub fn new(config: SuburbConfig) -> Arc<Self> {
        let identity = Identity::generate();
        let gossip_topic = topic::gossip_topic(&config.suburb_id, &config.secret);
        let provider_key = topic::provider_key(&config.suburb_id, &config.secret);
        Arc::new(Self {
            identity,
            mode: config.mode,
            gossip_topic,
            provider_key,
        })
    }

    /// This node's peer id.
    pub fn peer_id(&self) -> String {
        self.identity.peer_id().to_string()
    }

    /// The node's operating mode.
    pub fn mode(&self) -> NodeMode {
        self.mode
    }

    /// The suburb's gossip topic id.
    pub fn gossip_topic(&self) -> String {
        self.gossip_topic.clone()
    }

    /// The DHT provider key for this suburb.
    pub fn provider_key(&self) -> Vec<u8> {
        self.provider_key.clone()
    }

    /// Build and sign an alert, returning protobuf bytes ready for the wire.
    pub fn create_alert(
        &self,
        kind: AlertKind,
        latitude: f64,
        longitude: f64,
        text: Option<String>,
        nonce: u64,
    ) -> Vec<u8> {
        let request = AlertRequest {
            alert_type: kind.into(),
            latitude,
            longitude,
            timestamp_ms: communitywatch_core::now_ms(),
            text,
            voice_clip_cid: None,
        };
        alert::encode(&alert::create_alert(&self.identity, request, nonce))
    }

    /// Verify an alert received from the network.
    pub fn verify_alert(&self, bytes: Vec<u8>) -> Result<(), FfiError> {
        let alert = alert::decode(&bytes)?;
        alert::verify_alert(&alert)?;
        Ok(())
    }

    /// Build and sign a bulletin-board record, returning protobuf bytes.
    pub fn create_record(
        &self,
        namespace: String,
        id: String,
        payload: Vec<u8>,
        ttl_seconds: u64,
        lamport: u64,
    ) -> Result<Vec<u8>, FfiError> {
        let key = topic::bulletin_key(&namespace, &id);
        let record = SignedRecord::new(
            RecordKind::ActiveIncident,
            key,
            payload,
            ttl_seconds,
            lamport,
            communitywatch_core::now_ms(),
            &self.identity,
        )?;
        Ok(record.encode())
    }

    /// Verify a bulletin-board record received from the network.
    pub fn verify_record(&self, bytes: Vec<u8>) -> Result<(), FfiError> {
        let record = SignedRecord::decode(&bytes)?;
        record.verify()?;
        Ok(())
    }
}

/// A mesh event flattened for the FFI boundary.
#[derive(Debug, Clone, uniffi::Record)]
pub struct MeshEventRecord {
    /// One of `"listening"`, `"discovered"`, `"connected"`, `"disconnected"`,
    /// `"subscribed"`, `"gossip"`, `"dht-value"`.
    pub kind: String,
    /// The peer involved, if any.
    pub peer_id: Option<String>,
    /// The address involved, if any.
    pub address: Option<String>,
    /// The topic involved, if any (gossip / subscription events).
    pub topic: Option<String>,
    /// Raw payload for a `"gossip"` event.
    pub data: Option<Vec<u8>>,
    /// DHT key for a `"dht-value"` event.
    pub key: Option<Vec<u8>>,
    /// DHT values for a `"dht-value"` event.
    pub values: Vec<Vec<u8>>,
}

fn flatten_event(event: MeshEvent) -> MeshEventRecord {
    fn base(kind: &str) -> MeshEventRecord {
        MeshEventRecord {
            kind: kind.to_string(),
            peer_id: None,
            address: None,
            topic: None,
            data: None,
            key: None,
            values: Vec::new(),
        }
    }

    match event {
        MeshEvent::Listening(addr) => MeshEventRecord {
            address: Some(addr.to_string()),
            ..base("listening")
        },
        MeshEvent::Discovered { peer, addr } => MeshEventRecord {
            peer_id: Some(peer.to_string()),
            address: Some(addr.to_string()),
            ..base("discovered")
        },
        MeshEvent::Connected(peer) => MeshEventRecord {
            peer_id: Some(peer.to_string()),
            ..base("connected")
        },
        MeshEvent::Disconnected(peer) => MeshEventRecord {
            peer_id: Some(peer.to_string()),
            ..base("disconnected")
        },
        MeshEvent::Subscribed { peer, topic } => MeshEventRecord {
            peer_id: Some(peer.to_string()),
            topic: Some(topic),
            ..base("subscribed")
        },
        MeshEvent::Gossip { topic, from, data } => MeshEventRecord {
            peer_id: Some(from.to_string()),
            topic: Some(topic),
            data: Some(data),
            ..base("gossip")
        },
        MeshEvent::DhtValue { key, values } => MeshEventRecord {
            key: Some(key),
            values,
            ..base("dht-value")
        },
    }
}

/// A running libp2p suburb node, exposed to the platform layer.
///
/// Owns a dedicated tokio runtime that drives the [`Mesh`] swarm task. Events
/// are delivered by polling [`SuburbNode::poll_event`] from a background
/// coroutine on the Kotlin side — a simple, callback-free bridge.
#[derive(uniffi::Object)]
pub struct SuburbNode {
    runtime: tokio::runtime::Runtime,
    mesh: Mesh,
    gossip_topic: String,
    events: tokio::sync::Mutex<tokio::sync::broadcast::Receiver<MeshEvent>>,
}

#[uniffi::export]
impl SuburbNode {
    /// Start a node for the given suburb.
    #[uniffi::constructor]
    pub fn start(config: SuburbConfig) -> Result<Arc<Self>, FfiError> {
        let gossip_topic = topic::gossip_topic(&config.suburb_id, &config.secret);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| FfiError::Core(e.to_string()))?;

        let mesh = {
            let _guard = runtime.enter();
            Mesh::start(MeshConfig {
                identify_protocol: "/communitywatch/1.0.0".to_string(),
                enable_mdns: config.enable_mdns,
                dht_mode: match config.mode {
                    NodeMode::Client => DhtMode::Client,
                    NodeMode::Server => DhtMode::Server,
                },
            })
            .map_err(|e| FfiError::Core(e.to_string()))?
        };

        let events = tokio::sync::Mutex::new(mesh.subscribe());

        for addr in &config.bootstrap_peers {
            if let Ok(parsed) = addr.parse() {
                let _ = runtime.block_on(mesh.dial(parsed));
            }
        }

        Ok(Arc::new(Self {
            runtime,
            mesh,
            gossip_topic,
            events,
        }))
    }

    /// This node's libp2p peer id.
    pub fn local_peer_id(&self) -> String {
        self.mesh.local_peer_id().to_string()
    }

    /// The suburb's gossip topic id.
    pub fn gossip_topic(&self) -> String {
        self.gossip_topic.clone()
    }

    /// Begin listening on the given multiaddr (e.g. `/ip4/0.0.0.0/tcp/0`).
    pub fn listen(&self, addr: String) -> Result<(), FfiError> {
        let parsed = addr
            .parse()
            .map_err(|e| FfiError::Invalid(format!("{e}")))?;
        self.runtime
            .block_on(self.mesh.listen_on(parsed))
            .map_err(|e| FfiError::Core(e.to_string()))
    }

    /// Dial the peer at the given multiaddr.
    pub fn dial(&self, addr: String) -> Result<(), FfiError> {
        let parsed = addr
            .parse()
            .map_err(|e| FfiError::Invalid(format!("{e}")))?;
        self.runtime
            .block_on(self.mesh.dial(parsed))
            .map_err(|e| FfiError::Core(e.to_string()))
    }

    /// Block up to `timeout_ms` for the next mesh event, or return `None`.
    pub fn poll_event(&self, timeout_ms: u64) -> Option<MeshEventRecord> {
        self.runtime.block_on(async {
            let mut rx = self.events.lock().await;
            match tokio::time::timeout(Duration::from_millis(timeout_ms), rx.recv()).await {
                Ok(Ok(event)) => Some(flatten_event(event)),
                _ => None,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> SuburbConfig {
        SuburbConfig {
            suburb_id: "melville-jhb".into(),
            secret: b"secret".to_vec(),
            mode: NodeMode::Client,
            bootstrap_peers: vec![],
            enable_mdns: false,
        }
    }

    #[test]
    fn node_reports_stable_topic() {
        let node = WatchNode::new(config());
        assert!(node.gossip_topic().starts_with("/suburb-watch/gossip/"));
        assert_eq!(node.mode(), NodeMode::Client);
        assert_eq!(node.provider_key().len(), 32);
    }

    #[test]
    fn alert_roundtrips_through_the_ffi() {
        let node = WatchNode::new(config());
        let bytes = node.create_alert(AlertKind::Panic, -26.2, 28.0, Some("help".into()), 1);
        node.verify_alert(bytes).expect("valid alert");
    }

    #[test]
    fn tampered_alert_is_rejected() {
        let node = WatchNode::new(config());
        let mut bytes = node.create_alert(AlertKind::Panic, -26.2, 28.0, None, 1);
        let last = bytes.len() - 1;
        bytes[last] ^= 0xFF;
        assert!(node.verify_alert(bytes).is_err());
    }

    #[test]
    fn record_roundtrips_through_the_ffi() {
        let node = WatchNode::new(config());
        let bytes = node
            .create_record(
                "incident".into(),
                "abc".into(),
                b"payload".to_vec(),
                3600,
                1,
            )
            .expect("record");
        node.verify_record(bytes).expect("valid record");
    }

    fn wait_for_kind(node: &SuburbNode, kind: &str) -> Option<String> {
        for _ in 0..50 {
            if let Some(event) = node.poll_event(1_000) {
                if event.kind == kind {
                    return event.address.or(event.peer_id);
                }
            }
        }
        None
    }

    #[test]
    fn suburb_node_starts_and_reports_identity() {
        let node = SuburbNode::start(config()).expect("start node");
        assert!(!node.local_peer_id().is_empty());
        assert!(node.gossip_topic().starts_with("/suburb-watch/gossip/"));
    }

    #[test]
    fn two_suburb_nodes_connect_over_loopback() {
        let a = SuburbNode::start(config()).expect("start A");
        a.listen("/ip4/127.0.0.1/tcp/0".into()).expect("listen");
        let addr = wait_for_kind(&a, "listening").expect("listening event");

        let b = SuburbNode::start(config()).expect("start B");
        b.dial(addr).expect("dial");

        let connected_peer = wait_for_kind(&b, "connected").expect("connected event");
        assert_eq!(connected_peer, a.local_peer_id());
    }
}
