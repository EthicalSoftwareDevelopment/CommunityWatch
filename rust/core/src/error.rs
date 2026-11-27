//! Error types for the CommunityWatch P2P core.

use thiserror::Error;

/// Errors produced by the P2P core.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    /// A signature did not verify against the claimed public key.
    #[error("signature verification failed")]
    InvalidSignature,

    /// A public key or signature byte slice was malformed.
    #[error("malformed cryptographic key or signature: {0}")]
    MalformedKey(String),

    /// A message nonce was not strictly newer than the last seen nonce.
    #[error("replay detected: nonce {nonce} already seen from peer {peer}")]
    ReplayDetected { peer: String, nonce: u64 },

    /// A bulletin-board record is past its TTL.
    #[error("record expired: expired_at_ms={expired_at_ms}, now_ms={now_ms}")]
    Expired { expired_at_ms: u64, now_ms: u64 },

    /// A record was rejected for an application-defined reason.
    #[error("invalid record: {0}")]
    InvalidRecord(String),

    /// The caller exceeded a configured resource budget (e.g. connection cap).
    #[error("resource limit exceeded: {0}")]
    LimitExceeded(String),
}

/// Convenience alias for results produced by the P2P core.
pub type CoreResult<T> = Result<T, CoreError>;
