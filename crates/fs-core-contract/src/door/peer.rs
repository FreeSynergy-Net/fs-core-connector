//! `ConnectionId`: what a stamp is bound to (with the `PeerFacts` of `fs-os-contract`).
//!
//! Pattern: Value Object - the connection id is 128 bits known to both ends of one connection. This crate only holds it; the connector
//! makes and compares it.

/// The id of one accepted connection: 128 bits, random per connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ConnectionId([u8; 16]);

impl ConnectionId {
    /// The id of 16 bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// The 16 bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}
