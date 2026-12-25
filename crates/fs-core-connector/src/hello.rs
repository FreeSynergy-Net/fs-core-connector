//! The first frame of a connection, host to client: the id of this connection.
//!
//! Pattern: Value Object. Layout: one version byte (1), then the 16 bytes of the connection id; anything else is refused.

use fs_core_contract::ConnectionId;

/// What the host says first on an accepted connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hello(pub ConnectionId);

const VERSION: u8 = 1;

impl Hello {
    /// The bytes of the frame.
    #[must_use]
    pub fn to_bytes(self) -> Vec<u8> {
        let mut out = vec![VERSION];
        out.extend_from_slice(self.0.as_bytes());
        out
    }

    /// Reads the bytes strictly.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (version, id) = bytes.split_first()?;
        let id: [u8; 16] = id.try_into().ok()?;
        (*version == VERSION).then(|| Self(ConnectionId::from_bytes(id)))
    }
}
