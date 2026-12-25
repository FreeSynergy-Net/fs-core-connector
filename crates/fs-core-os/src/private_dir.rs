//! The check of a private folder (the folder of a socket): a folder, owned by this user, with the mode 0700.
//!
//! Pattern: Guard - the folder is opened ONCE, without following a link, and every question (is it a folder, whose is it, which
//! mode) is asked of that open handle, so a path swapped for a link between the check and the use cannot pass. This checks the
//! folder itself; the ancestors are the job of the trusted path rule.

use std::fs::OpenOptions;
use std::io;
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

/// Why a folder is not private.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrivateDirRefusal {
    /// There is nothing there, or it cannot be opened (the system says what).
    Unreadable(io::ErrorKind),
    /// It is no folder (a file, or a link: a link is never followed).
    NotAFolder,
    /// It belongs to another user.
    OtherOwner,
    /// Its mode is not 0700 (the permission bits that are set are named).
    NotPrivate(u32),
}

impl std::fmt::Display for PrivateDirRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable(kind) => write!(f, "the folder cannot be opened: {kind}"),
            Self::NotAFolder => f.write_str("it is no folder (a link is never followed)"),
            Self::OtherOwner => f.write_str("the folder belongs to another user"),
            Self::NotPrivate(mode) => write!(
                f,
                "the folder is not private: mode {mode:04o}, it must be 0700"
            ),
        }
    }
}

impl std::error::Error for PrivateDirRefusal {}

/// The folder `dir` must be a private folder of this user: a folder, the owner is the effective user, the mode is 0700.
///
/// # Errors
/// [`PrivateDirRefusal`] names what is wrong.
pub fn check_private_dir(dir: &Path) -> Result<(), PrivateDirRefusal> {
    let flags = (rustix::fs::OFlags::DIRECTORY | rustix::fs::OFlags::NOFOLLOW).bits();
    let handle = OpenOptions::new()
        .read(true)
        .custom_flags(i32::try_from(flags).unwrap_or(i32::MAX))
        .open(dir)
        .map_err(|e| match e.raw_os_error() {
            // a link (O_NOFOLLOW) or a file (O_DIRECTORY) is not a folder
            Some(code)
                if code == rustix::io::Errno::LOOP.raw_os_error()
                    || code == rustix::io::Errno::NOTDIR.raw_os_error() =>
            {
                PrivateDirRefusal::NotAFolder
            }
            _ => PrivateDirRefusal::Unreadable(e.kind()),
        })?;
    let meta = handle
        .metadata()
        .map_err(|e| PrivateDirRefusal::Unreadable(e.kind()))?;
    if !meta.is_dir() {
        return Err(PrivateDirRefusal::NotAFolder);
    }
    if meta.uid() != rustix::process::geteuid().as_raw() {
        return Err(PrivateDirRefusal::OtherOwner);
    }
    let mode = meta.mode() & 0o7777;
    if mode != 0o700 {
        return Err(PrivateDirRefusal::NotPrivate(mode));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;

    fn folder(mode: u32) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("dir");
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(mode)).expect("chmod");
        dir
    }

    #[test]
    fn a_folder_of_mine_with_mode_0700_passes() {
        assert_eq!(check_private_dir(folder(0o700).path()), Ok(()));
    }

    #[test]
    fn a_folder_that_others_can_enter_or_read_is_refused_with_its_mode() {
        assert_eq!(
            check_private_dir(folder(0o750).path()),
            Err(PrivateDirRefusal::NotPrivate(0o750))
        );
        assert_eq!(
            check_private_dir(folder(0o755).path()),
            Err(PrivateDirRefusal::NotPrivate(0o755))
        );
        assert_eq!(
            check_private_dir(folder(0o500).path()),
            Err(PrivateDirRefusal::NotPrivate(0o500))
        );
        assert_eq!(
            check_private_dir(folder(0o2700).path()),
            Err(PrivateDirRefusal::NotPrivate(0o2700))
        );
    }

    #[test]
    fn a_link_a_file_and_a_missing_folder_are_refused() {
        let dir = folder(0o700);
        let real = dir.path().join("real");
        std::fs::create_dir(&real).expect("dir");
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o700)).expect("chmod");
        std::os::unix::fs::symlink(&real, dir.path().join("link")).expect("symlink");
        assert_eq!(
            check_private_dir(&dir.path().join("link")),
            Err(PrivateDirRefusal::NotAFolder)
        );
        std::fs::write(dir.path().join("file"), b"x").expect("file");
        assert_eq!(
            check_private_dir(&dir.path().join("file")),
            Err(PrivateDirRefusal::NotAFolder)
        );
        assert!(matches!(
            check_private_dir(&dir.path().join("none")),
            Err(PrivateDirRefusal::Unreadable(_))
        ));
    }
}
