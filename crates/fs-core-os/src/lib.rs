//! The few OS facts layer 0 needs, each read ONCE and carried as a value.
//!
//! Pattern: Facade over the OS - one small function per fact, the answer a value of `fs-core-contract` or a coded refusal, never
//! a raw string. The boot id and the boot-time counter (`BootClock`, the port `TicksSource`), the facts of the peer on a Unix
//! socket (`peer_facts`, `same_user`) and the check of a private folder (`check_private_dir`, the socket folder). Every part
//! that works on a file or a folder judges it through an open handle (the no-follow rule), never by its path twice. A family
//! that has no such fact answers "none" or a refusal, and every caller then fails closed. No wire code, no process, no clock
//! of wall time here.
//!
//! The parts: every OS behaviour is a PART on a family node (`OsNode`), each with an `Away` default; the root node answers every part
//! away. The security parts are sealed (only this crate's nodes implement them) and `random` is a function chosen inside this crate,
//! never passed in. The free functions below are wrapped by the unix node in the next head.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

#[cfg(any(target_os = "linux", target_os = "android"))]
mod android_node;
mod away;
mod boot;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod distro;
#[cfg(fs_core_os_fake)]
pub mod fake;
mod handle;
mod harmony_node;
#[cfg(unix)]
mod key_sweep;
#[cfg(fs_core_os_fake)]
pub mod kit;
#[cfg(unix)]
mod link_unix;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod linux_node;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod linux_privilege;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod module_folder;
mod node;
mod nodes;
mod package_system;
mod parts;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod peer;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod peer_process;
mod platform;
#[cfg(unix)]
mod private_dir;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod process_image;
mod random;
mod sealed;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod trusted_floor;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod trusted_open;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod trusted_path;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod trusted_program;
#[cfg(unix)]
mod output_folder;
#[cfg(unix)]
mod passed_file;
#[cfg(unix)]
mod unix_node;
mod web_node;
mod windows_node;

pub use away::{Answer, AwayReason, Refusal, RefusedReason, away};
pub use boot::BootClock;
pub use handle::{OsBorrowed, OsHandle};
pub use harmony_node::HarmonyNode;
pub use node::{OsNode, RootNode};
#[cfg(unix)]
pub use nodes::local_link;
pub use nodes::this_node;
pub use package_system::{
    ALLOWED_FLAGS, Anchor, Argument, BUFFER_BYTES, ElevatedRun, ElevationEnd, ElevationStage,
    Ended, Fact, Fingerprint, Finished, InstallScope, KeyId, Launch, MAX_BYTES, MAX_FILES,
    MAX_LINES, NAME_MAX, Native, Order, Origin, OsRefusal, OsRefusalKind, PACKAGE_STATE,
    PackageFiles, PackageSystem, PackageSystemName, PackageWork, PlaceRefusal, Prepared, Presence,
    PrivatePath, Privilege, RepoId, RootRun, RunOutput, SignatureClaim, Staged, SystemVersion,
    TailBuffer, Together, parts_are_plain,
};
pub use parts::{
    BootClockPart, Duplex, ElevatedCommand, FileHandlePart, ImageIdentity, Install, Judged,
    KeyFilePart, Link, LinkKind, LinkPart, ModuleFolder, ModuleFolderPart, PACKAGED_MODULES,
    PLAN_ID_DOMAIN, PackageSystemPart, PathFloor, PathTarget, PeerPart, PlacesPart, PlanId,
    PrivateFolder, PrivateFolderPart, PrivilegePart, ProcessImagePart, ProcessesPart, SYSTEM_DATA,
    ToolIdentity, TrustedPathPart, TrustedProgramPart, TrustedTool,
};
pub use platform::{PlatformWords, TripleRow, WordsError};
#[cfg(unix)]
pub use output_folder::{MAX_DEPTH, MAX_NAME, OutputFolder, OutputRefusal};
#[cfg(unix)]
pub use passed_file::PassedFile;
pub use random::random;
pub use web_node::WebNode;
pub use windows_node::WindowsNode;

#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
use {
    module_folder::{ModuleFolderRefusal, check_module_folder},
    trusted_floor::{Floor, FloorRefusal},
    trusted_open::{open_in_folder, reopen_for_read},
    trusted_path::{Target, TrustedPathRefusal, check_trusted_path},
    trusted_program::{ProgramRefusal, trust_system_tool},
};
#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod test_distro;
#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod test_linux_node;
#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod test_module_folder;
#[cfg(test)]
mod test_platform;
#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod test_root_state;
#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod test_trusted_path;
#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod test_trusted_program;
#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod test_web_windows;
