//! The output folder door: new or empty, no link followed, nothing overwritten, nothing left behind after a refusal.
//!
//! Pattern: Contract test - the part `OutputFolder` as a build uses it, on real folders of a temporary place.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use fs_core_os::{OutputFolder, OutputRefusal};

fn text(path: &Path) -> String {
    fs::read_to_string(path).expect("a readable file")
}

#[test]
fn a_new_folder_is_made_and_a_file_in_a_subfolder_is_written() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let out = tmp.path().join("site");
    let mut folder = OutputFolder::open(&out).expect("a new folder opens");
    folder
        .write_file(Path::new("a/b/index.html"), b"<p>hi</p>")
        .expect("written");
    folder.finish();
    assert_eq!(text(&out.join("a/b/index.html")), "<p>hi</p>");
}

#[test]
fn an_empty_existing_folder_is_used() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let mut folder = OutputFolder::open(tmp.path()).expect("an empty folder opens");
    folder
        .write_file(Path::new("x.txt"), b"x")
        .expect("written");
    folder.finish();
    assert!(tmp.path().join("x.txt").is_file());
}

#[test]
fn a_folder_with_anything_in_it_is_refused_and_left_alone() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    fs::write(tmp.path().join("keep.txt"), b"mine").expect("a file");
    assert_eq!(
        OutputFolder::open(tmp.path()).err(),
        Some(OutputRefusal::NotEmpty)
    );
    assert_eq!(text(&tmp.path().join("keep.txt")), "mine");
}

#[test]
fn a_link_as_the_folder_is_refused() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let real = tmp.path().join("real");
    fs::create_dir(&real).expect("a folder");
    let link = tmp.path().join("link");
    symlink(&real, &link).expect("a link");
    assert_eq!(
        OutputFolder::open(&link).err(),
        Some(OutputRefusal::Symlink)
    );
}

#[test]
fn a_file_as_the_folder_is_refused() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let file = tmp.path().join("file");
    fs::write(&file, b"x").expect("a file");
    assert_eq!(
        OutputFolder::open(&file).err(),
        Some(OutputRefusal::NotAFolder)
    );
}

#[test]
fn a_file_is_never_overwritten() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let mut folder = OutputFolder::open(&tmp.path().join("o")).expect("opens");
    folder
        .write_file(Path::new("a.txt"), b"first")
        .expect("written");
    assert_eq!(
        folder.write_file(Path::new("a.txt"), b"second"),
        Err(OutputRefusal::AlreadyThere)
    );
    folder.finish();
    assert_eq!(text(&tmp.path().join("o/a.txt")), "first");
}

#[test]
fn a_name_that_is_not_plain_is_refused() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let mut folder = OutputFolder::open(&tmp.path().join("o")).expect("opens");
    for bad in ["../escape", "/abs/path", "a/../b", "./x", ""] {
        assert_eq!(
            folder.write_file(Path::new(bad), b"x"),
            Err(OutputRefusal::NotAName),
            "{bad:?}"
        );
    }
    let long = "n".repeat(256);
    assert_eq!(
        folder.write_file(Path::new(&long), b"x"),
        Err(OutputRefusal::NotAName)
    );
    let deep = vec!["d"; 33].join("/");
    assert_eq!(
        folder.write_file(Path::new(&deep), b"x"),
        Err(OutputRefusal::TooDeep)
    );
}

#[test]
fn a_link_swapped_in_below_the_folder_is_not_followed() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let outside = tmp.path().join("outside");
    fs::create_dir(&outside).expect("a folder");
    let out = tmp.path().join("o");
    let mut folder = OutputFolder::open(&out).expect("opens");
    symlink(&outside, out.join("sub")).expect("a link swapped in");
    assert_eq!(
        folder.write_file(Path::new("sub/x.txt"), b"x"),
        Err(OutputRefusal::Symlink)
    );
    assert!(!outside.join("x.txt").exists());
}

#[test]
fn a_link_in_place_of_a_file_is_not_followed() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let target = tmp.path().join("target.txt");
    fs::write(&target, b"original").expect("a file");
    let out = tmp.path().join("o");
    let mut folder = OutputFolder::open(&out).expect("opens");
    symlink(&target, out.join("f.txt")).expect("a link swapped in");
    assert_eq!(
        folder.write_file(Path::new("f.txt"), b"x"),
        Err(OutputRefusal::AlreadyThere)
    );
    assert_eq!(text(&target), "original");
}

#[test]
fn a_refused_build_leaves_nothing_behind() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let out = tmp.path().join("made");
    {
        let mut folder = OutputFolder::open(&out).expect("opens");
        folder
            .write_file(Path::new("one/two/a.txt"), b"a")
            .expect("written");
        folder
            .write_file(Path::new("b.txt"), b"b")
            .expect("written");
        // dropped without finish: the build was refused
    }
    assert!(
        !out.exists(),
        "the folder it made is gone with everything in it"
    );
}

#[test]
fn an_existing_empty_folder_stays_but_is_emptied_after_a_refusal() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    {
        let mut folder = OutputFolder::open(tmp.path()).expect("opens");
        folder
            .write_file(Path::new("a/b.txt"), b"b")
            .expect("written");
    }
    assert!(tmp.path().is_dir());
    assert_eq!(fs::read_dir(tmp.path()).expect("a folder").count(), 0);
}
