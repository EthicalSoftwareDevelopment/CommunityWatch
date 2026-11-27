//! # communitywatch-net
//!
//! The libp2p mesh transport for CommunityWatch.
//!
//! Phase 1 scope: a real libp2p swarm composed of
//!
//! * **TCP + Noise + Yamux** transport,
//! * **mDNS** for zero-config LAN discovery,
//! * **GossipSub** for real-time suburb alert broadcast,
//! * **Kademlia** (protocol `/suburb-watch/kad/1.0.0`) for the decentralized
//!   bulletin board (`put` / `get`),
//! * **identify** + **ping** for liveness.
//!
//! The swarm runs on a background task; callers interact through a small
//! command/event API ([`Mesh`]) that works from the anchor binary and the
//! Android FFI layer alike.
//!
//! ## Known issues (Phase 1 hardening)
//!
//! * Registering a peer with the Kademlia routing table via
//!   [`Mesh::add_dht_address`] can stop GossipSub from establishing that same
//!   peer (observed: GossipSub peer count going `1 -> 0` in local tests).
//!   Current guidance: connect via [`Mesh::dial`] and let `identify` populate
//!   Kademlia; call `add_dht_address` only where a node genuinely depends on
//!   kad (anchor / relay) and verify GossipSub independently. Root cause TBD.
//! * `identify` does not advertise loopback listen addresses, so loopback tests
//!   must seed Kademlia addresses explicitly.

#![forbid(unsafe_code)]

mod behaviour;
mod mesh;

pub use mesh::{Mesh, MeshEvent};

// Re-export the libp2p types that appear in the public API so callers (tests,
// the FFI crate, the anchor binary) can name them without depending on libp2p.
pub use libp2p::{Multiaddr, PeerId};

/// Errors returned by the mesh layer.
#[derive(Debug, thiserror::Error)]
pub enum MeshError {
    /// The transport could not be constructed or an operation failed.
    #[error("transport error: {0}")]
    Transport(String),
    /// A dial could not be started.
    #[error("dial failed: {0}")]
    Dial(String),
    /// The background node task has stopped.
    #[error("node task has stopped")]
    Stopped,
    /// Timed out waiting for a mesh event.
    #[error("timed out waiting for a mesh event")]
    Timeout,
}

/// Convenience alias for mesh results.
pub type MeshResult<T> = Result<T, MeshError>;

/// Whether the local Kademlia node participates in routing for the network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DhtMode {
    /// Phones: query and receive records without serving routing traffic.
    Client,
    /// Anchor nodes: serve DHT lookups for the suburb.
    Server,
}

/// Configuration for a mesh node.
#[derive(Clone, Debug)]
pub struct MeshConfig {
    /// Identify protocol version string.
    pub identify_protocol: String,
    /// Whether to enable mDNS LAN discovery.
    pub enable_mdns: bool,
    /// Kademlia operating mode.
    pub dht_mode: DhtMode,
}

impl Default for MeshConfig {
    fn default() -> Self {
        Self {
            identify_protocol: "/communitywatch/1.0.0".to_string(),
            enable_mdns: true,
            dht_mode: DhtMode::Client,
        }
    }
}
