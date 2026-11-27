//! Alerts: signed panic / report / patrol messages.
//!
//! An [`Alert`] is broadcast on a suburb's GossipSub topic. Every receiver
//! verifies the Ed25519 signature before the alert reaches the UI, and the
//! nonce is checked against [`crate::anti_replay::NonceTracker`] to block
//! replays.

use communitywatch_proto::Alert;
use prost::Message;

use crate::canonical::push_len_prefixed;
use crate::error::{CoreError, CoreResult};
use crate::identity::{verify, Identity};

pub use communitywatch_proto::AlertType;

/// Generate strictly increasing nonces for this node.
///
/// Seeding from the wall clock (milliseconds since the epoch) keeps nonces
/// roughly monotonic across process restarts, while the in-process counter
/// guarantees strict monotonicity within a single run.
#[derive(Debug)]
pub struct NonceGenerator {
    last: u64,
}

impl NonceGenerator {
    /// Seed a generator from the current wall clock.
    pub fn from_now() -> Self {
        Self::seeded(crate::now_ms())
    }

    /// Seed a generator from an explicit starting value.
    pub fn seeded(seed: u64) -> Self {
        Self { last: seed }
    }

    /// Return the next nonce.
    pub fn next_nonce(&mut self) -> u64 {
        self.last += 1;
        self.last
    }
}

/// Canonical byte encoding of every signed field of an alert (all fields except
/// `signature`). Two peers must compute identical bytes for the signature to
/// verify.
pub fn alert_signing_bytes(a: &Alert) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(&a.alert_type.to_le_bytes());
    buf.extend_from_slice(&a.latitude.to_bits().to_be_bytes());
    buf.extend_from_slice(&a.longitude.to_bits().to_be_bytes());
    buf.extend_from_slice(&a.timestamp_ms.to_le_bytes());
    buf.extend_from_slice(&a.nonce.to_le_bytes());
    push_len_prefixed(&mut buf, a.author.as_bytes());
    push_len_prefixed(&mut buf, &a.author_pubkey);
    push_len_prefixed(&mut buf, a.text.as_bytes());
    push_len_prefixed(&mut buf, a.voice_clip_cid.as_bytes());
    buf
}

/// Convenience arguments for [`create_alert`].
#[derive(Debug, Clone)]
pub struct AlertRequest {
    /// The kind of alert.
    pub alert_type: AlertType,
    /// Latitude in decimal degrees.
    pub latitude: f64,
    /// Longitude in decimal degrees.
    pub longitude: f64,
    /// Creation time in milliseconds since the UNIX epoch.
    pub timestamp_ms: u64,
    /// Optional free-text note.
    pub text: Option<String>,
    /// Optional content id of an attached voice clip.
    pub voice_clip_cid: Option<String>,
}

/// Build and sign a new alert.
pub fn create_alert(identity: &Identity, request: AlertRequest, nonce: u64) -> Alert {
    let mut alert = Alert {
        alert_type: request.alert_type as i32,
        latitude: request.latitude,
        longitude: request.longitude,
        timestamp_ms: request.timestamp_ms,
        nonce,
        author: identity.peer_id().to_string(),
        author_pubkey: identity.public_key_bytes().to_vec(),
        text: request.text.unwrap_or_default(),
        voice_clip_cid: request.voice_clip_cid.unwrap_or_default(),
        signature: Vec::new(),
    };
    let bytes = alert_signing_bytes(&alert);
    alert.signature = identity.sign(&bytes);
    alert
}

/// Verify an alert's signature and confirm the embedded public key matches the
/// claimed author id.
pub fn verify_alert(alert: &Alert) -> CoreResult<()> {
    let key_bytes: [u8; 32] = alert.author_pubkey.as_slice().try_into().map_err(|_| {
        CoreError::MalformedKey(format!("public key length {}", alert.author_pubkey.len()))
    })?;

    let verifying = ed25519_dalek::VerifyingKey::from_bytes(&key_bytes)
        .map_err(|e| CoreError::MalformedKey(e.to_string()))?;
    let expected = crate::identity::PeerId::from_public_key(&verifying);
    if expected.as_str() != alert.author {
        return Err(CoreError::InvalidRecord(format!(
            "author id {} does not match public key",
            alert.author
        )));
    }

    verify(
        &alert.author_pubkey,
        &alert_signing_bytes(alert),
        &alert.signature,
    )
}

/// Encode an alert to protobuf bytes for transmission.
pub fn encode(alert: &Alert) -> Vec<u8> {
    alert.encode_to_vec()
}

/// Decode an alert from protobuf bytes.
pub fn decode(bytes: &[u8]) -> CoreResult<Alert> {
    Alert::decode(bytes).map_err(|e| CoreError::InvalidRecord(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panic_request() -> AlertRequest {
        AlertRequest {
            alert_type: AlertType::Panic,
            latitude: -26.2041,
            longitude: 28.0473,
            timestamp_ms: 1_700_000_000_000,
            text: Some("suspicious vehicle".into()),
            voice_clip_cid: None,
        }
    }

    #[test]
    fn signed_alert_verifies() {
        let id = Identity::generate();
        let alert = create_alert(&id, panic_request(), 1);
        verify_alert(&alert).expect("valid alert");
    }

    #[test]
    fn tampered_payload_fails() {
        let id = Identity::generate();
        let mut alert = create_alert(&id, panic_request(), 1);
        alert.latitude = -26.9999; // attacker moves the pin
        assert_eq!(verify_alert(&alert), Err(CoreError::InvalidSignature));
    }

    #[test]
    fn spoofed_author_fails() {
        let victim = Identity::generate();
        let attacker = Identity::generate();
        let mut alert = create_alert(&attacker, panic_request(), 1);
        // Attacker swaps in the victim's id but keeps their own signature.
        alert.author = victim.peer_id().to_string();
        assert!(verify_alert(&alert).is_err());
    }

    #[test]
    fn protobuf_roundtrip_preserves_fields() {
        let id = Identity::generate();
        let alert = create_alert(&id, panic_request(), 42);
        let decoded = decode(&encode(&alert)).expect("decode");
        assert_eq!(alert, decoded);
        verify_alert(&decoded).expect("decoded alert still verifies");
    }

    #[test]
    fn nonce_generator_is_strictly_increasing() {
        let mut gen = NonceGenerator::seeded(100);
        assert_eq!(gen.next_nonce(), 101);
        assert_eq!(gen.next_nonce(), 102);
    }

    #[test]
    fn signing_bytes_are_deterministic() {
        let id = Identity::generate();
        let alert = create_alert(&id, panic_request(), 1);
        assert_eq!(alert_signing_bytes(&alert), alert_signing_bytes(&alert));
    }
}
