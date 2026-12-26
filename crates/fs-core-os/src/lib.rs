//! The few OS facts layer 0 needs, each read ONCE and carried as a value.
//!
//! Pattern: Facade over the OS - one small function per fact, the answer a value of `fs-core-contract` or a coded refusal, never
//! a raw string. The boot id and the boot-time counter (`BootClock`, the port `TicksSource`), the facts of the peer on a Unix
//! socket (`peer_facts`, `same_user`) and the check of a private folder (`check_private_dir`, the socket folder). Every part
//! that works on a file or a folder judges it through an open handle (the no-follow rule), never by its path twice. A family
//! that has no such fact answers "none" or a refusal, and every caller then fails closed. No wire code, no process, no clock
//! of wall time here.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod boot;
#[cfg(unix)]
mod module_folder;
#[cfg(unix)]
mod peer;
#[cfg(unix)]
mod private_dir;
#[cfg(unix)]
mod process_image;
#[cfg(unix)]
mod trusted_floor;
#[cfg(unix)]
mod trusted_open;
#[cfg(unix)]
mod trusted_path;
#[cfg(unix)]
mod trusted_program;

pub use boot::BootClock;
#[cfg(unix)]
pub use module_folder::{ModuleFolderFacts, ModuleFolderRefusal, check_module_folder};
#[cfg(unix)]
pub use peer::{PeerError, peer_facts, same_user};
#[cfg(unix)]
pub use private_dir::{PrivateDirRefusal, check_private_dir, open_private_dir};
#[cfg(unix)]
pub use process_image::{ProcessImage, ProcessImageError, process_image};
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
