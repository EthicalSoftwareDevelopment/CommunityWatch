//! Bulletin-board records: signed, TTL-bounded values stored on the DHT.
//!
//! A [`SignedRecord`] wraps a protobuf [`BulletinRecord`] with verification and
//! expiry helpers. A [`RecordStore`] is a small in-memory store that enforces
//! verification on insert and TTL expiry on read — it models the behaviour the
//! Kademlia layer must provide on every phone and anchor node.

use std::collections::HashMap;

use communitywatch_proto::BulletinRecord;
use prost::Message;

use crate::canonical::push_len_prefixed;
use crate::error::{CoreError, CoreResult};
use crate::identity::{verify, Identity, PeerId};

pub use communitywatch_proto::RecordKind;

/// Maximum TTL we accept, in seconds (96 hours) — see REQUIREMENTS.md §NFR-8.
pub const MAX_TTL_SECONDS: u64 = 96 * 60 * 60;

/// Canonical byte encoding of a record's signed fields (everything except
/// `signature`).
pub fn record_signing_bytes(r: &BulletinRecord) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(&r.kind.to_le_bytes());
    push_len_prefixed(&mut buf, &r.key);
    push_len_prefixed(&mut buf, &r.payload);
    buf.extend_from_slice(&r.ttl_seconds.to_le_bytes());
    buf.extend_from_slice(&r.lamport.to_le_bytes());
    buf.extend_from_slice(&r.created_at_ms.to_le_bytes());
    push_len_prefixed(&mut buf, r.author.as_bytes());
    push_len_prefixed(&mut buf, &r.author_pubkey);
    buf
}

/// A bulletin-board record together with verification/expiry helpers.
#[derive(Clone, Debug, PartialEq)]
pub struct SignedRecord {
    /// The underlying protobuf record.
    pub record: BulletinRecord,
}

impl SignedRecord {
    /// Build and sign a new record.
    ///
    /// Returns [`CoreError::InvalidRecord`] if `ttl_seconds` is zero or exceeds
    /// [`MAX_TTL_SECONDS`].
    pub fn new(
        kind: RecordKind,
        key: Vec<u8>,
        payload: Vec<u8>,
        ttl_seconds: u64,
        lamport: u64,
        created_at_ms: u64,
        author: &Identity,
    ) -> CoreResult<Self> {
        if ttl_seconds == 0 || ttl_seconds > MAX_TTL_SECONDS {
            return Err(CoreError::InvalidRecord(format!(
                "ttl {ttl_seconds}s outside 1..={MAX_TTL_SECONDS}s"
            )));
        }
        let mut record = BulletinRecord {
            kind: kind as i32,
            key,
            payload,
            ttl_seconds,
            lamport,
            created_at_ms,
            author: author.peer_id().to_string(),
            author_pubkey: author.public_key_bytes().to_vec(),
            signature: Vec::new(),
        };
        let bytes = record_signing_bytes(&record);
        record.signature = author.sign(&bytes);
        Ok(Self { record })
    }

    /// Wrap an already-decoded record received from the network.
    pub fn from_proto(record: BulletinRecord) -> Self {
        Self { record }
    }

    /// The record's kind, if the wire value is known.
    pub fn kind(&self) -> Option<RecordKind> {
        RecordKind::try_from(self.record.kind).ok()
    }

    /// Verify the signature and that the author id matches the public key.
    pub fn verify(&self) -> CoreResult<()> {
        let key_bytes: [u8; 32] =
            self.record
                .author_pubkey
                .as_slice()
                .try_into()
                .map_err(|_| {
                    CoreError::MalformedKey(format!(
                        "public key length {}",
                        self.record.author_pubkey.len()
                    ))
                })?;

        let verifying = ed25519_dalek::VerifyingKey::from_bytes(&key_bytes)
            .map_err(|e| CoreError::MalformedKey(e.to_string()))?;
        let expected = PeerId::from_public_key(&verifying);
        if expected.as_str() != self.record.author {
            return Err(CoreError::InvalidRecord(
                "author id does not match public key".to_string(),
            ));
        }

        verify(
            &self.record.author_pubkey,
            &record_signing_bytes(&self.record),
            &self.record.signature,
        )
    }

    /// Absolute expiry time in milliseconds since the UNIX epoch.
    pub fn expires_at_ms(&self) -> u64 {
        self.record
            .created_at_ms
            .saturating_add(self.record.ttl_seconds.saturating_mul(1_000))
    }

    /// Whether the record is expired at `now_ms`.
    pub fn is_expired(&self, now_ms: u64) -> bool {
        now_ms >= self.expires_at_ms()
    }

    /// Milliseconds remaining before expiry (0 if already expired).
    pub fn remaining_ttl_ms(&self, now_ms: u64) -> u64 {
        self.expires_at_ms().saturating_sub(now_ms)
    }

    /// Encode to protobuf bytes.
    pub fn encode(&self) -> Vec<u8> {
        self.record.encode_to_vec()
    }

    /// Decode from protobuf bytes.
    pub fn decode(bytes: &[u8]) -> CoreResult<Self> {
        BulletinRecord::decode(bytes)
            .map(|record| Self { record })
            .map_err(|e| CoreError::InvalidRecord(e.to_string()))
    }
}

/// An in-memory, TTL-aware store of bulletin-board records keyed by DHT key.
///
/// Verification is enforced on insert; expired records are pruned on read so a
/// phone running on 3 GB of RAM never accumulates stale records (see
/// REQUIREMENTS.md §NFR-8).
#[derive(Debug, Default)]
pub struct RecordStore {
    records: HashMap<Vec<u8>, Vec<SignedRecord>>,
    max_records: usize,
}

