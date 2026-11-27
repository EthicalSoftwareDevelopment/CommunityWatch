//! Anti-replay protection.
//!
//! Every signed message carries a per-sender monotonically increasing `nonce`.
//! Receivers remember the highest nonce seen for each peer and reject anything
//! that is not strictly newer. This blocks an attacker from re-broadcasting a
//! captured panic alert.

use std::collections::HashMap;

use crate::error::CoreError;

/// Tracks the highest nonce observed per peer.
#[derive(Debug, Default)]
pub struct NonceTracker {
    highest: HashMap<String, u64>,
}

impl NonceTracker {
    /// Create an empty tracker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Accept a nonce if it is strictly greater than the last one seen from
    /// `peer`, otherwise return [`CoreError::ReplayDetected`].
    pub fn accept(&mut self, peer: &str, nonce: u64) -> Result<(), CoreError> {
        match self.highest.get(peer) {
            Some(&seen) if nonce <= seen => Err(CoreError::ReplayDetected {
                peer: peer.to_string(),
                nonce,
            }),
            _ => {
                self.highest.insert(peer.to_string(), nonce);
                Ok(())
            }
        }
    }

    /// The highest nonce recorded for a peer, if any.
    pub fn highest_for(&self, peer: &str) -> Option<u64> {
        self.highest.get(peer).copied()
    }

    /// Forget a peer (e.g. when it leaves the suburb).
    pub fn forget(&mut self, peer: &str) {
        self.highest.remove(peer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_increasing_nonces() {
        let mut t = NonceTracker::new();
        assert!(t.accept("peer-a", 1).is_ok());
        assert!(t.accept("peer-a", 2).is_ok());
        assert_eq!(t.highest_for("peer-a"), Some(2));
    }

    #[test]
    fn rejects_replay() {
        let mut t = NonceTracker::new();
        t.accept("peer-a", 5).unwrap();
        assert_eq!(
            t.accept("peer-a", 5),
            Err(CoreError::ReplayDetected {
                peer: "peer-a".to_string(),
                nonce: 5
            })
        );
    }

    #[test]
    fn rejects_older_nonce() {
        let mut t = NonceTracker::new();
        t.accept("peer-a", 10).unwrap();
        assert!(t.accept("peer-a", 4).is_err());
    }

    #[test]
    fn peers_are_tracked_independently() {
        let mut t = NonceTracker::new();
        t.accept("peer-a", 100).unwrap();
        assert!(t.accept("peer-b", 1).is_ok());
        assert_eq!(t.highest_for("peer-b"), Some(1));
    }

    #[test]
    fn forget_clears_state() {
        let mut t = NonceTracker::new();
        t.accept("peer-a", 5).unwrap();
        t.forget("peer-a");
        assert!(t.accept("peer-a", 1).is_ok());
    }
}
