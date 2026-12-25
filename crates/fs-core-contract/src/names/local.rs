//! The code a door refuses with.
//!
//! Pattern: Value Object - checked once, then read as written. It holds a [`CodeWord`] of `fs-core-command` (the one rule:
//! a kebab word that is neither `word-unknown` nor ends in `-syntax`) and converts to and from it at this edge, so the
//! answer of a call names no door type.

use std::fmt;

use fs_core_command::{AnswerError, CodeWord};

/// The code a door refuses with.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DoorCode(CodeWord);

impl DoorCode {
    /// The door code `text`.
    ///
    /// # Errors
    /// [`AnswerError::BadName`] when `text` is not a kebab word, is `word-unknown` or ends in `-syntax`.
    pub fn parse(text: &str) -> Result<Self, AnswerError> {
        CodeWord::parse(text).map(Self)
    }

    /// The code as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<DoorCode> for CodeWord {
    fn from(code: DoorCode) -> Self {
        code.0
    }
}

impl From<CodeWord> for DoorCode {
    fn from(word: CodeWord) -> Self {
        Self(word)
    }
}

impl fmt::Display for DoorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
