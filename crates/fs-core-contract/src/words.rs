//! The eight module words as data, for the kit that checks a module and for a caller that lists what a module serves.
//!
//! Pattern: Value Object - a word is a name, the ordinal of the method on the wire and one line of what it does.

/// Data about one word of the `Module` contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordInfo {
    /// The method name on the wire.
    pub name: &'static str,
    /// The ordinal of the method in `module.capnp`.
    pub ordinal: u16,
    /// What the word does, in one line.
    pub summary: &'static str,
}

/// The eight words, in wire order. Exactly eight: a word is added only with a new level.
pub const WORDS: [WordInfo; 8] = [
    WordInfo {
        name: "hello",
        ordinal: 0,
        summary: "the level the module speaks and who it is",
    },
    WordInfo {
        name: "page",
        ordinal: 1,
        summary: "records of a form for the asker, one page at a time",
    },
    WordInfo {
        name: "blob",
        ordinal: 2,
        summary: "the bytes of an image or file field of one record",
    },
    WordInfo {
        name: "invoke",
        ordinal: 3,
        summary: "a write command with its options",
    },
    WordInfo {
        name: "changes",
        ordinal: 4,
        summary: "the changes of the own program, newest first",
    },
    WordInfo {
        name: "watch",
        ordinal: 5,
        summary: "push every change in a scope to a sink",
    },
    WordInfo {
        name: "revert",
        ordinal: 6,
        summary: "take a change back as a new undo change",
    },
    WordInfo {
        name: "introduce",
        ordinal: 7,
        summary: "name the program of this connection",
    },
];
