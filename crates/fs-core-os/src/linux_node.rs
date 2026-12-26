//! The `linux` node: the Linux kernel's own parts on top of the shared POSIX node.
//!
//! Pattern: Adapter + Composite - it wraps `UnixNode` (the private folder, the key file, the link kind) and answers what only the
//! Linux kernel gives: the peer from `SO_PEERCRED` and `/proc`, the process image from a pidfd, the boot clock from `CLOCK_BOOTTIME`,
//! and the trusted path, the file handle, the module folder and the trusted program through `O_PATH` handles. The rich checks of the
//! modules stay crate-private; each part maps their refusal to a coded one.

use std::ffi::OsStr;
use std::fs::File;
use std::os::fd::AsFd as _;
use std::path::{Path, PathBuf};

use crate::away::{Answer, Refusal, RefusedReason};
use crate::boot::BootClock;
use crate::handle::OsBorrowed;
use crate::module_folder::{ModuleFolderRefusal, check_module_folder};
use crate::parts::{
    BootClockPart, FileHandlePart, ImageIdentity, Install, Judged, ModuleFolder, ModuleFolderPart,
    PACKAGED_MODULES, PathFloor, PathTarget, PeerPart, ProcessImagePart, ToolIdentity,
    TrustedPathPart, TrustedProgramPart, TrustedTool,
};
use crate::peer::{PeerError, peer_facts, same_user};
use crate::process_image::{ProcessImageError, process_image};
use crate::sealed::Sealed;
use crate::trusted_floor::{Floor, FloorRefusal};
use crate::trusted_open;
use crate::trusted_path::{Target, TrustedFacts, TrustedPathRefusal, check_trusted_path};
use crate::trusted_program::{ProgramRefusal, TrustedProgram, trust_system_tool};
use fs_core_contract::PeerFacts;
use fs_core_time::{BootId, Ticks, TicksSource as _};

/// The Linux node (and Android: the kernel is Linux).
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxNode;

impl Sealed for LinuxNode {}

fn refused(reason: RefusedReason) -> Refusal {
    Refusal::Refused(reason)
}

pub(crate) fn reason_of_path(refusal: TrustedPathRefusal) -> RefusedReason {
    match refusal {
        TrustedPathRefusal::Symlink => RefusedReason::SymbolicLink,
        TrustedPathRefusal::WrongOwner => RefusedReason::NotOwner,
        TrustedPathRefusal::Writable => RefusedReason::WritableByOthers,
        TrustedPathRefusal::NotTheTarget | TrustedPathRefusal::SpecialBits => {
            RefusedReason::WrongKind
        }
        TrustedPathRefusal::Unreadable => RefusedReason::Unlookable,
        _ => RefusedReason::NotTrusted,
    }
}

fn floor_of(floor: &PathFloor) -> Answer<Floor> {
    match floor {
        PathFloor::Person => Ok(Floor::person()),
        PathFloor::System { anchors } => {
            Floor::system(anchors).map_err(|_: FloorRefusal| refused(RefusedReason::NotTrusted))
        }
    }
}

fn target_of(target: PathTarget) -> Target {
    match target {
        PathTarget::File => Target::RegularFile,
        PathTarget::Folder => Target::Folder,
    }
}

fn judged_of(facts: TrustedFacts) -> Judged {
    let (device, inode) = (facts.device(), facts.inode());
    Judged::new(facts.into_handle(), device, inode)
}

fn facts_of(judged: &Judged) -> Answer<TrustedFacts> {
    let handle = judged
        .owned_handle()
        .try_clone()
        .map_err(|_| refused(RefusedReason::Unlookable))?;
    Ok(TrustedFacts::from_parts(
        handle,
        judged.device(),
        judged.inode(),
    ))
}

impl PeerPart for LinuxNode {
    fn peer_of(&self, end: OsBorrowed<'_>) -> Answer<PeerFacts> {
        peer_facts(&end).map_err(|error| match error {
            PeerError::NoProcessId => Refusal::Away(crate::away::AwayReason::NoPeerPid),
            PeerError::Gone => refused(RefusedReason::Gone),
            _ => refused(RefusedReason::Unlookable),
        })
    }

    fn is_same_user(&self, peer: &PeerFacts) -> Answer<bool> {
        Ok(same_user(peer))
    }
}

impl ProcessImagePart for LinuxNode {
    fn image_of(&self, process: OsBorrowed<'_>) -> Answer<ImageIdentity> {
        process_image(&process)
            .map(|image| ImageIdentity {
                path: image.path,
                device: image.device,
                inode: image.inode,
            })
            .map_err(|error| match error {
                ProcessImageError::Gone => refused(RefusedReason::Gone),
                _ => refused(RefusedReason::Unlookable),
            })
    }
}

impl BootClockPart for LinuxNode {
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        BootClock
            .read()
            .ok_or_else(|| refused(RefusedReason::Unlookable))
    }
}

impl TrustedPathPart for LinuxNode {
    fn judge(&self, path: &Path, floor: &PathFloor, target: PathTarget) -> Answer<Judged> {
        let floor = floor_of(floor)?;
        check_trusted_path(path, &floor, target_of(target))
            .map(judged_of)
            .map_err(|refusal| refused(reason_of_path(refusal)))
    }
}

