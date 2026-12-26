//! Accepting a connection: measure the peer ONCE, refuse another user, make the id of the connection.
//!
//! Pattern: Strategy (the lookup of the peer is a port, so the refusals are testable without a second user). Deviation: none.

use std::os::unix::net::UnixStream;

use fs_core_contract::ConnectionId;
use fs_core_os::OsNode;

use crate::{Accepted, ConnectionFacts};

/// Why a connection was not accepted. The peer is told nothing; the host audits it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AcceptRefused {
    /// The peer could not be measured (a gone process, no credentials, no entry to look at).
    Unmeasurable,
    /// The peer runs as another operating-system user.
    OtherUser,
    /// The system gave no random bytes for the id.
    NoRandom,
}

/// Accepts a connection: measures the peer through the PEER PART of `node` (read once, from the socket's own descriptor), refuses a
/// peer of another user, makes the 128-bit id from the system's secure source (`fs_core_os::random`, never a parameter). The node is
/// sealed: only the nodes of `fs-core-os` (and, in a test run with the fake cfg, its fakes) can be passed, so no caller can hand in
/// invented peer facts:
///
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::PeerPart for Mine {}
/// ```
///
/// # Errors
/// [`AcceptRefused`].
pub fn accept(socket: &UnixStream, node: &dyn OsNode) -> Result<Accepted, AcceptRefused> {
    let peer = node
        .peer()
        .peer_of(std::os::fd::AsFd::as_fd(socket))
        .map_err(|_| AcceptRefused::Unmeasurable)?;
    if !node.peer().is_same_user(&peer).unwrap_or(false) {
        return Err(AcceptRefused::OtherUser);
    }
    let mut id = [0_u8; 16];
    fs_core_os::random(&mut id).map_err(|_| AcceptRefused::NoRandom)?;
    Ok(Accepted {
        facts: ConnectionFacts {
            connection: ConnectionId::from_bytes(id),
            peer,
        },
    })
}
