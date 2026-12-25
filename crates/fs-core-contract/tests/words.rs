//! The eight words are data: exactly eight, in wire order, and none of the old words among them.

use fs_core_contract::{LEVEL, REFUSED_OLD_OPTIONS, SCHEMA_DIR, WORDS};

#[test]
fn there_are_exactly_eight_words_in_wire_order() {
    assert_eq!(WORDS.len(), 8);
    for (index, word) in WORDS.iter().enumerate() {
        assert_eq!(
            usize::from(word.ordinal),
            index,
            "{} is out of order",
            word.name
        );
        assert_ne!(word.summary, "");
    }
    let names: Vec<_> = WORDS.iter().map(|w| w.name).collect();
    assert_eq!(
        names,
        [
            "hello",
            "page",
            "blob",
            "invoke",
            "changes",
            "watch",
            "revert",
            "introduce"
        ]
    );
}

#[test]
fn no_old_word_is_a_word() {
    for refused in REFUSED_OLD_OPTIONS {
        assert!(
            WORDS.iter().all(|w| w.name != refused.name),
            "{} is an old word",
            refused.name
        );
        assert_ne!(refused.now, "");
    }
    assert!(
        WORDS.iter().all(|w| w.name != "tree"),
        "tree belongs to the object host"
    );
    let refused: Vec<_> = REFUSED_OLD_OPTIONS.iter().map(|r| r.name).collect();
    assert_eq!(
        refused,
        ["narrowToAi", "invokeBy", "invokeIf", "invokeWithBlob"]
    );
}

#[test]
fn the_words_are_the_methods_of_the_schema() {
    let schema = std::fs::read_to_string(format!("{SCHEMA_DIR}/module.capnp")).unwrap();
    for word in WORDS {
        let line = format!("{} @{} (", word.name, word.ordinal);
        assert!(schema.contains(&line), "module.capnp has no `{line}`");
    }
    for refused in REFUSED_OLD_OPTIONS {
        assert!(
            !schema.contains(&format!("{} @", refused.name)),
            "{} is still a method",
            refused.name
        );
    }
    assert!(!schema.contains(" @8 ("), "eight methods, no more");
}

#[test]
fn the_level_is_a_plain_number() {
    assert_eq!(LEVEL, 1);
}

#[test]
fn every_schema_file_is_in_the_crate_folder() {
    for name in ["common", "records", "change", "module", "stamp", "instance"] {
        let path = format!("{SCHEMA_DIR}/{name}.capnp");
        assert!(std::path::Path::new(&path).is_file(), "{path} is missing");
    }
}
