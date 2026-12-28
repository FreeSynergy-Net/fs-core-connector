//! A file of the person passed into an output (a picture, a download) under rules that no name can talk around.
//!
//! Pattern: Guard over an open handle - the file is opened ONCE without following a link and without blocking, and every question
//! (is it a regular file, how many names has it, how big is it) is asked of that open handle. A link, a device, a pipe, a folder, a
//! hard link (a second name of a file somewhere else) and a file over the limit are refused; the bytes are read through the
//! handle, at most the limit plus one, so a file that grew meanwhile is refused too. The way to the file is the caller's rule.

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use rustix::fs::{CWD, FileType, Mode, OFlags};
use rustix::io::Errno;

use crate::output_folder::{OutputFolder, OutputRefusal};

/// The bytes of a passed file, judged.
#[derive(Debug)]
pub struct PassedFile {
    bytes: Vec<u8>,
}

impl PassedFile {
    /// Opens and reads the regular file at `path`: one name only, at most `limit` bytes.
    ///
    /// # Errors
    /// [`OutputRefusal::Symlink`], [`OutputRefusal::NotRegular`], [`OutputRefusal::HardLink`], [`OutputRefusal::TooBig`] or
    /// [`OutputRefusal::Unreadable`].
    pub fn read(path: &Path, limit: u64) -> Result<Self, OutputRefusal> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let fd = rustix::fs::openat(CWD, path, flags, Mode::empty()).map_err(|e| {
            if e == Errno::LOOP {
                OutputRefusal::Symlink
            } else {
                OutputRefusal::Unreadable
            }
        })?;
        let stat = rustix::fs::fstat(&fd).map_err(|_| OutputRefusal::Unreadable)?;
        if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
            return Err(OutputRefusal::NotRegular);
        }
        if stat.st_nlink > 1 {
            return Err(OutputRefusal::HardLink);
        }
        if u64::try_from(stat.st_size).map_or(true, |size| size > limit) {
            return Err(OutputRefusal::TooBig);
        }
        let mut bytes = Vec::new();
        File::from(fd)
            .take(limit.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|_| OutputRefusal::Unreadable)?;
        if u64::try_from(bytes.len()).map_or(true, |n| n > limit) {
            return Err(OutputRefusal::TooBig);
        }
        Ok(Self { bytes })
    }

    /// The bytes that were read.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl OutputFolder {
    /// Passes the file at `source` into the output as the new file `relative`, byte for byte, under the rules of [`PassedFile`].
    ///
    /// # Errors
    /// The refusals of [`PassedFile::read`] and of [`OutputFolder::write_file`].
    pub fn pass_file(
        &mut self,
        relative: &Path,
        source: &Path,
        limit: u64,
    ) -> Result<(), OutputRefusal> {
        let file = PassedFile::read(source, limit)?;
        self.write_file(relative, file.bytes())
    }
}
