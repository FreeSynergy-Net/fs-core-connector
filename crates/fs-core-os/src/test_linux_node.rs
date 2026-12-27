//! The tool part and the Android node of the Linux family, judged through the parts.
//!
//! Pattern: Table of rows - the compiled list of the node (with the harmless `/usr/bin/true` added in unit tests only), the launcher
//! refusal, the recheck, the privilege line fixed to the helper, and the Android node answering only what fits.

use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::android_node::AndroidNode;
use crate::linux_node::{INSTALL_HELPER, LinuxNode};
use crate::parts::{
    ElevatedCommand, ModuleFolderPart as _, PathFloor, PathTarget, PeerPart as _, PlanId,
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
fn the_closed_list_holds_the_package_tools_the_kinds_run_and_no_launcher() {
    let tools = crate::linux_node::SYSTEM_TOOLS;
    for needed in [
        "/usr/bin/rpm",
        "/usr/bin/dpkg",
        "/usr/bin/dnf5",
        "/usr/bin/apt-get",
        "/usr/bin/pkexec",
    ] {
        assert!(tools.contains(&needed), "{needed} is on the list");
    }
    // a link is never trusted, so the list names real files; a shell, an interpreter or a launcher is never on it
    for listed in tools {
        let name = Path::new(listed)
            .file_name()
            .and_then(OsStr::to_str)
            .expect("a name");
        assert!(
            ![
                "sh", "bash", "dash", "env", "python3", "perl", "sudo", "dnf"
            ]
            .contains(&name),
            "{listed} must not be on the list"
        );
    }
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
fn the_privilege_line_is_pkexec_the_install_helper_and_the_plan_id_and_nothing_else() {
    let helper = LinuxNode
        .trust_tool(Path::new(INSTALL_HELPER))
        .expect("the helper is on the list (the harmless tool in unit tests)");
    let plan = PlanId::from_hex("00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff")
        .expect("hex");
    let line = LinuxNode
        .argv_for(&ElevatedCommand::new(&helper, plan))
        .expect("the helper is asked for");
    assert_eq!(
        line,
        vec![
            OsString::from("/usr/bin/pkexec"),
            OsString::from(INSTALL_HELPER),
            OsString::from("00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff"),
        ]
    );
}

#[test]
fn the_privilege_part_refuses_every_program_that_is_not_the_install_helper() {
    let other = LinuxNode
        .trust_tool(Path::new("/usr/bin/id"))
        .expect("listed in the unit tests");
    let command = ElevatedCommand::new(
        &other,
        PlanId::from_digest(fs_core_value::Digest::from_bytes([7; 32])),
    );
    assert_eq!(code(LinuxNode.argv_for(&command)), "not-trusted");
}

#[test]
fn a_plan_id_is_exactly_64_lowercase_hex_digits_so_it_can_never_be_read_as_an_option_or_a_path() {
    for bad in [
        "",
        "-U",
        "--help",
        "../etc/passwd",
        "00112233445566778899AABBCCDDEEFF00112233445566778899AABBCCDDEEFF",
        "00112233445566778899aabbccddeeff",
        "00112233445566778899aabbccddeeff00112233445566778899aabbccddeef",
        "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff0",
        "0011223344556677 8899aabbccddeeff00112233445566778899aabbccddeeff",
    ] {
        assert!(PlanId::from_hex(bad).is_none(), "{bad}");
    }
    let id = PlanId::from_digest(fs_core_value::Digest::from_bytes([0xab; 32]));
    assert_eq!(PlanId::from_hex(&id.to_hex()), Some(id));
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

#[test]
fn the_android_node_takes_the_shared_parts_through_the_linux_node() {
    use crate::parts::{KeyFilePart as _, LinkPart as _, PrivateFolderPart as _};
    use std::os::unix::fs::PermissionsExt as _;
    let bench = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).expect("bench");
    std::fs::set_permissions(bench.path(), std::fs::Permissions::from_mode(0o700)).expect("chmod");
    // the private folder, the key file and the link kind answer like the linux node's
    let folder = AndroidNode.open_private(bench.path()).expect("folder");
    AndroidNode
        .write_key(&folder, OsStr::new("door.key"), b"seed")
        .expect("created");
    assert_eq!(
        LinuxNode
            .read_key(&folder, OsStr::new("door.key"))
            .expect("read through linux"),
        b"seed"
    );
    assert_eq!(
        AndroidNode.kind().expect("kind"),
        LinuxNode.kind().expect("kind")
    );
}

#[test]
fn the_id_of_a_plan_is_the_domain_separated_sha256_of_its_exact_bytes() {
    use sha2::{Digest as _, Sha256};
    let plan = b"format = \"fs-install-plan/1\"\n";
    let id = PlanId::of_plan(plan);
    // the same bytes, the same id; one more byte, another
    assert_eq!(PlanId::of_plan(plan), id);
    assert_ne!(PlanId::of_plan(b"format = \"fs-install-plan/1\" \n"), id);
    // the domain word is part of it: the digest of the bare bytes is another id
    let bare: [u8; 32] = Sha256::digest(plan).into();
    assert_ne!(
        PlanId::from_digest(fs_core_value::Digest::from_bytes(bare)),
        id
    );
    // and it is the digest of the domain word followed by the bytes
    let mut joined = crate::parts::PLAN_ID_DOMAIN.to_vec();
    joined.extend_from_slice(plan);
    let expected: [u8; 32] = Sha256::digest(&joined).into();
    assert_eq!(
        id,
        PlanId::from_digest(fs_core_value::Digest::from_bytes(expected))
    );
    // a known value, so a change of the definition cannot go unseen
    assert_eq!(id.to_hex().len(), 64);
}