impl RecordStore {
    /// Create a store bounded to `max_records` total records.
    pub fn with_capacity(max_records: usize) -> Self {
        Self {
            records: HashMap::new(),
            max_records,
        }
    }

    /// Verify and store a record. Existing records for the same key are kept;
    /// callers retrieve all of them and resolve conflicts by Lamport time.
    pub fn put(&mut self, record: SignedRecord) -> CoreResult<()> {
        record.verify()?;
        if self.len() >= self.max_records {
            return Err(CoreError::LimitExceeded(format!(
                "record store full ({} records)",
                self.max_records
            )));
        }
        self.records
            .entry(record.record.key.clone())
            .or_default()
            .push(record);
        Ok(())
    }

    /// Fetch non-expired, verified records for a key, pruning as it goes.
    /// Results are ordered newest-first by Lamport time.
    pub fn get(&mut self, key: &[u8], now_ms: u64) -> Vec<SignedRecord> {
        let Some(list) = self.records.get_mut(key) else {
            return Vec::new();
        };
        list.retain(|r| !r.is_expired(now_ms));
        list.sort_by(|a, b| {
            b.record
                .lamport
                .cmp(&a.record.lamport)
                .then_with(|| b.record.created_at_ms.cmp(&a.record.created_at_ms))
        });
        list.clone()
    }

    /// Remove expired records across all keys; returns the number pruned.
    pub fn prune(&mut self, now_ms: u64) -> usize {
        let mut pruned = 0;
        for list in self.records.values_mut() {
            let before = list.len();
            list.retain(|r| !r.is_expired(now_ms));
            pruned += before - list.len();
        }
        self.records.retain(|_, list| !list.is_empty());
        pruned
    }

    /// Total number of stored records (including any not yet pruned).
    pub fn len(&self) -> usize {
        self.records.values().map(Vec::len).sum()
    }

    /// Whether the store is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::bulletin_key;

    fn sample(identity: &Identity, lamport: u64, created_at_ms: u64, ttl: u64) -> SignedRecord {
        SignedRecord::new(
            RecordKind::ActiveIncident,
            bulletin_key("incident", "abc-123"),
            b"payload".to_vec(),
            ttl,
            lamport,
            created_at_ms,
            identity,
        )
        .expect("record")
    }

    #[test]
    fn record_verifies() {
        let id = Identity::generate();
        sample(&id, 1, 1_000, 3600).verify().expect("valid");
    }

    #[test]
    fn tampered_payload_fails() {
        let id = Identity::generate();
        let mut rec = sample(&id, 1, 1_000, 3600);
        rec.record.payload = b"tampered".to_vec();
        assert_eq!(rec.verify(), Err(CoreError::InvalidSignature));
    }

    #[test]
    fn ttl_out_of_range_is_rejected() {
        let id = Identity::generate();
        let key = vec![0u8; 32];
        assert!(
            SignedRecord::new(RecordKind::Announcement, key.clone(), vec![], 0, 1, 0, &id).is_err()
        );
        assert!(SignedRecord::new(
            RecordKind::Announcement,
            key,
            vec![],
            MAX_TTL_SECONDS + 1,
            1,
            0,
            &id
        )
        .is_err());
    }

    #[test]
    fn expiry_is_computed_from_ttl() {
        let id = Identity::generate();
        let rec = sample(&id, 1, 1_000, 60); // 60s TTL
        assert_eq!(rec.expires_at_ms(), 61_000);
        assert!(!rec.is_expired(60_999));
        assert!(rec.is_expired(61_000));
        assert_eq!(rec.remaining_ttl_ms(60_000), 1_000);
    }

    #[test]
    fn store_prunes_expired_records() {
        let id = Identity::generate();
        let mut store = RecordStore::with_capacity(10);
        let key = bulletin_key("incident", "abc-123");
        store.put(sample(&id, 1, 1_000, 60)).unwrap(); // expires at 61_000

        assert_eq!(store.get(&key, 30_000).len(), 1);
        assert_eq!(store.get(&key, 61_000).len(), 0);
    }

    #[test]
    fn store_rejects_unverified_records() {
        let id = Identity::generate();
        let mut rec = sample(&id, 1, 1_000, 60);
        rec.record.signature = vec![0u8; 64];
        let mut store = RecordStore::with_capacity(10);
        assert!(store.put(rec).is_err());
    }

    #[test]
    fn store_orders_competing_records_by_lamport() {
        let id = Identity::generate();
        let mut store = RecordStore::with_capacity(10);
        let key = bulletin_key("incident", "abc-123");
        store.put(sample(&id, 1, 1_000, 3600)).unwrap();
        store.put(sample(&id, 5, 1_500, 3600)).unwrap();
        let got = store.get(&key, 2_000);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].record.lamport, 5, "highest lamport first");
    }

    #[test]
    fn store_enforces_capacity() {
        let id = Identity::generate();
        let mut store = RecordStore::with_capacity(1);
        store.put(sample(&id, 1, 1_000, 3600)).unwrap();
        assert!(matches!(
            store.put(sample(&id, 2, 1_000, 3600)),
            Err(CoreError::LimitExceeded(_))
        ));
    }

    #[test]
    fn protobuf_roundtrip() {
        let id = Identity::generate();
        let rec = sample(&id, 3, 1_000, 3600);
        let decoded = SignedRecord::decode(&rec.encode()).expect("decode");
        assert_eq!(rec, decoded);
        decoded.verify().expect("still valid");
    }
}
