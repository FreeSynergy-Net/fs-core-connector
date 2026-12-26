//! The parts that decide which program may run and with whose rights: trusted program and privilege.
//!
//! Pattern: Sealed Template - sealed traits with Away defaults. The tool lists are DATA of the node (per distro), never code shared
//! across nodes; an unknown distro answers `Away(UnknownDistro)`.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::away::{Answer, AwayReason, away};
use crate::sealed::Sealed;

/// A system tool that was judged and is known by identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolIdentity {
    /// The absolute path of the tool.
    pub path: PathBuf,
    /// The device of the tool's file.
    pub device: u64,
    /// The inode of the tool's file.
    pub inode: u64,
}

/// The closed list of system tools (`rpm`, `dpkg`, `pacman`, `pkexec`) of this node.
///
/// A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::TrustedProgramPart for Mine {}
/// ```
pub trait TrustedProgramPart: Sealed {
    /// The identity of a tool of the closed list, judged by handle; any name off the list is refused.
    ///
    /// # Errors
    /// `Away` when the family or the distro has no list (`UnknownDistro`); `Refused(NotTrusted)` for a name off the list.
    fn trust_tool(&self, _name: &str) -> Answer<ToolIdentity> {
        away(AwayReason::NotAnswered)
    }
}

/// ONE command that needs administrator rights: a judged program and its typed arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElevatedCommand {
    /// The judged program.
    pub program: ToolIdentity,
    /// The arguments, built by the caller from a reviewed flag list (never free text from a plan).
    pub arguments: Vec<OsString>,
}

/// Ask the person for administrator rights for exactly ONE command: never cached, never silent.
///
/// A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::PrivilegePart for Mine {}
/// ```
pub trait PrivilegePart: Sealed {
    /// The command line that runs this ONE command through the family's prompt (it does not run it).
    ///
    /// # Errors
    /// `Away` where the family cannot ask (web, ios, android, harmony); `Refused` when the prompt rule is not `auth_admin`.
    fn argv_for(&self, _command: &ElevatedCommand) -> Answer<Vec<OsString>> {
        away(AwayReason::NoElevation)
    }
}
