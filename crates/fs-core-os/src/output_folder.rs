//! The output folder door: where a build puts a tree of files (a static website, an export) so that nothing can be swapped under it.
//!
//! Pattern: Guard over an open handle - the folder is opened ONCE without following a link; it is new or empty; every folder and file
//! below it is made relative to the handle of the folder above (`mkdirat`, `openat` with `O_NOFOLLOW`, files with `O_EXCL`), so a
//! name that was swapped for a link between two steps is refused, never followed. Nothing is looked up twice by path. A folder that
//! is dropped without [`OutputFolder::finish`] removes everything it wrote (and itself, when it made the folder): a refused build
//! leaves nothing behind. This judges the folder itself and what is made below it; the way TO the folder is the job of the trusted
//! path rule when the place matters. Unix only: the Windows port is a card.

use std::fs::File;
use std::io::Write as _;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, CWD, Dir, FileType, Mode, OFlags};
use rustix::io::Errno;

/// The deepest folder nesting below the output folder.
pub const MAX_DEPTH: usize = 32;

/// The longest name, in bytes (the limit of the common file systems).
pub const MAX_NAME: usize = 255;

/// Why an output or a passed file is refused.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub enum OutputRefusal {
    /// The output place is not a folder.
    NotAFolder,
    /// The place, or a part below it, is a link (a link is never followed).
    Symlink,
    /// The output folder already holds something.
    NotEmpty,
    /// A file with this name is already there (a file is never overwritten).
    AlreadyThere,
    /// A relative path is not plain names (absolute, `.`, `..`, empty, a NUL, too long).
    NotAName,
    /// The relative path is deeper than [`MAX_DEPTH`].
    TooDeep,
    /// The folder or a file cannot be made.
    Unwritable,
    /// A passed file is not a regular file.
    NotRegular,
    /// A passed file has more than one name (a hard link).
    HardLink,
    /// A passed file is bigger than the limit.
    TooBig,
    /// A passed file cannot be opened or read.
    Unreadable,
}

impl OutputRefusal {
    /// The code of the refusal (text objects name it, never a sentence here).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotAFolder => "not-a-folder",
            Self::Symlink => "symlink",
            Self::NotEmpty => "not-empty",
            Self::AlreadyThere => "already-there",
            Self::NotAName => "not-a-name",
            Self::TooDeep => "too-deep",
            Self::Unwritable => "unwritable",
            Self::NotRegular => "not-regular",
            Self::HardLink => "hard-link",
            Self::TooBig => "too-big",
            Self::Unreadable => "unreadable",
        }
    }
}

impl std::fmt::Display for OutputRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for OutputRefusal {}

/// The output folder: new or empty, written only through its handle.
#[derive(Debug)]
pub struct OutputFolder {
    root: OwnedFd,
    path: PathBuf,
    made: bool,
    done: bool,
}

/// The folder (or the thing) `name` below `dir`, opened as a folder without following a link.
fn open_folder_at(dir: &impl std::os::fd::AsFd, name: &Path) -> Result<OwnedFd, OutputRefusal> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    match rustix::fs::openat(dir, name, flags, Mode::empty()) {
        Ok(fd) => Ok(fd),
        Err(Errno::LOOP | Errno::NOTDIR) => {
            let kind = rustix::fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)
                .map(|s| FileType::from_raw_mode(s.st_mode));
            Err(if kind == Ok(FileType::Symlink) {
                OutputRefusal::Symlink
            } else {
                OutputRefusal::NotAFolder
            })
        }
        Err(_) => Err(OutputRefusal::Unwritable),
    }
}

impl OutputFolder {
    /// Opens the output folder at `path`: made when it is not there, used when it is there and EMPTY.
    ///
    /// # Errors
    /// [`OutputRefusal::Symlink`] or [`OutputRefusal::NotAFolder`] for what is there, [`OutputRefusal::NotEmpty`] when it holds
    /// anything, [`OutputRefusal::Unwritable`] when it cannot be made or opened.
    pub fn open(path: &Path) -> Result<Self, OutputRefusal> {
        let made = match rustix::fs::mkdirat(CWD, path, Mode::from_raw_mode(0o755)) {
            Ok(()) => true,
            Err(Errno::EXIST) => false,
            Err(_) => return Err(OutputRefusal::Unwritable),
        };
        let root = open_folder_at(&CWD, path)?;
        let mut folder = Self {
            root,
            path: path.to_path_buf(),
            made,
            done: false,
        };
        if !made && !folder.is_empty()? {
            // Not ours: nothing may be removed, so it is never dropped as a started output.
            folder.done = true;
            return Err(OutputRefusal::NotEmpty);
        }
        Ok(folder)
    }

