//! The parts that decide which program may run and with whose rights: trusted program and privilege.
//!
//! Pattern: Sealed Template - sealed traits with Away defaults. The tool lists are DATA of the node (per distro), never code shared
//! across nodes; an unknown distro answers `Away(UnknownDistro)`.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::away::{Answer, AwayReason, away};
use crate::sealed::Sealed;

/// A system tool that was judged and is known by identity: path, device and inode of the judged file. Read-only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolIdentity {
    path: PathBuf,
    device: u64,
    inode: u64,
}

#[cfg_attr(
    not(unix),
    allow(dead_code, reason = "only the unix nodes make these values")
)]
impl ToolIdentity {
    pub(crate) fn new(path: PathBuf, device: u64, inode: u64) -> Self {
        Self {
            path,
            device,
            inode,
        }
    }

    /// The absolute path of the tool.
    #[must_use]
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// The device of the tool's file.
    #[must_use]
    pub const fn device(&self) -> u64 {
        self.device
    }

    /// The inode of the tool's file.
    #[must_use]
    pub const fn inode(&self) -> u64 {
        self.inode
    }
}

/// A system tool that was judged: its identity and the open handle that was judged. Only a node makes one, from the closed list of
/// its family: no field is public, so no other crate can pair a listed identity with a handle of its own.
///
/// ```compile_fail,E0451
/// fn forge(identity: fs_core_os::ToolIdentity, handle: fs_core_os::OsHandle) -> fs_core_os::TrustedTool {
///     fs_core_os::TrustedTool { identity, handle }
/// }
/// ```
#[derive(Debug)]
pub struct TrustedTool {
    identity: ToolIdentity,
    handle: crate::handle::OsHandle,
}

#[cfg_attr(
    not(unix),
    allow(dead_code, reason = "only the unix nodes make these values")
)]
impl TrustedTool {
    pub(crate) fn new(identity: ToolIdentity, handle: crate::handle::OsHandle) -> Self {
        Self { identity, handle }
    }

    /// The path, device and inode of the judged file.
    #[must_use]
    pub const fn identity(&self) -> &ToolIdentity {
        &self.identity
    }

    /// The judged handle, borrowed (run through it where the system has `fexecve` or `execveat`; never hand its number to a child).
    #[must_use]
    pub fn handle(&self) -> crate::handle::OsBorrowed<'_> {
        crate::handle::borrowed(&self.handle)
    }
}

/// The closed list of system tools of this node (`rpm`, `dpkg`, `pacman`, `pkexec`; the list is DATA of the family, filled per distro).
///
/// A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::TrustedProgramPart for Mine {}
/// ```
pub trait TrustedProgramPart: Sealed {
    /// The tool at `path`, judged by handle under the compiled system floor of the node, if its path is on the node's compiled list.
    /// The caller passes no list and no anchors: a path off the list is refused however harmless its name, and a shell, interpreter
    /// or launcher is refused by name and by identity.
    ///
    /// # Errors
    /// `Away` when the family or the distro has no list (`UnknownDistro`); `Refused(NotTrusted)` for a path off the list.
    fn trust_tool(&self, _path: &std::path::Path) -> Answer<TrustedTool> {
        away(AwayReason::NotAnswered)
    }

    /// Judges the path of a trusted tool again, from the root and under the SAME compiled floor of the node, right before a start that
    /// goes by path, and compares device, inode AND the judged handle's file with it.
    ///
    /// # Errors
    /// `Away` when the family has no list; `Refused` when the path is no longer trusted or is another file now.
    fn recheck_tool(&self, _tool: &TrustedTool) -> Answer<()> {
        away(AwayReason::NotAnswered)
    }
}

/// ONE command that needs administrator rights: a judged program and its typed arguments. Only built from a [`TrustedTool`].
///
/// ```compile_fail,E0451
/// fn forge(program: fs_core_os::ToolIdentity) -> fs_core_os::ElevatedCommand {
///     fs_core_os::ElevatedCommand { program, arguments: vec![] }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElevatedCommand {
    program: ToolIdentity,
    arguments: Vec<OsString>,
}

impl ElevatedCommand {
    /// The command: the judged `tool` and its arguments (built by the caller from a reviewed flag list, never free text from a plan).
    #[must_use]
    pub fn new(tool: &TrustedTool, arguments: Vec<OsString>) -> Self {
        Self {
            program: tool.identity.clone(),
            arguments,
        }
    }

    /// The judged program.
    #[must_use]
    pub const fn program(&self) -> &ToolIdentity {
        &self.program
    }

    /// The arguments.
    #[must_use]
    pub fn arguments(&self) -> &[OsString] {
        &self.arguments
    }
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
