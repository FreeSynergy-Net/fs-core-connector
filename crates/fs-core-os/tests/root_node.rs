//! The root node answers every part away, with a reason; an away answer is an error the caller must meet.
//!
//! Pattern: Table of rows - one row per part, the code of the reason it names.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use fs_core_os::PrivateFolder;
use fs_core_os::{ElevatedCommand, OsNode, PathFloor, PathTarget, RootNode, ToolIdentity};

fn code<T>(answer: Result<T, fs_core_os::Refusal>) -> &'static str {
    answer.err().map_or("answered", fs_core_os::Refusal::code)
}

#[test]
fn the_root_node_is_named_os() {
    assert_eq!(RootNode.name(), "os");
}

#[test]
fn every_part_of_the_root_is_away_and_says_not_answered() {
    let node = RootNode;
    assert_eq!(code(node.boot_clock().boot_ticks()), "not-answered");
    assert_eq!(
        code(node.private_folder().open_private(Path::new("/x"))),
        "not-answered"
    );
    assert_eq!(
        code(
            node.trusted_path()
                .judge(Path::new("/x"), PathFloor::Person, PathTarget::File)
        ),
        "not-answered"
    );
    assert_eq!(
        code(node.trusted_program().trust_tool("rpm")),
        "not-answered"
    );
    assert_eq!(code(node.link().kind()), "not-answered");
    assert_eq!(code(node.places().data_folder()), "not-answered");
    assert_eq!(code(node.processes().can_start()), "not-answered");
    assert_eq!(code(node.package_system().systems()), "not-answered");
}

#[test]
fn privilege_is_away_with_no_elevation_and_never_builds_a_command() {
    let command = ElevatedCommand {
        program: ToolIdentity {
            path: PathBuf::from("/usr/bin/rpm"),
            device: 1,
            inode: 2,
        },
        arguments: vec![OsString::from("-U")],
    };
    let answer = RootNode.privilege().argv_for(&command);
    assert_eq!(
        answer,
        Err(fs_core_os::Refusal::Away(
            fs_core_os::AwayReason::NoElevation
        ))
    );
}

#[test]
fn an_away_answer_is_an_error_not_a_value() {
    let refusal = RootNode.boot_clock().boot_ticks().unwrap_err();
    assert!(refusal.is_away());
    assert_eq!(refusal.to_string(), "away: not-answered");
}

#[cfg(unix)]
#[test]
fn the_key_file_of_the_root_is_away() {
    let folder = PrivateFolder {
        handle: std::fs::File::open("/").expect("open").into(),
    };
    assert_eq!(
        code(RootNode.key_file().read_key(&folder, "door.key")),
        "not-answered"
    );
}

#[cfg(unix)]
#[test]
fn the_peer_and_the_process_image_of_the_root_are_away() {
    use std::os::fd::AsFd as _;
    let (one, _two) = std::os::unix::net::UnixStream::pair().expect("pair");
    assert_eq!(code(RootNode.peer().peer_of(one.as_fd())), "not-answered");
    assert_eq!(
        code(RootNode.process_image().image_of(one.as_fd())),
        "not-answered"
    );
}

#[test]
fn the_reason_codes_are_stable() {
    use fs_core_os::{AwayReason, RefusedReason};
    let away = [
        (AwayReason::NotAnswered, "not-answered"),
        (AwayReason::NoLocalPeer, "no-local-peer"),
        (AwayReason::NoPeerPid, "no-peer-pid"),
        (AwayReason::NoElevation, "no-elevation"),
        (AwayReason::NoSuspendCount, "no-suspend-count"),
        (AwayReason::UnknownDistro, "unknown-distro"),
        (AwayReason::NotInThisFamily, "not-in-this-family"),
        (AwayReason::NoRandomSource, "no-random-source"),
    ];
    for (reason, text) in away {
        assert_eq!(reason.code(), text);
    }
    assert_eq!(RefusedReason::WritableByOthers.code(), "writable-by-others");
}
