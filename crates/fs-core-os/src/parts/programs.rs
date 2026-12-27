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
    not(any(target_os = "linux", target_os = "android")),
    allow(dead_code, reason = "only the linux nodes make these values so far")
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
    not(any(target_os = "linux", target_os = "android")),
    allow(dead_code, reason = "only the linux nodes make these values so far")
)]
impl TrustedTool {
    pub(crate) fn new(identity: ToolIdentity, handle: crate::handle::OsHandle) -> Self {
        Self { identity, handle }
    }

    /// TEST DOUBLE, only behind the cfg `fs_core_os_fake` (a release build with it does not compile): a tool made up for a test, with NO
    /// judgement. Its identity is `path` and the device and inode of the file it holds open (the file `path` when there is one, else
    /// `/dev/null`), so a row can run a pretended privilege that records it.
    ///
    /// # Panics
    /// When neither the file nor `/dev/null` can be opened.
    #[cfg(all(fs_core_os_fake, unix))]
    #[must_use]
    pub fn made_up_for_kit(path: &std::path::Path) -> Self {
        use std::os::unix::fs::MetadataExt as _;
        let file = std::fs::File::open(path)
            .or_else(|_| std::fs::File::open("/dev/null"))
            .expect("a file to hold open");
        let meta = file.metadata().expect("the facts of the open file");
        Self::new(
            ToolIdentity::new(path.to_path_buf(), meta.dev(), meta.ino()),
            file.into(),
        )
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

/// The id of one install plan: 128 random bits, written as 32 lowercase hex digits. The ONLY argument an elevated command carries, so no
/// free text, option or path can reach the program that runs with administrator rights.
///
/// ```
/// let id = fs_core_os::PlanId::from_hex("00112233445566778899aabbccddeeff").expect("32 hex digits");
/// assert_eq!(id.to_hex(), "00112233445566778899aabbccddeeff");
/// assert!(fs_core_os::PlanId::from_hex("--help").is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanId([u8; 16]);

impl PlanId {
    /// The id of these 128 bits (made by the plan store from the sealed random source).
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// The id read from exactly 32 lowercase hex digits; anything else (an option, a path, upper case, a wrong length) is `None`.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.as_bytes();
        if digits.len() != 32 {
            return None;
        }
        let mut bytes = [0_u8; 16];
        let (pairs, _) = digits.as_chunks::<2>();
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            let high = hex_value(pair[0])?;
            let low = hex_value(pair[1])?;
            *slot = high << 4 | low;
        }
        Some(Self(bytes))
    }

    /// The 32 lowercase hex digits.
    #[must_use]
    pub fn to_hex(&self) -> String {
        use std::fmt::Write as _;
        self.0
            .iter()
            .fold(String::with_capacity(32), |mut text, byte| {
                let _ = write!(text, "{byte:02x}");
                text
            })
    }
}

const fn hex_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

/// ONE command that needs administrator rights: a judged program and the id of ONE plan. There is no list of free arguments: the
/// program (the install helper of the family) reads the plan itself as the person and builds its own typed flags. Only built from a
/// [`TrustedTool`]; the node decides in `argv_for` whether that tool is the helper it runs.
///
/// ```compile_fail,E0451
/// fn forge(program: fs_core_os::ToolIdentity, plan: fs_core_os::PlanId) -> fs_core_os::ElevatedCommand {
///     fs_core_os::ElevatedCommand { program, plan }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElevatedCommand {
    program: ToolIdentity,
    plan: PlanId,
}

impl ElevatedCommand {
    /// The command: the judged `tool` and the plan it is to carry out.
    #[must_use]
    pub fn new(tool: &TrustedTool, plan: PlanId) -> Self {
        Self {
            program: tool.identity.clone(),
            plan,
        }
    }

    /// The judged program.
    #[must_use]
    pub const fn program(&self) -> &ToolIdentity {
        &self.program
    }

    /// The plan.
    #[must_use]
    pub const fn plan(&self) -> PlanId {
        self.plan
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
    /// Does this family have a prompt at all? A question that needs no command and no trusted program: an installer asks it BEFORE it
    /// builds a plan, and a row on a family without a prompt asks it without an install helper being there.
    ///
    /// # Errors
    /// `Away(no-elevation)` where the family cannot ask (web, ios, android, harmony); `Away(not-answered)` where the family has a prompt
    /// that is not built yet (windows). `Ok` does NOT say the install helper is installed: that is the trusted-program part's answer.
    fn can_ask(&self) -> Answer<()> {
        away(AwayReason::NoElevation)
    }

    /// The command line that runs this ONE command through the family's prompt (it does not run it).
    ///
    /// # Errors
    /// `Away` where the family cannot ask (web, ios, android, harmony); `Refused(NotTrusted)` when the command's program is not the
    /// install helper of the family (the prompt never starts any other program). Honest limit (card): the polkit rule of the helper
    /// being `auth_admin` is read by a later part that runs `pkaction`; polkit's own default for `pkexec` is `auth_admin` too.
    fn argv_for(&self, _command: &ElevatedCommand) -> Answer<Vec<OsString>> {
        away(AwayReason::NoElevation)
    }
}
