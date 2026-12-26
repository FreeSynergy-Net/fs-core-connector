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

mod away;
mod boot;
#[cfg(fs_core_os_fake)]
pub mod fake;
mod handle;
#[cfg(unix)]
mod link_unix;
#[cfg(unix)]
mod module_folder;
mod node;
mod parts;
#[cfg(unix)]
mod peer;
#[cfg(unix)]
mod private_dir;
#[cfg(unix)]
mod process_image;
mod random;
mod sealed;
#[cfg(unix)]
mod trusted_floor;
#[cfg(unix)]
mod trusted_open;
#[cfg(unix)]
mod trusted_path;
#[cfg(unix)]
mod trusted_program;

pub use away::{Answer, AwayReason, Refusal, RefusedReason, away};
pub use boot::BootClock;
pub use handle::{OsBorrowed, OsHandle};
#[cfg(unix)]
pub use module_folder::{ModuleFolderFacts, ModuleFolderRefusal, check_module_folder};
pub use node::{OsNode, RootNode};
pub use parts::{
    BootClockPart, Duplex, ElevatedCommand, FileHandlePart, ImageIdentity, Judged, KeyFilePart,
    Link, LinkKind, LinkPart, PackageSystemPart, PathFloor, PathTarget, PeerPart, PlacesPart,
    PrivateFolder, PrivateFolderPart, PrivilegePart, ProcessImagePart, ProcessesPart, ToolIdentity,
    TrustedPathPart, TrustedProgramPart,
};
#[cfg(unix)]
pub use peer::{PeerError, peer_facts, same_user};
#[cfg(unix)]
pub use private_dir::{PrivateDirRefusal, check_private_dir, open_private_dir};
#[cfg(unix)]
pub use process_image::{ProcessImage, ProcessImageError, process_image};
pub use random::random;
#[cfg(unix)]
pub use trusted_floor::PACKAGED_MODULES;
#[cfg(unix)]
pub use trusted_open::{Install, open_in_folder, reopen_for_read};
#[cfg(unix)]
pub use trusted_path::{
    Floor, FloorRefusal, Target, TrustedFacts, TrustedPathRefusal, check_trusted_path,
};
#[cfg(unix)]
pub use trusted_program::{ProgramRefusal, TrustedProgram, trust_system_tool};
