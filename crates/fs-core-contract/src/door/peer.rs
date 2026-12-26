//! `ConnectionId` and `PeerFacts`: what a stamp is bound to.
//!
//! Pattern: Value Object - the connection id is 128 bits known to both ends of one connection; the peer facts are what
//! the kernel measured on that socket. This crate only holds them; the connector measures and compares.

use fs_core_time::Ticks;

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

/// What the kernel measured on a socket: the user id, the process id and the start time of that process (boot ticks), so
/// that a reused process id does not match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PeerFacts {
    /// The user id of the peer.
    pub uid: u32,
    /// The process id of the peer.
    pub pid: u32,
    /// When that process started, in boot ticks.
    pub started: Ticks,
}
