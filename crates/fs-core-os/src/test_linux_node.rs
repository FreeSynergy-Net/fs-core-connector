//! The tool part and the Android node of the Linux family, judged through the parts.
//!
//! Pattern: Table of rows - the compiled list of the node (with the harmless `/usr/bin/true` added in unit tests only), the launcher
//! refusal, the recheck, the privilege part away, and the Android node answering only what fits.

use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::linux_node::{AndroidNode, LinuxNode};
use crate::parts::{
    ElevatedCommand, ModuleFolderPart as _, PathFloor, PathTarget, PeerPart as _,
    PrivilegePart as _, ProcessImagePart as _, TrustedPathPart as _, TrustedProgramPart as _,
};
use crate::{BootClockPart as _, Install};

fn code<T>(answer: Result<T, crate::Refusal>) -> &'static str {
    answer.err().map_or("answered", crate::Refusal::code)
}

#[test]
fn a_tool_on_the_compiled_list_is_trusted_and_a_tool_off_it_is_refused_whatever_its_name() {
    let tool = LinuxNode
        .trust_tool(Path::new("/usr/bin/true"))
        .expect("listed in the unit tests");
    assert_eq!(tool.identity().path(), Path::new("/usr/bin/true"));
    assert!(LinuxNode.recheck_tool(&tool).is_ok());
    assert_eq!(
        code(LinuxNode.trust_tool(Path::new("/usr/bin/ls"))),
        "not-trusted"
    );
    assert_eq!(
        code(LinuxNode.trust_tool(Path::new("/usr/bin/env"))),
        "not-trusted"
    );
    assert_eq!(
        code(LinuxNode.trust_tool(Path::new("relative/rpm"))),
        "not-trusted"
    );
}

#[test]
fn a_launcher_is_refused_even_by_name_alone_and_the_caller_cannot_widen_the_list() {
    // the trait has no list or anchor argument: there is nothing to widen
    assert_eq!(
        code(LinuxNode.trust_tool(Path::new("/usr/bin/sh"))),
        "not-trusted"
    );
    assert_eq!(
        code(LinuxNode.trust_tool(Path::new("/bin/bash"))),
        "not-trusted"
    );
}

#[test]
fn the_privilege_part_of_the_linux_node_is_away_until_its_prompt_part_exists() {
    let tool = LinuxNode
        .trust_tool(Path::new("/usr/bin/true"))
        .expect("listed in the unit tests");
    let command = ElevatedCommand::new(&tool, vec![OsString::from("-U")]);
    assert_eq!(command.arguments(), &[OsString::from("-U")]);
    assert_eq!(code(LinuxNode.argv_for(&command)), "no-elevation");
}

#[test]
fn the_android_node_has_the_peer_and_the_clock_and_everything_else_of_a_desktop_is_away() {
    use std::os::fd::AsFd as _;
    let (one, _two) = std::os::unix::net::UnixStream::pair().expect("pair");
    let facts = AndroidNode.peer_of(one.as_fd()).expect("peer");
    assert_eq!(facts.pid, std::process::id());
    assert!(AndroidNode.boot_ticks().is_ok());
    assert_eq!(
        code(AndroidNode.trust_tool(Path::new("/usr/bin/true"))),
        "not-answered"
    );
    assert_eq!(code(AndroidNode.image_of(one.as_fd())), "not-answered");
    assert_eq!(
        code(AndroidNode.judge(Path::new("/"), &PathFloor::Person, PathTarget::Folder)),
        "not-answered"
    );
    assert_eq!(
        code(AndroidNode.check_module_folder(Path::new("/"), OsStr::new("x"), Install::Unpackaged)),
        "not-answered"
    );
}
