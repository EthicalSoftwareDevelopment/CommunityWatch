//! Composition of the libp2p behaviours used by a CommunityWatch node.

use libp2p::{gossipsub, identify, identity::Keypair, kad, mdns, ping, swarm::NetworkBehaviour};

use crate::{DhtMode, MeshConfig};

/// The composed libp2p behaviours for a CommunityWatch node.
#[derive(NetworkBehaviour)]
pub(crate) struct Behaviour {
    pub(crate) gossipsub: gossipsub::Behaviour,
    pub(crate) kad: kad::Behaviour<kad::store::MemoryStore>,
    pub(crate) mdns: mdns::tokio::Behaviour,
    pub(crate) identify: identify::Behaviour,
    pub(crate) ping: ping::Behaviour,
}

/// Build the behaviour stack for a node.
///
/// mDNS is always constructed (so the field is never `None`); discovery is
/// effectively inert when [`MeshConfig::enable_mdns`] is false because the
/// swarm loop ignores its events. (A future refinement can skip its creation.)
pub(crate) fn build(
    key: &Keypair,
    config: &MeshConfig,
) -> Result<Behaviour, Box<dyn std::error::Error + Send + Sync>> {
    let peer_id = key.public().to_peer_id();

    // Tuned for small suburb networks (a handful of peers, not a global mesh):
    // flood-publish guarantees delivery when the mesh is below its target size.
    let mut gs_config = gossipsub::ConfigBuilder::default();
    gs_config
        .mesh_n_low(1)
        .mesh_n(2)
        .mesh_n_high(4)
        .mesh_outbound_min(0)
        .flood_publish(true)
        .validation_mode(gossipsub::ValidationMode::Strict);
    let gossipsub = gossipsub::Behaviour::new(
        gossipsub::MessageAuthenticity::Signed(key.clone()),
        gs_config
            .build()
            .map_err(|e| format!("gossipsub config invalid: {e}"))?,
    )
    .map_err(|e| format!("gossipsub init failed: {e}"))?;

    let store = kad::store::MemoryStore::new(peer_id);
    let mut kad_config = kad::Config::default();
    kad_config.set_protocol_names(vec![libp2p::StreamProtocol::new(
        communitywatch_core::topic::KAD_PROTOCOL_ID,
    )]);
    let mut kad = kad::Behaviour::with_config(peer_id, store, kad_config);
    kad.set_mode(Some(match config.dht_mode {
        DhtMode::Client => kad::Mode::Client,
        DhtMode::Server => kad::Mode::Server,
    }));

    let mdns = mdns::tokio::Behaviour::new(mdns::Config::default(), peer_id)?;
    let identify = identify::Behaviour::new(identify::Config::new(
        config.identify_protocol.clone(),
        key.public(),
    ));
    let ping = ping::Behaviour::new(ping::Config::new());

    Ok(Behaviour {
        gossipsub,
        kad,
        mdns,
        identify,
        ping,
    })
}
