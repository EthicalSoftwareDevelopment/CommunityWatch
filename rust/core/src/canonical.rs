//! Shared helpers for producing canonical, deterministic byte encodings.
//!
//! Signatures must be computed over a byte string that every peer reproduces
//! identically. Protobuf field ordering is not guaranteed to be stable across
//! encoders, so for signing we use an explicit, hand-rolled layout with
//! length-prefixed variable-length fields.

/// Append `bytes` to `buf`, prefixed by its length as a little-endian `u32`.
///
/// Length-prefixing prevents ambiguity such as `("ab", "c")` colliding with
/// `("a", "bc")`.
pub(crate) fn push_len_prefixed(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(bytes);
}
