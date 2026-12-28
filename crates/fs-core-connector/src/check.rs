//! The seam between the connector and whoever checks a stamp: the connector carries the bytes and knows nothing of the door.
//!
//! Pattern: Strategy (the stamp check is a port; the door client implements it) and Guard (the handler gets only the checker's own
//! `Verified` type, which the connector cannot make). Deviation: none.

use std::fmt::Debug;

use fs_os_contract::PeerFacts;
use fs_core_contract::{ConnectionId};

/// A stamp as it came on the wire: the canonical bytes and the 64 signature bytes over them. The connector does not read it.
#[derive(Clone, Debug)]
pub struct Signed {
    /// The canonical stamp bytes.
    pub bytes: Vec<u8>,
    /// The signature bytes.
    pub signature: [u8; 64],
}

/// What THIS host knows about a connection from its OWN socket: never taken from a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectionFacts {
    /// The random 128-bit id the host made at accept.
    pub connection: ConnectionId,
    /// What the kernel measured on the socket.
    pub peer: PeerFacts,
}

/// An accepted connection: what THIS host knows about it from its own socket (plain data, so the serve loop is the same on every system).
/// Only [`accept`](crate::accept) makes one: the field is private, so no caller can build an `Accepted` and skip the peer measurement:
///
/// ```compile_fail,E0451
/// fn forge(facts: fs_core_connector::ConnectionFacts) -> fs_core_connector::Accepted {
///     fs_core_connector::Accepted { facts }
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Accepted {
    facts: ConnectionFacts,
}

impl Accepted {
    /// Only `accept` makes one, from what it measured itself.
    pub(crate) const fn new(facts: ConnectionFacts) -> Self {
        Self { facts }
    }

    /// The facts the stamp of every message of this connection must match.
    #[must_use]
    pub const fn facts(&self) -> &ConnectionFacts {
        &self.facts
    }
}

/// Checks the stamp of ONE message of ONE connection.
pub trait Checker {
    /// What a call becomes when its stamp held. Only the checker can make one; a handler asks for nothing else.
    type Verified;
    /// Why a stamp was not accepted: for the host's audit only, never sent to the caller.
    type Reason: Debug;

    /// Checks the stamp against the facts of the connection.
    ///
    /// # Errors
    /// The reason, for the audit.
    fn check(
        &self,
        facts: &ConnectionFacts,
        signed: Option<&Signed>,
    ) -> Result<Self::Verified, Self::Reason>;
}
