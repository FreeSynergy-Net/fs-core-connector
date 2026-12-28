//! Accepting a connection: measure the peer ONCE, refuse another user, make the id of the connection.
//!
//! Pattern: Strategy over the node of this build (the peer part of `fs-os-contract`, the node of `fs-os-unix-peer`; a test run with the fake cfg can script it). Deviation: none.

use fs_core_contract::ConnectionId;
use fs_os_contract::{Link, OsNode};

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

/// Accepts a connection: measures the peer through the PEER PART of the node of this build (read once, from the stream's OWN end,
/// never from what a link reports), refuses a peer of another user, makes the 128-bit id from the system's secure source
/// (`fs_os_unix_peer::random`, never a parameter). No sealed part is a parameter of this function: the node is the one `fs-os-unix-peer` picks
/// by the target, so no caller can hand in invented peer facts. A family without a peer part (or without a process id) refuses every
/// connection: fail closed.
///
/// # Errors
/// [`AcceptRefused`].
pub fn accept(link: &Link) -> Result<Accepted, AcceptRefused> {
    accept_on(fs_os_unix_peer::this_node(), link)
}

/// The same on a scripted node, for the rows of a test run with the fake cfg (`RUSTFLAGS="--cfg fs_os_fake"`); it does not exist in
/// any other build.
///
/// # Errors
/// [`AcceptRefused`].
#[cfg(fs_os_fake)]
pub fn accept_with_node(node: &dyn OsNode, link: &Link) -> Result<Accepted, AcceptRefused> {
    accept_on(node, link)
}

fn accept_on(node: &dyn OsNode, link: &Link) -> Result<Accepted, AcceptRefused> {
    let peer = node
        .peer()
        .peer_of(link.end())
        .map_err(|_| AcceptRefused::Unmeasurable)?;
    if !node.peer().is_same_user(&peer).unwrap_or(false) {
        return Err(AcceptRefused::OtherUser);
    }
    let mut id = [0_u8; 16];
    fs_os_unix_peer::random(&mut id).map_err(|_| AcceptRefused::NoRandom)?;
    Ok(Accepted::new(ConnectionFacts {
        connection: ConnectionId::from_bytes(id),
        peer,
    }))
}
