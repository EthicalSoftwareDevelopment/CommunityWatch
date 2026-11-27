//! # communitywatch-proto
//!
//! Wire-format message definitions for the CommunityWatch P2P network.
//!
//! These types are encoded with [protobuf] via `prost`. We derive `Message`
//! directly on Rust structs (rather than running `protoc` at build time) so the
//! workspace builds on any machine without a protobuf compiler installed. A
//! matching `.proto` file is kept in `proto/communitywatch.proto` for schema
//! review and cross-language codegen.
//!
//! [protobuf]: https://protobuf.dev/

use prost::Message;

/// The kind of alert carried in an [`Alert`] message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, ::prost::Enumeration)]
#[repr(i32)]
pub enum AlertType {
    /// Emergency panic button activation.
    Panic = 0,
    /// A user-reported, non-emergency incident.
    Report = 1,
    /// A routine patrol check-in.
    PatrolCheckin = 2,
}

/// The kind of record stored on the decentralized bulletin board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, ::prost::Enumeration)]
#[repr(i32)]
pub enum RecordKind {
    /// A currently-active incident (TTL-bounded).
    ActiveIncident = 0,
    /// A weekly patrol roster signed by a coordinator.
    PatrolRoster = 1,
    /// A suburb-wide administrative announcement.
    Announcement = 2,
    /// A signed tombstone revoking a previously-published record (POPIA §8).
    Revocation = 3,
}

/// A neighbourhood alert (panic / report / patrol check-in).
///
/// The `signature` field is an Ed25519 signature over the canonical encoding of
/// every other field (see `communitywatch_core::alert::alert_signing_bytes`).
#[derive(Clone, PartialEq, Message)]
pub struct Alert {
    #[prost(enumeration = "AlertType", tag = "1")]
    pub alert_type: i32,
    #[prost(double, tag = "2")]
    pub latitude: f64,
    #[prost(double, tag = "3")]
    pub longitude: f64,
    #[prost(uint64, tag = "4")]
    pub timestamp_ms: u64,
    #[prost(uint64, tag = "5")]
    pub nonce: u64,
    #[prost(string, tag = "6")]
    pub author: String,
    #[prost(bytes = "vec", tag = "7")]
    pub author_pubkey: Vec<u8>,
    #[prost(string, tag = "8")]
    pub text: String,
    #[prost(string, tag = "9")]
    pub voice_clip_cid: String,
    #[prost(bytes = "vec", tag = "10")]
    pub signature: Vec<u8>,
}

/// A periodic location update shared by a patrolling peer.
#[derive(Clone, PartialEq, Message)]
pub struct LocationUpdate {
    #[prost(string, tag = "1")]
    pub author: String,
    #[prost(bytes = "vec", tag = "2")]
    pub author_pubkey: Vec<u8>,
    #[prost(double, tag = "3")]
    pub latitude: f64,
    #[prost(double, tag = "4")]
    pub longitude: f64,
    #[prost(uint64, tag = "5")]
    pub timestamp_ms: u64,
    #[prost(uint64, tag = "6")]
    pub nonce: u64,
    #[prost(bytes = "vec", tag = "7")]
    pub signature: Vec<u8>,
}

/// A signed, TTL-bounded record published to the decentralized bulletin board
/// (Kademlia `PutValue` / `GetValue`).
#[derive(Clone, PartialEq, Message)]
pub struct BulletinRecord {
    #[prost(enumeration = "RecordKind", tag = "1")]
    pub kind: i32,
    /// Canonical bulletin-board key this record is stored under.
    #[prost(bytes = "vec", tag = "2")]
    pub key: Vec<u8>,
    /// Opaque, application-defined payload.
    #[prost(bytes = "vec", tag = "3")]
    pub payload: Vec<u8>,
    /// Time-to-live in seconds. Peers MUST purge the record after expiry.
    #[prost(uint64, tag = "4")]
    pub ttl_seconds: u64,
    /// Lamport timestamp, used to order competing records.
    #[prost(uint64, tag = "5")]
    pub lamport: u64,
    /// Wall-clock creation time (milliseconds since the UNIX epoch).
    #[prost(uint64, tag = "6")]
    pub created_at_ms: u64,
    #[prost(string, tag = "7")]
    pub author: String,
    #[prost(bytes = "vec", tag = "8")]
    pub author_pubkey: Vec<u8>,
    #[prost(bytes = "vec", tag = "9")]
    pub signature: Vec<u8>,
}
