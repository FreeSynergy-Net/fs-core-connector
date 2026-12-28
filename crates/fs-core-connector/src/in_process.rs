//! A connection whose two ends live in the same process: the same hello, the same framed calls, the same accept and serve code as the socket path.
//!
//! The pair is a real local socket pair of the system; the host end is accepted by the SAME [`accept`] that measures a peer on a listening socket
//! (so the peer facts are the kernel's, never invented here) and served by the SAME [`serve`] loop (so every call is stamp-checked by the
//! [`Checker`] and the handler sees only its `Verified`). There is no second code path and no shortcut around the caller check.
//!
//! Pattern: Facade over the socket path (builds the two ends; every rule stays in `accept` and `serve`). Deviation: none.

use std::io;
use std::os::unix::net::UnixStream;

use fs_os_contract::Link;

use crate::frame::FrameError;
use crate::{AcceptRefused, Accepted, Audit, Checker, Handler, accept, serve};

/// Why an in-process connection could not be made.
#[derive(Debug)]
#[non_exhaustive]
pub enum InProcessRefused {
    /// The system gave no socket pair.
    Socket(io::Error),
    /// The host end was not accepted (the same refusals as a socket: a family without a peer part refuses, fail closed).
    Accept(AcceptRefused),
}

/// The host end of an in-process connection: the accepted facts and the stream that [`serve`] talks over.
pub struct HostEnd {
    link: Link,
    accepted: Accepted,
}

impl HostEnd {
    /// What this host knows about the connection (the kernel's facts of its own end).
    #[must_use]
    pub const fn accepted(&self) -> &Accepted {
        &self.accepted
    }

    /// Serves the connection with the one serve loop until the client closes it.
    ///
    /// # Errors
    /// The [`FrameError`] that ended the connection (a clean close is `Ok`).
    pub fn serve<C: Checker>(
        mut self,
        checker: &C,
        handler: &dyn Handler<C::Verified>,
        audit: &dyn Audit,
    ) -> Result<(), FrameError> {
        serve(&mut self.link, &self.accepted, checker, handler, audit)
    }
}

/// Makes one connection with both ends in this process: the host end (accepted like any peer) and the client end to give to
/// [`Client::connect`](crate::Client::connect). The caller runs the host end on its own thread.
///
/// The client end must never leave the process: it is not handed to another process and no descriptor of it is passed on (no fd passing), because the
/// host measured THIS process as the peer.
///
/// # Errors
/// [`InProcessRefused`].
pub fn in_process() -> Result<(HostEnd, Link), InProcessRefused> {
    let (host, client) = UnixStream::pair().map_err(InProcessRefused::Socket)?;
    let link = fs_os_unix_peer::local_link(host);
    let accepted = accept(&link).map_err(InProcessRefused::Accept)?;
    Ok((
        HostEnd { link, accepted },
        fs_os_unix_peer::local_link(client),
    ))
}
