//! Node identity: an Ed25519 keypair and its derived [`PeerId`].

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::error::{CoreError, CoreResult};

/// A stable, self-certifying identifier derived from a node's public key.
///
/// NOTE: this is a SHA-256 fingerprint (truncated to 20 bytes, hex-encoded) of
/// the raw Ed25519 public key. When we wire this crate into `rust-libp2p` we
/// will replace it with the canonical libp2p `PeerId` (a multihash of the
/// protobuf-encoded public key). The wire messages already carry the raw public
/// key alongside the string id, so the swap is non-breaking.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PeerId(String);

impl PeerId {
    /// Derive the peer id for a given public key.
    pub fn from_public_key(key: &VerifyingKey) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        let digest = hasher.finalize();
        PeerId(hex::encode(&digest[..20]))
    }

    /// Wrap an already-formatted peer id string (e.g. one received over the wire).
    pub fn from_string(id: impl Into<String>) -> Self {
        PeerId(id.into())
    }

    /// The peer id as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for PeerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// An Ed25519 identity capable of signing outgoing messages.
pub struct Identity {
    signing_key: SigningKey,
    peer_id: PeerId,
}

impl std::fmt::Debug for Identity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Identity")
            .field("peer_id", &self.peer_id)
            .finish_non_exhaustive()
    }
}

impl Identity {
    /// Generate a fresh random identity using the OS CSPRNG.
    pub fn generate() -> Self {
        let secret: [u8; 32] = rand::random();
        Self::from_signing_key(SigningKey::from_bytes(&secret))
    }

    /// Build an identity from an existing signing key (e.g. one loaded from the
    /// Android Keystore).
    pub fn from_signing_key(signing_key: SigningKey) -> Self {
        let peer_id = PeerId::from_public_key(&signing_key.verifying_key());
        Self {
            signing_key,
            peer_id,
        }
    }

    /// Rebuild an identity from raw 32-byte secret key material.
    pub fn from_secret_bytes(bytes: &[u8; 32]) -> Self {
        Self::from_signing_key(SigningKey::from_bytes(bytes))
    }

    /// The raw 32-byte secret key material.
    ///
    /// Callers are responsible for storing this in hardware-backed storage.
    pub fn secret_bytes(&self) -> [u8; 32] {
        self.signing_key.to_bytes()
    }

    /// This node's peer id.
    pub fn peer_id(&self) -> &PeerId {
        &self.peer_id
    }

    /// The raw 32-byte public key.
    pub fn public_key_bytes(&self) -> [u8; 32] {
        *self.signing_key.verifying_key().as_bytes()
    }

    /// Sign an arbitrary message, returning the 64-byte signature.
    pub fn sign(&self, message: &[u8]) -> Vec<u8> {
        self.signing_key.sign(message).to_bytes().to_vec()
    }
}

/// Verify a detached Ed25519 signature over `message`.
pub fn verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> CoreResult<()> {
    let key_bytes: [u8; 32] = public_key
        .try_into()
        .map_err(|_| CoreError::MalformedKey(format!("public key length {}", public_key.len())))?;
    let verifying_key =
        VerifyingKey::from_bytes(&key_bytes).map_err(|e| CoreError::MalformedKey(e.to_string()))?;

    let sig =
        Signature::from_slice(signature).map_err(|e| CoreError::MalformedKey(e.to_string()))?;

    verifying_key
        .verify(message, &sig)
        .map_err(|_| CoreError::InvalidSignature)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_id_is_deterministic() {
        let id = Identity::from_secret_bytes(&[7u8; 32]);
        let again = Identity::from_secret_bytes(&[7u8; 32]);
        assert_eq!(id.peer_id(), again.peer_id());
    }

    #[test]
    fn distinct_keys_produce_distinct_peer_ids() {
        let a = Identity::generate();
        let b = Identity::generate();
        assert_ne!(a.peer_id(), b.peer_id());
    }

    #[test]
    fn sign_and_verify_roundtrip() {
        let id = Identity::generate();
        let msg = b"panic at the disco";
        let sig = id.sign(msg);
        verify(&id.public_key_bytes(), msg, &sig).expect("valid signature");
    }

    #[test]
    fn tampered_message_fails_verification() {
        let id = Identity::generate();
        let sig = id.sign(b"original");
        assert_eq!(
            verify(&id.public_key_bytes(), b"tampered", &sig),
            Err(CoreError::InvalidSignature)
        );
    }

    #[test]
    fn wrong_key_fails_verification() {
        let signer = Identity::generate();
        let other = Identity::generate();
        let sig = signer.sign(b"hello");
        assert_eq!(
            verify(&other.public_key_bytes(), b"hello", &sig),
            Err(CoreError::InvalidSignature)
        );
    }

    #[test]
    fn malformed_key_is_reported() {
        assert!(matches!(
            verify(&[0u8; 3], b"x", &[0u8; 64]),
            Err(CoreError::MalformedKey(_))
        ));
    }

    #[test]
    fn secret_roundtrip_preserves_peer_id() {
        let id = Identity::generate();
        let restored = Identity::from_secret_bytes(&id.secret_bytes());
        assert_eq!(id.peer_id(), restored.peer_id());
    }
}
