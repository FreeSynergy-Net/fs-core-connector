//! The `android` node: the Linux kernel's peer and boot clock on top of the shared POSIX node, everything else away.
//!
//! Pattern: Adapter - it forwards the two parts the Linux kernel answers to `LinuxNode` and leaves the rest to the Away defaults.

use fs_core_contract::PeerFacts;
use fs_core_time::{BootId, Ticks};

use crate::away::Answer;
use crate::handle::OsBorrowed;
use crate::linux_node::LinuxNode;
use crate::parts::{BootClockPart, PeerPart};
use crate::sealed::Sealed;

/// The Android node: the kernel is Linux, so the peer and the boot clock are the Linux ones, and it takes the shared POSIX parts; what
/// a desktop answers through `O_PATH` handles, system packages and tool lists is AWAY on Android (it opts in per part, later). The
/// compiled node is picked only for `target_os = "android"`; it is compiled on Linux too so that its answers are tested.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(
    not(any(test, target_os = "android")),
    expect(
        dead_code,
        reason = "only an Android build picks it in this_node; the unit tests build it on Linux"
    )
)]
pub struct AndroidNode;

impl Sealed for AndroidNode {}

impl PeerPart for AndroidNode {
    fn peer_of(&self, end: OsBorrowed<'_>) -> Answer<PeerFacts> {
        LinuxNode.peer_of(end)
    }

    fn is_same_user(&self, peer: &PeerFacts) -> Answer<bool> {
        LinuxNode.is_same_user(peer)
    }

    fn peer_process(&self, peer: &PeerFacts) -> Answer<crate::handle::OsHandle> {
        LinuxNode.peer_process(peer)
    }
}

impl BootClockPart for AndroidNode {
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        LinuxNode.boot_ticks()
    }
}
