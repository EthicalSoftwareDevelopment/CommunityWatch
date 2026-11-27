//! Node configuration and the abstract Node interface.
//!
//! This module currently defines the *configuration* that keeps the P2P core
//! within a 3 GB Android device's memory budget, plus a small trait that the
//! future `rust-libp2p`-backed runtime will implement. The concrete swarm lives
//! in a later milestone (ARCHITECTURE.md §2.2); everything here is pure and
//! unit-testable today.

/// Whether the local DHT participates in routing for the wider network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DhtMode {
    /// Phones: look up and receive records without serving routing traffic.
    Client,
    /// Anchor nodes: serve DHT lookups for the suburb.
    Server,
}

/// Resource-conscious node configuration.
///
/// The numeric defaults are deliberately conservative — they encode the
/// constraints agreed for 3 GB RAM Android devices (see GAP analysis: peer
/// connection cap, gossip mesh cap, DHT routing-table cap).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeConfig {
    /// DHT operating mode.
    pub mode: DhtMode,
    /// Hard cap on simultaneously-open libp2p connections.
    pub max_connections: usize,
    /// Target GossipSub mesh degree per topic.
    pub gossip_mesh_target: usize,
    /// Cap on entries retained in the Kademlia routing table.
    pub max_routing_table_entries: usize,
    /// Bootstrap / relay multiaddrs the node dials on startup.
    pub bootstrap_peers: Vec<String>,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self::mobile()
    }
}

impl NodeConfig {
    /// The default configuration for a phone node.
    pub fn mobile() -> Self {
        Self {
            mode: DhtMode::Client,
            max_connections: 20,
            gossip_mesh_target: 4,
            max_routing_table_entries: 50,
            bootstrap_peers: Vec::new(),
        }
    }

    /// The default configuration for an anchor (relay) node.
    pub fn anchor() -> Self {
        Self {
            mode: DhtMode::Server,
            max_connections: 512,
            gossip_mesh_target: 8,
            max_routing_table_entries: 4096,
            bootstrap_peers: Vec::new(),
        }
    }

    /// Add a bootstrap multiaddr, returning `self` for chaining.
    pub fn with_bootstrap(mut self, addr: impl Into<String>) -> Self {
        self.bootstrap_peers.push(addr.into());
        self
    }
}

/// The abstract P2P node used by the platform layers (Android / anchor binary).
///
/// The in-memory test double and the eventual libp2p implementation both
/// satisfy this trait, keeping the domain layer decoupled from the transport.
pub trait Node {
    /// This node's peer id.
    fn peer_id(&self) -> &crate::identity::PeerId;

    /// The configuration this node was started with.
    fn config(&self) -> &NodeConfig;

    /// Number of currently-open peer connections.
    fn connection_count(&self) -> usize;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_defaults_are_conservative() {
        let cfg = NodeConfig::mobile();
        assert_eq!(cfg.mode, DhtMode::Client);
        assert!(
            cfg.max_connections <= 25,
            "phone connection cap must stay low"
        );
        assert!(cfg.gossip_mesh_target <= 5);
    }

    #[test]
    fn anchor_runs_in_server_mode() {
        let cfg = NodeConfig::anchor();
        assert_eq!(cfg.mode, DhtMode::Server);
        assert!(cfg.max_connections > NodeConfig::mobile().max_connections);
    }

    #[test]
    fn default_matches_mobile() {
        assert_eq!(NodeConfig::default(), NodeConfig::mobile());
    }

    #[test]
    fn bootstrap_chaining() {
        let cfg = NodeConfig::mobile()
            .with_bootstrap("/ip4/1.2.3.4/udp/4001/quic-v1")
            .with_bootstrap("/ip4/5.6.7.8/tcp/4001");
        assert_eq!(cfg.bootstrap_peers.len(), 2);
    }
}
