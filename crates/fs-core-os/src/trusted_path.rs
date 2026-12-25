//! The trusted path: nobody else can swap a folder on the way to a private folder (the folder of a key or of a socket).
//!
//! Pattern: Specification over an open walk - from the root, each part is opened relative to the handle of the one above it,
//! without following a link, and judged by `fstat` of THAT handle: owned by this user or by root, and not writable by group or
//! others. A world-writable folder is accepted ONLY as an ancestor, ONLY with the sticky bit (like `/tmp`): there nobody can
//! replace an entry of another owner, and the next part is judged by its own owner anyway. The target folder itself is never
//! writable by others. A link anywhere on the way is refused. Nothing is looked up twice by name.

use std::os::fd::OwnedFd;
use std::path::{Component, Path};

use rustix::fs::{Mode, OFlags};

/// Why a path is not trusted.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub enum TrustedPathRefusal {
    /// Not an absolute path in its plain form (no `.`, no `..`).
    NotAbsolute,
    /// A part of the way is a link (a link is never followed).
    Symlink,
    /// A part of the way is owned by neither this user nor root.
    WrongOwner,
    /// Somebody else can write a part of the way, or swap what is in it.
    Writable,
    /// A part cannot be opened or looked at, or is no folder.
    Unreadable,
}

impl std::fmt::Display for TrustedPathRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotAbsolute => "not-absolute",
            Self::Symlink => "symlink",
            Self::WrongOwner => "wrong-owner",
            Self::Writable => "writable",
            Self::Unreadable => "unreadable",
        })
    }
}

impl std::error::Error for TrustedPathRefusal {}

/// The path `dir` must be trusted: every folder from the root to `dir` is a folder (no link), owned by this user or root, and not
/// writable by group or others (the sticky exception for an ancestor: see the module doc).
///
/// # Errors
/// [`TrustedPathRefusal`] names the first part that is not trusted.
pub fn check_trusted_path(dir: &Path) -> Result<(), TrustedPathRefusal> {
    check_with(dir, rustix::process::geteuid().as_raw())
}

fn check_with(dir: &Path, me: u32) -> Result<(), TrustedPathRefusal> {
    let mut names = Vec::new();
    for part in dir.components() {
        match part {
            Component::RootDir => {}
            Component::Normal(name) => names.push(name),
            _ => return Err(TrustedPathRefusal::NotAbsolute),
        }
    }
    if !dir.is_absolute() {
        return Err(TrustedPathRefusal::NotAbsolute);
    }
    let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut current: OwnedFd =
        rustix::fs::open("/", flags, Mode::empty()).map_err(|_| TrustedPathRefusal::Unreadable)?;
    judge_handle(&current, me, names.is_empty())?;
    for (index, name) in names.iter().enumerate() {
        current = match rustix::fs::openat(&current, *name, flags, Mode::empty()) {
            Ok(next) => next,
            Err(e) => return Err(refusal_of_open(&current, name, e)),
        };
        judge_handle(&current, me, index + 1 == names.len())?;
    }
    Ok(())
}

/// What a failed open of one part is: a link (the system says `ELOOP`, or `ENOTDIR` for a link opened with `O_PATH`, so the part is
/// asked once more WITHOUT following it) or anything else unreadable.
fn refusal_of_open(
    above: &OwnedFd,
    name: &std::ffi::OsStr,
    e: rustix::io::Errno,
) -> TrustedPathRefusal {
    if e == rustix::io::Errno::LOOP {
        return TrustedPathRefusal::Symlink;
    }
    if e == rustix::io::Errno::NOTDIR {
        let kind = rustix::fs::statat(above, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW)
            .map(|stat| rustix::fs::FileType::from_raw_mode(stat.st_mode));
        if kind == Ok(rustix::fs::FileType::Symlink) {
            return TrustedPathRefusal::Symlink;
        }
    }
    TrustedPathRefusal::Unreadable
}

