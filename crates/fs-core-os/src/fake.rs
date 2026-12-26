//! The dev-only fakes of the sealed parts, for tests of the connector, the door and the hosts.
//!
//! Pattern: Test double behind a rustc cfg - the fakes exist only when the build is run with `--cfg fs_core_os_fake` (RUSTFLAGS of a
//! test run). It is NOT a cargo feature: no `Cargo.toml` of a dependent can switch it on, and cargo's feature unification cannot carry it
//! into a release build. A build with the cfg and without `debug_assertions` (a release build) does not compile. A fake can say
//! "another user", "gone", "no pid" and a scripted boot clock, so the rows of the connector and the door need no second route. Secret
//! random is NOT faked: there is none to fake.

#[cfg(not(debug_assertions))]
compile_error!(
    "fs_core_os_fake is a test cfg: a release build must never hold the fakes of the sealed parts"
);

use fs_core_contract::PeerFacts;
use fs_core_time::{BootId, Ticks};

#[cfg(not(unix))]
use crate::away::away;
use crate::away::{Answer, AwayReason, Refusal, RefusedReason};
use crate::handle::OsBorrowed;
use crate::parts::{BootClockPart, Link, PeerPart};
use crate::sealed::Sealed;

/// A node whose peer and boot clock are scripted; every other part is away.
#[derive(Clone, Debug)]
pub struct FakeNode {
    peer: Answer<PeerFacts>,
    boot: Answer<(BootId, Ticks)>,
}

impl FakeNode {
    /// A node whose peer answers `peer` and whose boot clock answers `boot`.
    #[must_use]
    pub const fn new(peer: Answer<PeerFacts>, boot: Answer<(BootId, Ticks)>) -> Self {
        Self { peer, boot }
    }

    /// The peer is this user, this process, started at `started`.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_is(uid: u32, pid: u32, started: Ticks) -> Answer<PeerFacts> {
        Ok(PeerFacts { uid, pid, started })
    }

    /// The peer is gone.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_gone() -> Answer<PeerFacts> {
        Err(Refusal::Refused(RefusedReason::Gone))
    }

    /// The peer cannot be looked at.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_unlookable() -> Answer<PeerFacts> {
        Err(Refusal::Refused(RefusedReason::Unlookable))
    }

    /// The family names no process id: no door seat.
    ///
    /// # Errors
    /// The scripted answer itself (a refusal, or the facts for `peer_is`).
    pub const fn peer_without_pid() -> Answer<PeerFacts> {
        Err(Refusal::Away(AwayReason::NoPeerPid))
    }
}

impl Sealed for FakeNode {}

impl PeerPart for FakeNode {
    fn peer_of(&self, _end: OsBorrowed<'_>) -> Answer<PeerFacts> {
        self.peer
    }
}

impl BootClockPart for FakeNode {
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        self.boot.clone()
    }
}

/// Two connected links (unix): what the connector rows use instead of a socket they make themselves.
///
/// # Errors
/// `Away` where the family has no local stream; `Refused(Unlookable)` when the system cannot make the pair.
pub fn link_pair() -> Answer<(Link, Link)> {
    #[cfg(unix)]
    {
        let (one, two) = std::os::unix::net::UnixStream::pair()
            .map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
        Ok((Link::new(Box::new(one)), Link::new(Box::new(two))))
    }
    #[cfg(not(unix))]
    {
        away(AwayReason::NoLocalPeer)
    }
}