    fn is_empty(&self) -> Result<bool, OutputRefusal> {
        let dir = Dir::read_from(&self.root).map_err(|_| OutputRefusal::Unwritable)?;
        for entry in dir {
            let entry = entry.map_err(|_| OutputRefusal::Unwritable)?;
            if entry.file_name().to_bytes() != b"." && entry.file_name().to_bytes() != b".." {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Writes `bytes` as the NEW file `relative` below the folder (the folders on the way are made); never overwrites.
    ///
    /// # Errors
    /// [`OutputRefusal::NotAName`] or [`OutputRefusal::TooDeep`] for the path, [`OutputRefusal::Symlink`] for a link on the way,
    /// [`OutputRefusal::AlreadyThere`] for an existing file, [`OutputRefusal::Unwritable`] otherwise.
    pub fn write_file(&mut self, relative: &Path, bytes: &[u8]) -> Result<(), OutputRefusal> {
        let names = plain_names(relative)?;
        let (file_name, folders) = names.split_last().ok_or(OutputRefusal::NotAName)?;
        let mut here: Option<OwnedFd> = None;
        for name in folders {
            let dir = here.as_ref().map_or_else(|| self.root.as_fd(), AsFd::as_fd);
            match rustix::fs::mkdirat(dir, name, Mode::from_raw_mode(0o755)) {
                Ok(()) | Err(Errno::EXIST) => {}
                Err(_) => return Err(OutputRefusal::Unwritable),
            }
            let next = open_folder_at(&dir, Path::new(name))?;
            here = Some(next);
        }
        let dir = here.as_ref().map_or_else(|| self.root.as_fd(), AsFd::as_fd);
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let fd =
            rustix::fs::openat(dir, file_name, flags, Mode::from_raw_mode(0o644)).map_err(|e| {
                if e == Errno::EXIST {
                    OutputRefusal::AlreadyThere
                } else {
                    OutputRefusal::Unwritable
                }
            })?;
        let mut file = File::from(fd);
        file.write_all(bytes)
            .map_err(|_| OutputRefusal::Unwritable)?;
        file.sync_all().map_err(|_| OutputRefusal::Unwritable)
    }

    /// Keeps what was written: the folder is not cleared when it is dropped.
    pub fn finish(mut self) {
        self.done = true;
    }

    /// Removes everything below the folder, by handle (a name is never looked up through a link).
    fn clear(dir: &OwnedFd) {
        let Ok(entries) = Dir::read_from(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_owned();
            if name.to_bytes() == b"." || name.to_bytes() == b".." {
                continue;
            }
            let is_folder = rustix::fs::statat(dir, name.as_c_str(), AtFlags::SYMLINK_NOFOLLOW)
                .is_ok_and(|s| FileType::from_raw_mode(s.st_mode) == FileType::Directory);
            if is_folder {
                if let Ok(sub) =
                    open_folder_at(dir, Path::new(std::ffi::OsStr::from_bytes(name.to_bytes())))
                {
                    Self::clear(&sub);
                }
                let _ = rustix::fs::unlinkat(dir, name.as_c_str(), AtFlags::REMOVEDIR);
            } else {
                let _ = rustix::fs::unlinkat(dir, name.as_c_str(), AtFlags::empty());
            }
        }
    }
}

impl Drop for OutputFolder {
    fn drop(&mut self) {
        if self.done {
            return;
        }
        Self::clear(&self.root);
        if self.made {
            let _ = rustix::fs::unlinkat(CWD, self.path.as_path(), AtFlags::REMOVEDIR);
        }
    }
}

/// The plain names of a relative path: no root, no `.`, no `..`, no empty part, no NUL, each at most [`MAX_NAME`] bytes.
fn plain_names(relative: &Path) -> Result<Vec<std::ffi::OsString>, OutputRefusal> {
    let mut names = Vec::new();
    for part in relative.components() {
        match part {
            std::path::Component::Normal(name) => {
                let bytes = name.as_bytes();
                if bytes.is_empty() || bytes.len() > MAX_NAME || bytes.contains(&0) {
                    return Err(OutputRefusal::NotAName);
                }
                names.push(name.to_os_string());
            }
            _ => return Err(OutputRefusal::NotAName),
        }
    }
    if names.is_empty() {
        return Err(OutputRefusal::NotAName);
    }
    if names.len() > MAX_DEPTH {
        return Err(OutputRefusal::TooDeep);
    }
    Ok(names)
}