fn judge_handle(handle: &OwnedFd, me: u32, is_target: bool) -> Result<(), TrustedPathRefusal> {
    let stat = rustix::fs::fstat(handle).map_err(|_| TrustedPathRefusal::Unreadable)?;
    #[allow(clippy::unnecessary_cast)] // the width of the mode differs by system
    let mode = stat.st_mode as u32;
    judge(stat.st_uid, mode, me, is_target)
}

/// The rule for one part: its owner and its mode.
fn judge(uid: u32, mode: u32, me: u32, is_target: bool) -> Result<(), TrustedPathRefusal> {
    if uid != 0 && uid != me {
        return Err(TrustedPathRefusal::WrongOwner);
    }
    if mode & 0o022 != 0 {
        let sticky = mode & 0o1000 != 0;
        if is_target || !sticky {
            return Err(TrustedPathRefusal::Writable);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;

    fn me() -> u32 {
        rustix::process::geteuid().as_raw()
    }

    #[test]
    fn the_rule_for_one_part_owner_and_mode() {
        assert_eq!(judge(1000, 0o700, 1000, true), Ok(()));
        assert_eq!(judge(0, 0o755, 1000, false), Ok(()));
        assert_eq!(
            judge(1001, 0o700, 1000, false),
            Err(TrustedPathRefusal::WrongOwner)
        );
        assert_eq!(
            judge(1000, 0o775, 1000, false),
            Err(TrustedPathRefusal::Writable)
        );
        assert_eq!(
            judge(1000, 0o757, 1000, false),
            Err(TrustedPathRefusal::Writable)
        );
        // the sticky bit: an ancestor like /tmp passes, the target never
        assert_eq!(judge(0, 0o1777, 1000, false), Ok(()));
        assert_eq!(
            judge(0, 0o1777, 1000, true),
            Err(TrustedPathRefusal::Writable)
        );
    }

    #[test]
    fn a_folder_of_mine_below_folders_of_mine_is_trusted() {
        let dir = tempfile::tempdir().expect("dir");
        let deep = dir.path().join("a").join("b");
        std::fs::create_dir_all(&deep).expect("dirs");
        for d in [dir.path().to_path_buf(), dir.path().join("a"), deep.clone()] {
            std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700)).expect("chmod");
        }
        assert_eq!(check_with(&deep, me()), Ok(()));
    }

    #[test]
    fn an_ancestor_that_others_can_write_is_refused() {
        let dir = tempfile::tempdir().expect("dir");
        let deep = dir.path().join("a").join("b");
        std::fs::create_dir_all(&deep).expect("dirs");
        std::fs::set_permissions(dir.path().join("a"), std::fs::Permissions::from_mode(0o777))
            .expect("chmod");
        assert_eq!(check_with(&deep, me()), Err(TrustedPathRefusal::Writable));
    }

    #[test]
    fn a_link_on_the_way_is_refused_and_never_followed() {
        let dir = tempfile::tempdir().expect("dir");
        let real = dir.path().join("real");
        std::fs::create_dir_all(real.join("key")).expect("dirs");
        std::os::unix::fs::symlink(&real, dir.path().join("link")).expect("symlink");
        assert_eq!(
            check_with(&dir.path().join("link").join("key"), me()),
            Err(TrustedPathRefusal::Symlink)
        );
    }

    #[test]
    fn a_path_that_is_not_plain_absolute_or_not_there_is_refused() {
        assert_eq!(
            check_with(Path::new("relative/dir"), me()),
            Err(TrustedPathRefusal::NotAbsolute)
        );
        assert_eq!(
            check_with(Path::new("/tmp/../etc"), me()),
            Err(TrustedPathRefusal::NotAbsolute)
        );
        assert_eq!(
            check_with(Path::new("/nonexistent-fs-core-os/x"), me()),
            Err(TrustedPathRefusal::Unreadable)
        );
    }

    #[test]
    fn a_file_is_no_folder_on_the_way() {
        let dir = tempfile::tempdir().expect("dir");
        std::fs::write(dir.path().join("file"), b"x").expect("file");
        assert_eq!(
            check_with(&dir.path().join("file"), me()),
            Err(TrustedPathRefusal::Unreadable)
        );
    }
}
