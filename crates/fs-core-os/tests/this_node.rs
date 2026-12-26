//! The node of this build answers its parts for real (Linux and Android): the parts, not the rich checks behind them, are what a
//! caller meets. Folders are made below the crate folder (never `/tmp`: the rules refuse it).
//!
//! Pattern: Table of rows - one row per part of the linux node, the code of the refusal where it refuses.

#![cfg(any(target_os = "linux", target_os = "android"))]

use std::ffi::OsStr;
use std::os::fd::AsFd as _;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;

use fs_core_os::{Install, PathFloor, PathTarget, this_node};

fn bench() -> tempfile::TempDir {
    tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).expect("bench folder")
}

fn chmod(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
}

fn code<T>(answer: Result<T, fs_core_os::Refusal>) -> &'static str {
    answer.err().map_or("answered", fs_core_os::Refusal::code)
}

#[test]
fn this_build_picks_the_linux_node() {
    assert_eq!(this_node().name(), "linux");
}

#[test]
fn a_private_folder_opens_and_a_loose_one_is_refused() {
    let bench = bench();
    chmod(bench.path(), 0o700);
    assert!(
        this_node()
            .private_folder()
            .open_private(bench.path())
            .is_ok()
    );
    chmod(bench.path(), 0o755);
    assert_eq!(
        code(this_node().private_folder().open_private(bench.path())),
        "not-private"
    );
}

#[test]
fn a_key_file_is_read_through_a_private_folder_and_a_loose_or_linked_one_is_refused() {
    let bench = bench();
    chmod(bench.path(), 0o700);
    let key = bench.path().join("door.key");
    std::fs::write(&key, b"secret").expect("write");
    chmod(&key, 0o600);
    let folder = this_node()
        .private_folder()
        .open_private(bench.path())
        .expect("folder");
    assert_eq!(
        this_node()
            .key_file()
            .read_key(&folder, OsStr::new("door.key"))
            .expect("key"),
        b"secret"
    );
    chmod(&key, 0o640);
    assert_eq!(
        code(
            this_node()
                .key_file()
                .read_key(&folder, OsStr::new("door.key"))
        ),
        "not-private"
    );
    chmod(&key, 0o600);
    std::fs::hard_link(&key, bench.path().join("second")).expect("link");
    assert_eq!(
        code(
            this_node()
                .key_file()
                .read_key(&folder, OsStr::new("door.key"))
        ),
        "too-many-links"
    );
    std::os::unix::fs::symlink(&key, bench.path().join("via")).expect("symlink");
    assert_eq!(
        code(this_node().key_file().read_key(&folder, OsStr::new("via"))),
        "unlookable"
    );
}

#[test]
fn a_name_that_is_not_one_plain_name_is_refused_by_the_key_file_part() {
    let bench = bench();
    chmod(bench.path(), 0o700);
    let folder = this_node()
        .private_folder()
        .open_private(bench.path())
        .expect("folder");
    for bad in ["a/b", "..", ".", "", "a\0b"] {
        assert_eq!(
            code(this_node().key_file().read_key(&folder, OsStr::new(bad))),
            "not-trusted",
            "{bad:?}"
        );
    }
}

#[test]
fn the_peer_of_a_local_stream_is_this_user_and_the_part_says_so() {
    let (one, two) = std::os::unix::net::UnixStream::pair().expect("pair");
    let facts = this_node().peer().peer_of(one.as_fd()).expect("peer facts");
    assert_eq!(facts.pid, std::process::id());
    assert_eq!(this_node().peer().is_same_user(&facts), Ok(true));
    let other = fs_core_contract::PeerFacts {
        uid: facts.uid.wrapping_add(1),
        ..facts
    };
    assert_eq!(this_node().peer().is_same_user(&other), Ok(false));
    drop(two);
}

#[test]
fn the_process_handle_of_the_peer_is_proved_and_names_the_program_it_runs() {
    let (one, _two) = std::os::unix::net::UnixStream::pair().expect("pair");
    let facts = this_node().peer().peer_of(one.as_fd()).expect("peer facts");
    let handle = this_node().peer().peer_process(&facts).expect("handle");
    let image = this_node()
        .process_image()
        .image_of(handle.as_fd())
        .expect("image");
    assert_eq!(
        image.path,
        std::env::current_exe()
            .expect("exe")
            .canonicalize()
            .expect("canonical")
    );
    // a reused process id (facts of another start) gets no handle
    let reused = fs_core_contract::PeerFacts {
        started: fs_core_time::Ticks::since_boot(std::time::Duration::from_secs(1)),
        ..facts
    };
    assert_eq!(code(this_node().peer().peer_process(&reused)), "gone");
}

