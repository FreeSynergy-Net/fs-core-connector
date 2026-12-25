//! Accepting a connection: measure the peer ONCE, refuse another user, make the id of the connection.
//!
//! Pattern: Strategy (the lookup of the peer is a port, so the refusals are testable without a second user). Deviation: none.

use std::os::unix::net::UnixStream;

use fs_core_contract::{ConnectionId, PeerFacts};
use fs_core_os::PeerError;

use crate::ConnectionFacts;

/// How the peer of a socket is measured and judged. The real one is [`RealPeers`].
pub trait PeerLookup {
    /// The facts of the peer, read once.
    ///
    /// # Errors
    /// [`PeerError`] when the peer cannot be looked at.
    fn facts(&self, socket: &UnixStream) -> Result<PeerFacts, PeerError>;

    /// Whether that peer runs as the same operating-system user as this host.
    fn same_user(&self, peer: &PeerFacts) -> bool;
}

/// The lookup of `fs-core-os`: the peer credentials of the kernel and the effective user id.
#[derive(Clone, Copy, Debug, Default)]
pub struct RealPeers;

impl PeerLookup for RealPeers {
    fn facts(&self, socket: &UnixStream) -> Result<PeerFacts, PeerError> {
        fs_core_os::peer_facts(socket)
    }

    fn same_user(&self, peer: &PeerFacts) -> bool {
        fs_core_os::same_user(peer)
    }
}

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

/// An accepted connection: what THIS host knows about it from its own socket.
#[derive(Clone, Copy, Debug)]
pub struct Accepted {
    /// The facts the stamp of every message of this connection must match.
    pub facts: ConnectionFacts,
}

/// Accepts a connection: measures the peer, refuses a peer of another user, makes the 128-bit id.
///
/// # Errors
/// [`AcceptRefused`].
pub fn accept(socket: &UnixStream, peers: &dyn PeerLookup) -> Result<Accepted, AcceptRefused> {
    let peer = peers
        .facts(socket)
        .map_err(|_| AcceptRefused::Unmeasurable)?;
    if !peers.same_user(&peer) {
        return Err(AcceptRefused::OtherUser);
    }
    let mut id = [0_u8; 16];
    rustix::rand::getrandom(&mut id, rustix::rand::GetRandomFlags::empty())
        .map_err(|_| AcceptRefused::NoRandom)?;
    Ok(Accepted {
        facts: ConnectionFacts {
            connection: ConnectionId::from_bytes(id),
            peer,
        },
    })
}
