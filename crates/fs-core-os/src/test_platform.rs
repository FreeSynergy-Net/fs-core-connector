//! Pattern: Test rows (the platform words: the tree, the architecture words, the triple rows and the strict reading).

use crate::PlatformWords;

fn words() -> &'static PlatformWords {
    PlatformWords::standard()
}

#[test]
fn the_tree_is_the_decided_shape() {
    let w = words();
    assert_eq!(w.chain("fedora"), Some(vec!["fedora", "linux", "unix"]));
    assert_eq!(w.chain("android"), Some(vec!["android", "linux", "unix"]));
    assert_eq!(w.chain("macos"), Some(vec!["macos", "apple", "unix"]));
    assert_eq!(w.chain("ios"), Some(vec!["ios", "apple", "unix"]));
    assert_eq!(w.chain("bsd"), Some(vec!["bsd", "unix"]));
    for beside in ["windows", "harmony", "web"] {
        assert_eq!(
            w.chain(beside),
            Some(vec![beside]),
            "{beside} stands beside unix"
        );
    }
    assert_eq!(w.chain("gnu"), None, "an ABI is no platform word");
    assert_eq!(w.chain("x86_64"), None, "an architecture is no node");
}

#[test]
fn an_artifact_fits_its_own_node_or_a_parent_of_the_machine_and_nothing_else() {
    let w = words();
    assert!(w.node_fits("fedora", "fedora"));
    assert!(w.node_fits("linux", "fedora"));
    assert!(w.node_fits("unix", "fedora"));
    assert!(!w.node_fits("debian", "fedora"), "a sibling does not fit");
    assert!(
        !w.node_fits("fedora", "linux"),
        "a child does not fit its parent's machine"
    );
    assert!(!w.node_fits("linux", "windows"));
    assert!(!w.node_fits("nothing", "fedora") && !w.node_fits("fedora", "nothing"));
}

#[test]
fn architecture_words_and_their_foreign_spellings() {
    let w = words();
    for (spelling, arch) in [
        ("x86_64", "x86_64"),
        ("amd64", "x86_64"),
        ("x64", "x86_64"),
        ("arm64", "aarch64"),
        ("aarch64", "aarch64"),
        ("riscv64", "riscv64"),
        ("wasm32", "wasm32"),
    ] {
        assert_eq!(w.arch(spelling), Some(arch), "{spelling}");
    }
    assert_eq!(w.arch("sparc"), None);
    assert_eq!(w.arch("linux"), None, "a node is no architecture");
}

#[test]
fn the_machine_architecture_is_a_row_not_a_guess() {
    // every machine this crate is built and tested on has a row; a build on an unnamed architecture gets none (equal arch only)
    let rust = std::env::consts::ARCH;
    let expected = ["x86_64", "aarch64", "riscv64", "wasm32"].contains(&rust);
    assert_eq!(words().this_arch().is_some(), expected, "{rust}");
}

#[test]
fn a_triple_gives_two_attributes_and_the_abi_apart() {
    let w = words();
    let row = w.triple("x86_64-unknown-linux-gnu").unwrap();
    assert_eq!(
        (row.arch, row.node, row.abi),
        ("x86_64", "linux", Some("gnu"))
    );
    let musl = w.triple("x86_64-unknown-linux-musl").unwrap();
    assert_eq!(
        (musl.arch, musl.node),
        (row.arch, row.node),
        "glibc and musl are the same platform words"
    );
    assert_ne!(
        musl.abi, row.abi,
        "they differ only in the artifact requirement"
    );
    let win = w.triple("aarch64-pc-windows-msvc").unwrap();
    assert_eq!(
        (win.arch, win.node, win.abi),
        ("aarch64", "windows", Some("msvc"))
    );
    let app = w.triple("aarch64-apple-darwin").unwrap();
    assert_eq!((app.arch, app.node, app.abi), ("aarch64", "macos", None));
    assert_eq!(
        w.triple("x86_64-linux-gnu").unwrap().node,
        "linux",
        "the short spelling of the card"
    );
    assert_eq!(
        w.triple("x86_64-unknown-linux"),
        None,
        "an unmapped triple is never guessed"
    );
}

#[test]
fn every_row_of_the_shipped_data_points_at_words_that_exist() {
    let w = words();
    let text = include_str!("../data/platform-words.txt");
    let mut triples = 0;
    for line in text.lines().filter(|l| l.starts_with("triple ")) {
        let triple = line.split(' ').nth(1).unwrap();
        let row = w.triple(triple).unwrap();
        assert!(
            w.arch(row.arch).is_some() && w.is_node(row.node),
            "{triple}"
        );
        assert!(
            !w.is_node(row.abi.unwrap_or("-")),
            "an ABI is never a node: {triple}"
        );
        triples += 1;
    }
    assert!(triples >= 20);
}

#[test]
fn the_node_of_this_build_is_a_node_of_the_tree() {
    let name = crate::this_node().name();
    // the root node (a family without parts) is the only name that the tree does not carry: it is every family's away
    assert!(words().is_node(name) || name == "root", "{name}");
}

#[test]
fn the_reading_is_strict() {
    let refuse = |text: &str| PlatformWords::parse(text).unwrap_err();
    assert_eq!(
        refuse("flavour a b").reason,
        "an unknown kind of row or a wrong number of words"
    );
    assert_eq!(
        refuse("node a").reason,
        "an unknown kind of row or a wrong number of words"
    );
    assert_eq!(refuse("node a -\nnode a -").line, 2);
    assert_eq!(
        refuse("node a b").reason,
        "the parent is not defined by an earlier row"
    );
    assert_eq!(
        refuse("node A -").reason,
        "a word is empty or has a character outside a-z 0-9 _ - ."
    );
    assert_eq!(
        refuse("node a  -").reason,
        "a word is empty or has a character outside a-z 0-9 _ - ."
    );
    assert_eq!(
        refuse("arch x y\narch x z").reason,
        "the architecture word is defined twice"
    );
    assert_eq!(
        refuse("arch x y\nalias x x").reason,
        "the alias is defined twice"
    );
    assert_eq!(
        refuse("alias a x").reason,
        "the alias names an architecture no earlier row defines"
    );
    assert_eq!(
        refuse("node n -\ntriple t x n -").reason,
        "the triple names an architecture no earlier row defines"
    );
    assert_eq!(
        refuse("arch x y\ntriple t x n -").reason,
        "the triple names a node no earlier row defines"
    );
    assert_eq!(
        refuse("arch x y\nnode n -\ntriple t x n -\ntriple t x n -").reason,
        "the triple is defined twice"
    );
    assert!(PlatformWords::parse("# only a comment\n\n").is_ok());
}