#[test]
fn the_boot_clock_counts() {
    let (id, ticks) = this_node().boot_clock().boot_ticks().expect("boot ticks");
    let (again, later) = this_node().boot_clock().boot_ticks().expect("boot ticks");
    assert_eq!(id, again);
    assert!(later >= ticks);
}

#[test]
fn a_trusted_path_is_judged_by_handle_and_a_file_below_it_by_the_kind_of_install() {
    let bench = bench();
    chmod(bench.path(), 0o700);
    std::fs::write(bench.path().join("module.toml"), b"x").expect("write");
    chmod(&bench.path().join("module.toml"), 0o600);
    let node = this_node();
    let folder = node
        .trusted_path()
        .judge(bench.path(), &PathFloor::Person, PathTarget::Folder)
        .expect("folder");
    let file = node
        .file_handle()
        .open_in(
            &folder,
            OsStr::new("module.toml"),
            Install::Unpackaged,
            PathTarget::File,
        )
        .expect("file");
    assert!(node.file_handle().reopen_for_read(&file).is_ok());
    assert_eq!(
        code(node.file_handle().open_in(
            &folder,
            OsStr::new("../x"),
            Install::Unpackaged,
            PathTarget::File
        )),
        "not-trusted"
    );
    assert_eq!(
        code(node.file_handle().open_in(
            &folder,
            OsStr::new("module.toml"),
            Install::Packaged,
            PathTarget::File
        )),
        "not-owner"
    );
}

#[test]
fn a_key_is_created_with_mode_0600_never_overwritten_and_read_back() {
    let bench = bench();
    chmod(bench.path(), 0o700);
    let folder = this_node()
        .private_folder()
        .open_private(bench.path())
        .expect("folder");
    let keys = this_node().key_file();
    keys.write_key(&folder, OsStr::new("door.key"), b"seed-bytes")
        .expect("created");
    let made = std::fs::metadata(bench.path().join("door.key")).expect("meta");
    assert_eq!(made.permissions().mode() & 0o777, 0o600);
    assert_eq!(
        keys.read_key(&folder, OsStr::new("door.key")).expect("key"),
        b"seed-bytes"
    );
    // taken names are refused whatever they are: the same file, and a link to another file (the link is not followed)
    assert_eq!(
        code(keys.write_key(&folder, OsStr::new("door.key"), b"other")),
        "already-there"
    );
    std::os::unix::fs::symlink(bench.path().join("elsewhere"), bench.path().join("via"))
        .expect("symlink");
    assert_eq!(
        code(keys.write_key(&folder, OsStr::new("via"), b"other")),
        "already-there"
    );
    assert!(!bench.path().join("elsewhere").exists());
    // no temporary name is left behind on the good path or on the refused ones: only the key and the link of this row
    let mut names: Vec<String> = std::fs::read_dir(bench.path())
        .expect("dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    assert_eq!(names, ["door.key", "via"]);
    assert_eq!(
        std::fs::metadata(bench.path().join("door.key"))
            .expect("meta")
            .nlink(),
        1
    );
    assert_eq!(
        keys.read_key(&folder, OsStr::new("door.key")).expect("key"),
        b"seed-bytes"
    );
}

#[test]
fn a_key_of_no_bytes_or_too_many_or_with_a_path_for_a_name_is_refused_and_leaves_no_file() {
    let bench = bench();
    chmod(bench.path(), 0o700);
    let folder = this_node()
        .private_folder()
        .open_private(bench.path())
        .expect("folder");
    let keys = this_node().key_file();
    assert_eq!(
        code(keys.write_key(&folder, OsStr::new("a"), b"")),
        "too-large"
    );
    assert_eq!(
        code(keys.write_key(&folder, OsStr::new("a"), &vec![1_u8; 64 * 1024 + 1])),
        "too-large"
    );
    for name in ["", ".", "..", "x/y", "../x", "a\0b"] {
        assert_eq!(
            code(keys.write_key(&folder, OsStr::new(name), b"k")),
            "not-trusted",
            "{name:?}"
        );
    }
    assert_eq!(std::fs::read_dir(bench.path()).expect("dir").count(), 0);
}
