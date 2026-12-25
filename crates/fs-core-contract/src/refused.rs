//! The options and words of the old contract that a module refuses when a caller still sends them.
//!
//! No field of the new contract carries them, so a caller cannot send them by accident; this list is data for the kit
//! that proves a module never answers an old word and never silently ignores one.
//!
//! Pattern: Value Object - a refused name and where its meaning lives now.

/// One option of the old contract and where its meaning lives now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefusedOption {
    /// The old name.
    pub name: &'static str,
    /// Where the meaning lives now.
    pub now: &'static str,
}

/// The refused old options: each was a word or a flag of the thirteen-word contract.
pub const REFUSED_OLD_OPTIONS: [RefusedOption; 4] = [
    RefusedOption {
        name: "narrowToAi",
        now: "the AI flag and seat of the door stamp",
    },
    RefusedOption {
        name: "invokeBy",
        now: "`invoke` with `InvokeOptions` (kind, activity, trail); the sender comes from the stamp",
    },
    RefusedOption {
        name: "invokeIf",
        now: "`invoke` with `InvokeOptions.expect` and `step`",
    },
    RefusedOption {
        name: "invokeWithBlob",
        now: "`invoke` with `InvokeOptions.source`",
    },
];
