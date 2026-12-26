//! The parts that judge a folder or a file through an open handle: private folder, trusted path, file handle, key file.
//!
//! Pattern: Sealed Template - sealed traits with Away defaults; every judgement is made on the open handle (the no-follow rule),
//! never on a path twice.

use std::fs::File;
use std::path::Path;

use crate::away::{Answer, AwayReason, away};
use crate::handle::OsHandle;
use crate::sealed::Sealed;

/// A folder that is private to this person, held open.
pub struct PrivateFolder {
    /// The open handle of the folder.
    pub handle: OsHandle,
}

/// Open a folder that only this person owns and can write.
///
/// A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::PrivateFolderPart for Mine {}
/// ```
pub trait PrivateFolderPart: Sealed {
    /// Opens the folder through a no-follow handle and judges owner and mode on the handle.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when the folder is not private.
    fn open_private(&self, _folder: &Path) -> Answer<PrivateFolder> {
        away(AwayReason::NotAnswered)
    }
}

/// Who may own the way to a trusted path (the floor only narrows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathFloor {
    /// Root or this person.
    Person,
    /// Root only, below the compiled system folders.
    System,
}

/// What a trusted path must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathTarget {
    /// A regular file.
    File,
    /// A folder.
    Folder,
}

/// A file or folder that was judged, held open: the facts come from the handle.
pub struct Judged {
    /// The open handle that was judged.
    pub handle: OsHandle,
    /// The device of the thing.
    pub device: u64,
    /// The inode of the thing.
    pub inode: u64,
}

/// Judge a path by handle, ancestor by ancestor.
///
/// A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::TrustedPathPart for Mine {}
/// ```
pub trait TrustedPathPart: Sealed {
    /// Walks the path by handle and hands back the final handle with its facts.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when a link, a foreign owner or a writable way is met.
    fn judge(&self, _path: &Path, _floor: PathFloor, _target: PathTarget) -> Answer<Judged> {
        away(AwayReason::NotAnswered)
    }
}

/// Open and reopen files by handle.
///
/// `reopen_for_read` takes the JUDGED handle type, never a bare handle. A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::FileHandlePart for Mine {}
/// ```
pub trait FileHandlePart: Sealed {
    /// Opens a name below a judged folder with no-follow and judges the file on the handle.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when the file is not a plain file of the right owner.
    fn open_in(&self, _folder: &Judged, _name: &Path) -> Answer<Judged> {
        away(AwayReason::NotAnswered)
    }

    /// A readable file from a judged handle.
    ///
    /// # Errors
    /// `Away` when the family has no such rule; `Refused` when the handle cannot be read as a file.
    fn reopen_for_read(&self, _judged: &Judged) -> Answer<File> {
        away(AwayReason::NotAnswered)
    }
}

/// Read a secret key file through a private folder.
///
/// A crate outside `fs-core-os` cannot implement this trait:
/// ```compile_fail,E0277
/// struct Mine;
/// impl fs_core_os::KeyFilePart for Mine {}
/// ```
pub trait KeyFilePart: Sealed {
    /// The bytes of a key file below a private folder; loose permissions are refused.
    ///
    /// # Errors
    /// `Away` when the family has no such rule (Windows until its ACL rule has rows); `Refused` when the file is loose or wrong.
    fn read_key(&self, _folder: &PrivateFolder, _name: &str) -> Answer<Vec<u8>> {
        away(AwayReason::NotAnswered)
    }
}