impl FileHandlePart for LinuxNode {
    fn open_in(
        &self,
        folder: &Judged,
        name: &OsStr,
        install: Install,
        target: PathTarget,
    ) -> Answer<Judged> {
        let facts = facts_of(folder)?;
        let handle = trusted_open::open_in_folder(&facts, name, install, target_of(target))
            .map_err(|refusal| refused(reason_of_path(refusal)))?;
        let status =
            rustix::fs::fstat(handle.as_fd()).map_err(|_| refused(RefusedReason::Unlookable))?;
        Ok(Judged::new(handle, status.st_dev, status.st_ino))
    }

    fn reopen_for_read(&self, judged: &Judged) -> Answer<File> {
        trusted_open::reopen_for_read(judged.handle())
            .map_err(|refusal| refused(reason_of_path(refusal)))
    }
}

impl ModuleFolderPart for LinuxNode {
    fn check_module_folder(
        &self,
        folder: &Path,
        file_name: &OsStr,
        install: Install,
    ) -> Answer<ModuleFolder> {
        let packaged = install == Install::Packaged;
        let floor = if packaged {
            floor_of(&PathFloor::System {
                anchors: vec![PathBuf::from(PACKAGED_MODULES)],
            })?
        } else {
            Floor::person()
        };
        let facts =
            check_module_folder(folder, file_name, packaged, &floor).map_err(|refusal| {
                refused(match refusal {
                    ModuleFolderRefusal::Folder(inner) => reason_of_path(inner),
                    ModuleFolderRefusal::File | ModuleFolderRefusal::SpecialBits => {
                        RefusedReason::WrongKind
                    }
                    ModuleFolderRefusal::Owner => RefusedReason::NotOwner,
                    _ => RefusedReason::NotTrusted,
                })
            })?;
        let (folder, file) = facts.into_parts();
        Ok(ModuleFolder::new(judged_of(folder), file))
    }
}

/// The closed list of this node: the system tools that may run as root (the package tools and the prompt tool). It is DATA of the
/// family, compiled in: a caller passes no list, so no caller can widen it. The distro card narrows it per distro (`rpm` on fedora,
/// `dpkg` on debian, `pacman` on arch) and answers it Away for an unknown distro.
const SYSTEM_TOOLS: &[&str] = &[
    "/usr/bin/rpm",
    "/usr/bin/dpkg",
    "/usr/bin/pacman",
    "/usr/bin/pkexec",
    "/usr/bin/pkaction",
];

/// The install helper of this node: the ONLY program the prompt runs with administrator rights (see `linux_privilege`). Unit tests use
/// the harmless `/usr/bin/true` in its place.
#[cfg(not(test))]
pub(crate) const INSTALL_HELPER: &str = "/usr/bin/fs-install-helper";
#[cfg(test)]
pub(crate) const INSTALL_HELPER: &str = "/usr/bin/true";

/// The folders the compiled system floor of this node anchors to (each below the compiled system set of the floor). `/usr/sbin` is not one: on a merged-usr system it is a link, and an anchor that is a link is refused.
const SYSTEM_ANCHORS: &[&str] = &["/usr/bin"];

fn system_tools() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut tools: Vec<PathBuf> = SYSTEM_TOOLS.iter().map(PathBuf::from).collect();
    // the install helper is on the list; the unit tests need a real, harmless tool of the host in its place and one that is not the helper
    tools.push(PathBuf::from(INSTALL_HELPER));
    #[cfg(test)]
    tools.push(PathBuf::from("/usr/bin/id"));
    tools
}

fn system_floor() -> Answer<Floor> {
    floor_of(&PathFloor::System {
        anchors: SYSTEM_ANCHORS.iter().map(PathBuf::from).collect(),
    })
}

impl TrustedProgramPart for LinuxNode {
    fn trust_tool(&self, path: &Path) -> Answer<TrustedTool> {
        let floor = system_floor()?;
        let program = trust_system_tool(path, &floor, &system_tools()).map_err(|refusal| {
            refused(match refusal {
                ProgramRefusal::Path(inner) => reason_of_path(inner),
                ProgramRefusal::Changed => RefusedReason::Gone,
                _ => RefusedReason::NotTrusted,
            })
        })?;
        Ok(tool_of(program))
    }

    fn recheck_tool(&self, tool: &TrustedTool) -> Answer<()> {
        let floor = system_floor()?;
        let identity = tool.identity();
        // the path must still be on the compiled list, then judged again from the root
        if !system_tools()
            .iter()
            .any(|listed| listed == identity.path())
        {
            return Err(refused(RefusedReason::NotTrusted));
        }
        let now = check_trusted_path(identity.path(), &floor, Target::RegularFile)
            .map_err(|refusal| refused(reason_of_path(refusal)))?;
        // and the judged handle itself must still be the same file
        let held =
            rustix::fs::fstat(tool.handle()).map_err(|_| refused(RefusedReason::Unlookable))?;
        let same_path = now.device() == identity.device() && now.inode() == identity.inode();
        if same_path && held.st_dev == identity.device() && held.st_ino == identity.inode() {
            Ok(())
        } else {
            Err(refused(RefusedReason::Gone))
        }
    }
}

fn tool_of(program: TrustedProgram) -> TrustedTool {
    let identity = ToolIdentity::new(
        program.path().to_path_buf(),
        program.device(),
        program.inode(),
    );
    TrustedTool::new(identity, program.into_handle())
}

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
}

impl BootClockPart for AndroidNode {
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        LinuxNode.boot_ticks()
    }
}
