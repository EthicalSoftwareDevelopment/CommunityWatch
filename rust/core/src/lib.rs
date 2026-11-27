//! # communitywatch-core
//!
//! The pure-Rust heart of the CommunityWatch P2P network: node identity,
//! suburb topic derivation, signed alerts, and the TTL-bounded decentralized
//! bulletin board.
//!
//! Everything in this crate is transport-agnostic and free of Android or
//! tokio dependencies, so it is fully unit-testable on any machine. The
//! `rust-libp2p` swarm, the UniFFI bindings, and the anchor binary build on top
//! of it (see `ARCHITECTURE.md`).
//!
//! ## Quick start
//!
//! ```
//! use communitywatch_core::{alert, identity::Identity, topic};
//!
//! let me = Identity::generate();
//! let secret = b"suburb-shared-secret";
//! let topic_id = topic::gossip_topic("melville-jhb", secret);
//!
//! let a = alert::create_alert(
//!     &me,
//!     alert::AlertRequest {
//!         alert_type: alert::AlertType::Panic,
//!         latitude: -26.2041,
//!         longitude: 28.0473,
//!         timestamp_ms: 1_700_000_000_000,
//!         text: Some("help".into()),
//!         voice_clip_cid: None,
//!     },
//!     1,
//! );
//!
//! // The receiving peer verifies before trusting the alert.
//! alert::verify_alert(&a).unwrap();
//! assert!(topic_id.starts_with("/suburb-watch/gossip/"));
//! ```

#![forbid(unsafe_code)]

pub mod alert;
pub mod anti_replay;
mod canonical;
pub mod error;
pub mod identity;
pub mod lamport;
pub mod node;
pub mod record;
pub mod topic;

pub use error::{CoreError, CoreResult};

/// Milliseconds since the UNIX epoch, saturating to 0 if the clock is before it.
pub fn now_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_ms_is_plausible() {
        // Sanity check: some time after 2020-01-01.
        assert!(now_ms() > 1_577_836_800_000);
    }
}
