//! The `unix` node: the shared POSIX parts that every Unix family answers the same way.
//!
//! Pattern: Adapter + Composite - the node owns no logic of its own: each part calls the handle-based check of its module and maps
//! the refusal to a coded one (`RefusedReason`). `linux` and `apple` wrap this node and override only what is theirs. Only what is
//! portable across the Unix families lives here: the private folder, the key file and the kind of link.

use std::ffi::OsStr;
use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use rustix::fs::{FileType, Mode, OFlags};

use crate::away::{Answer, Refusal, RefusedReason};
use crate::parts::{KeyFilePart, LinkKind, LinkPart, PrivateFolder, PrivateFolderPart};
use crate::private_dir::{PrivateDirRefusal, open_private_dir};
use crate::sealed::Sealed;

/// The most bytes a key file may hold.
const KEY_FILE_MAX: usize = 64 * 1024;

/// The shared POSIX node.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnixNode;

impl Sealed for UnixNode {}

fn refused(reason: RefusedReason) -> Refusal {
    Refusal::Refused(reason)
}

impl PrivateFolderPart for UnixNode {
    fn open_private(&self, folder: &Path) -> Answer<PrivateFolder> {
        open_private_dir(folder)
            .map(PrivateFolder::new)
            .map_err(|refusal| {
                refused(match refusal {
                    PrivateDirRefusal::Unreadable(_) => RefusedReason::Unlookable,
                    PrivateDirRefusal::NotAFolder => RefusedReason::WrongKind,
                    PrivateDirRefusal::OtherOwner => RefusedReason::NotOwner,
                    _ => RefusedReason::NotPrivate,
                })
            })
    }
}

impl KeyFilePart for UnixNode {
    fn read_key(&self, folder: &PrivateFolder, name: &OsStr) -> Answer<Vec<u8>> {
        let mut parts = Path::new(name).components();
        let plain = !name.as_encoded_bytes().contains(&0)
            && matches!(parts.next(), Some(std::path::Component::Normal(one)) if one == name)
            && parts.next().is_none();
        if !plain {
            return Err(refused(RefusedReason::NotTrusted));
        }
        let handle = rustix::fs::openat(
            folder.handle(),
            name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .map_err(|_| refused(RefusedReason::Unlookable))?;
        let status = rustix::fs::fstat(&handle).map_err(|_| refused(RefusedReason::Unlookable))?;
        if FileType::from_raw_mode(status.st_mode) != FileType::RegularFile {
            return Err(refused(RefusedReason::WrongKind));
        }
        if status.st_uid != rustix::process::geteuid().as_raw() {
            return Err(refused(RefusedReason::NotOwner));
        }
        if status.st_mode & 0o077 != 0 {
            return Err(refused(RefusedReason::NotPrivate));
        }
        if status.st_nlink != 1 {
            return Err(refused(RefusedReason::TooManyLinks));
        }
        let mut bytes = Vec::new();
        File::from(handle)
            .take(KEY_FILE_MAX as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| refused(RefusedReason::Unlookable))?;
        if bytes.len() > KEY_FILE_MAX {
            return Err(refused(RefusedReason::TooLarge));
        }
        Ok(bytes)
    }
}

impl LinkPart for UnixNode {
    fn kind(&self) -> Answer<LinkKind> {
        Ok(LinkKind::LocalStream)
    }
}
