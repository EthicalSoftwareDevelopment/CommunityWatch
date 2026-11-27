//! Derivation of suburb-scoped gossip topics and DHT keys.
//!
//! A suburb is identified by a stable `suburb_id` (e.g. "melville-jhb") plus a
//! shared secret distributed out-of-band (QR code / invite code). The secret is
//! hashed with the suburb id so that:
//!
//! * Peers that know the secret can derive the same topic id and subscribe.
//! * An attacker without the secret cannot enumerate or join the topic.
//!
//! The suburb id itself is never transmitted in cleartext.

use sha2::{Digest, Sha256};

/// Kademlia protocol id used by the custom CommunityWatch DHT.
pub const KAD_PROTOCOL_ID: &str = "/suburb-watch/kad/1.0.0";

/// Common prefix for all CommunityWatch gossip topics.
pub const TOPIC_PREFIX: &str = "/suburb-watch";

/// Derive the GossipSub topic id for a suburb.
///
/// Returns a stable string of the form
/// `/suburb-watch/gossip/<32 hex chars>`.
pub fn gossip_topic(suburb_id: &str, secret: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"gossip:");
    hasher.update(suburb_id.as_bytes());
    hasher.update(b":");
    hasher.update(secret);
    let digest = hasher.finalize();
    format!("{TOPIC_PREFIX}/gossip/{}", hex::encode(&digest[..16]))
}

/// Derive the Kademlia key under which a peer advertises itself as a provider
/// for a suburb (Kademlia `Provide` / `FindProviders`).
pub fn provider_key(suburb_id: &str, secret: &[u8]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(b"provider:");
    hasher.update(suburb_id.as_bytes());
    hasher.update(b":");
    hasher.update(secret);
    hasher.finalize().to_vec()
}

/// Derive a canonical Kademlia key for a bulletin-board record.
///
/// `namespace` groups records (e.g. "incident", "roster", "announce"); `id`
/// distinguishes records within that namespace (e.g. an incident uuid).
pub fn bulletin_key(namespace: &str, id: &str) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(b"bb:");
    hasher.update(namespace.as_bytes());
    hasher.update(b":");
    hasher.update(id.as_bytes());
    hasher.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"shared-secret-abc";

    #[test]
    fn topic_derivation_is_deterministic() {
        assert_eq!(
            gossip_topic("melville-jhb", SECRET),
            gossip_topic("melville-jhb", SECRET)
        );
    }

    #[test]
    fn topic_has_expected_shape() {
        let topic = gossip_topic("melville-jhb", SECRET);
        assert!(topic.starts_with(&format!("{TOPIC_PREFIX}/gossip/")));
        assert_eq!(topic.len(), TOPIC_PREFIX.len() + "/gossip/".len() + 32);
    }

    #[test]
    fn different_secrets_yield_different_topics() {
        assert_ne!(
            gossip_topic("melville-jhb", b"secret-a"),
            gossip_topic("melville-jhb", b"secret-b")
        );
    }

    #[test]
    fn different_suburbs_yield_different_topics() {
        assert_ne!(
            gossip_topic("melville-jhb", SECRET),
            gossip_topic("rosebank-jhb", SECRET)
        );
    }

    #[test]
    fn provider_and_bulletin_keys_are_32_bytes() {
        assert_eq!(provider_key("melville-jhb", SECRET).len(), 32);
        assert_eq!(bulletin_key("incident", "abc-123").len(), 32);
    }

    #[test]
    fn bulletin_keys_are_namespace_scoped() {
        assert_ne!(bulletin_key("incident", "x"), bulletin_key("roster", "x"));
    }
}
