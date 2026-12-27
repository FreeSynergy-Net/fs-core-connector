//! The web node and the windows node answer with their OWN reasons, never another family's answer. Each row names the code of the reason; the
//! node names are the data tree's (beside `unix`, below `os`).
//!
//! Pattern: Table of rows - one row per part and node.

use std::os::fd::AsFd as _;
use std::path::Path;

use crate::linux_node::{INSTALL_HELPER, LinuxNode};
use crate::parts::{ElevatedCommand, PlanId, TrustedProgramPart as _};
use crate::{HarmonyNode, OsNode, WebNode, WindowsNode};

fn code<T>(answer: Result<T, crate::Refusal>) -> &'static str {
    answer.err().map_or("answered", crate::Refusal::code)
}

fn facts() -> fs_core_contract::PeerFacts {
    fs_core_contract::PeerFacts {
        uid: 0,
        pid: 1,
        started: fs_core_time::Ticks::since_boot(std::time::Duration::from_secs(1)),
    }
}

fn command() -> ElevatedCommand {
    let helper = LinuxNode
        .trust_tool(Path::new(INSTALL_HELPER))
        .expect("the helper is on the list (the harmless tool in unit tests)");
    ElevatedCommand::new(
        &helper,
        PlanId::from_digest(fs_core_value::Digest::from_bytes([7; 32])),
    )
}

#[test]
fn the_nodes_are_named_like_the_data_tree() {
    assert_eq!(WebNode.name(), "web");
    assert_eq!(WindowsNode.name(), "windows");
    assert_eq!(HarmonyNode.name(), "harmony");
}

#[test]
fn harmony_is_away_in_every_part_and_never_the_linux_answer() {
    let one = std::fs::File::open("/dev/null").expect("a file");
    assert_eq!(
        code(HarmonyNode.peer().peer_of(one.as_fd())),
        "not-answered"
    );
    assert_eq!(
        code(HarmonyNode.peer().is_same_user(&facts())),
        "not-answered"
    );
    assert_eq!(code(HarmonyNode.privilege().can_ask()), "no-elevation");
    assert_eq!(code(HarmonyNode.boot_clock().boot_ticks()), "not-answered");
    assert_eq!(
        code(
            HarmonyNode
                .trusted_program()
                .trust_tool(Path::new("/usr/bin/pkexec"))
        ),
        "not-answered"
    );
    assert_eq!(code(HarmonyNode.package_system().systems()), "not-answered");
}

#[test]
fn web_has_no_local_peer() {
    let (one, _two) = std::os::unix::net::UnixStream::pair().expect("pair");
    assert_eq!(code(WebNode.peer().peer_of(one.as_fd())), "no-local-peer");
    assert_eq!(code(WebNode.peer().is_same_user(&facts())), "no-local-peer");
    assert_eq!(code(WebNode.peer().peer_process(&facts())), "no-local-peer");
}

#[test]
fn can_ask_says_whether_the_family_has_a_prompt_without_any_command() {
    assert_eq!(code(WebNode.privilege().can_ask()), "no-elevation");
    assert_eq!(code(WindowsNode.privilege().can_ask()), "not-answered");
    // the control twin: the linux node has a prompt (it does not say the install helper is installed)
    assert_eq!(code(OsNode::privilege(&LinuxNode).can_ask()), "answered");
}

#[test]
fn web_has_no_elevation_and_no_suspend_count() {
    assert_eq!(
        code(WebNode.privilege().argv_for(&command())),
        "no-elevation"
    );
    assert_eq!(code(WebNode.boot_clock().boot_ticks()), "no-suspend-count");
}

#[test]
fn windows_is_away_not_built_and_never_the_linux_answer() {
    let (one, _two) = std::os::unix::net::UnixStream::pair().expect("pair");
    assert_eq!(
        code(WindowsNode.peer().peer_of(one.as_fd())),
        "not-answered"
    );
    assert_eq!(
        code(WindowsNode.privilege().argv_for(&command())),
        "not-answered"
    );
    assert_eq!(code(WindowsNode.boot_clock().boot_ticks()), "not-answered");
    // the control twin: the linux node answers the same parts (so the rows above can fail)
    assert_eq!(code(LinuxNode.privilege().argv_for(&command())), "answered");
}

#[test]
fn a_family_that_names_no_pid_is_away_so_a_door_seat_is_refused() {
    let one = std::fs::File::open("/dev/null").expect("a file");
    for node in [&WebNode as &dyn OsNode, &WindowsNode, &HarmonyNode] {
        let answer = node.peer().peer_of(one.as_fd());
        assert!(
            matches!(answer, Err(crate::Refusal::Away(_))),
            "{} gives no peer facts, so no pid",
            node.name()
        );
    }
    // the linux node reads the pid of a connected stream from the kernel
    let (left, _right) = std::os::unix::net::UnixStream::pair().expect("a pair");
    let facts = LinuxNode.peer().peer_of(left.as_fd()).expect("peer facts");
    assert_eq!(facts.pid, std::process::id());
}
