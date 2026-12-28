//! A file of the person passed into an output: regular, one name, within the limit, byte for byte.
//!
//! Pattern: Contract test - `OutputFolder::pass_file` and `PassedFile::read` on real files of a temporary place.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use fs_core_os::{OutputFolder, OutputRefusal, PassedFile};

#[test]
fn a_regular_file_is_passed_byte_for_byte() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let source = tmp.path().join("pic.bin");
    let bytes: Vec<u8> = (0..=255).collect();
    fs::write(&source, &bytes).expect("a file");
    let mut folder = OutputFolder::open(&tmp.path().join("o")).expect("opens");
    folder
        .pass_file(Path::new("media/pic.bin"), &source, 1024)
        .expect("passed");
    folder.finish();
    assert_eq!(
        fs::read(tmp.path().join("o/media/pic.bin")).expect("read"),
        bytes
    );
}

#[test]
fn a_file_over_the_limit_is_refused_at_the_limit_and_one_over() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let source = tmp.path().join("f");
    fs::write(&source, [0_u8; 10]).expect("a file");
    assert!(PassedFile::read(&source, 10).is_ok());
    assert_eq!(
        PassedFile::read(&source, 9).err(),
        Some(OutputRefusal::TooBig)
    );
}

#[test]
fn a_link_is_not_followed() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let real = tmp.path().join("real");
    fs::write(&real, b"x").expect("a file");
    let link = tmp.path().join("link");
    symlink(&real, &link).expect("a link");
    assert_eq!(
        PassedFile::read(&link, 10).err(),
        Some(OutputRefusal::Symlink)
    );
}

#[test]
fn a_hard_link_is_refused() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let real = tmp.path().join("real");
    fs::write(&real, b"x").expect("a file");
    let second = tmp.path().join("second");
    fs::hard_link(&real, &second).expect("a hard link");
    assert_eq!(
        PassedFile::read(&second, 10).err(),
        Some(OutputRefusal::HardLink)
    );
    assert_eq!(
        PassedFile::read(&real, 10).err(),
        Some(OutputRefusal::HardLink)
    );
}

#[test]
fn a_folder_is_refused_and_a_missing_file_is_unreadable() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    assert_eq!(
        PassedFile::read(tmp.path(), 10).err(),
        Some(OutputRefusal::NotRegular)
    );
    assert_eq!(
        PassedFile::read(&tmp.path().join("none"), 10).err(),
        Some(OutputRefusal::Unreadable)
    );
}

#[test]
fn a_refused_pass_writes_nothing() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let out = tmp.path().join("o");
    let mut folder = OutputFolder::open(&out).expect("opens");
    let missing = tmp.path().join("missing");
    assert_eq!(
        folder.pass_file(Path::new("a.bin"), &missing, 10),
        Err(OutputRefusal::Unreadable)
    );
    folder.finish();
    assert!(!out.join("a.bin").exists());
}
