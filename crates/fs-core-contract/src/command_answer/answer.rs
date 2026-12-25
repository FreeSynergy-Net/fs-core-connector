//! The answer of a command: one output object, or a refusal.
//!
//! This is a minimal draft: an answer names its object by id and does not carry the object itself.
//!
//! Pattern: Value Object - closed, plain data.

use fs_core_command::{AnswerError, FormatName};
use fs_core_value::ObjectId;

use crate::names::DoorCode;

/// What a start of a program or workflow can answer. A draft: it grows with the window host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WindowState {
    /// A new window was opened.
    Opened,
    /// An open window was brought to the front.
    Raised,
    /// A window was closed.
    Closed,
    /// An open window took the command and stayed as it was.
    Reused,
}

/// Why a command gave no output, by the owner of the refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RefusalCode {
    /// A format refused the syntax; the text is `<format>-syntax`.
    FormatSyntax(FormatName),
    /// The word registry does not know the word: `word-unknown`.
    WordUnknown,
    /// The door refused, with its own code.
    Door(DoorCode),
}

const SYNTAX: &str = "-syntax";
const UNKNOWN: &str = "word-unknown";

impl RefusalCode {
    /// The code as text: `<format>-syntax`, `word-unknown` or the door's own code.
    #[must_use]
    pub fn as_text(&self) -> String {
        match self {
            Self::FormatSyntax(format) => format!("{format}{SYNTAX}"),
            Self::WordUnknown => UNKNOWN.to_owned(),
            Self::Door(code) => code.to_string(),
        }
    }

    /// Read a code from its text; the exact inverse of [`as_text`](Self::as_text).
    ///
    /// # Errors
    /// [`AnswerError::BadName`] when the text is no kebab word.
    pub fn parse(text: &str) -> Result<Self, AnswerError> {
        if text == UNKNOWN {
            return Ok(Self::WordUnknown);
        }
        match text.strip_suffix(SYNTAX) {
            Some(format) => Ok(Self::FormatSyntax(FormatName::parse(format)?)),
            None => Ok(Self::Door(DoorCode::parse(text)?)),
        }
    }
}

/// A refusal: its code and, optionally, where it failed (for example the parameter).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The code.
    pub code: RefusalCode,
    /// Free text about the place; at most 1 KiB.
    pub detail: Option<String>,
}

/// The answer of a command. Minimal on purpose: an id says which object, and the host reads the object itself.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandAnswer {
    /// The id of the record the command made or read.
    Record(ObjectId),
    /// The id of the object the command made or read.
    Object(ObjectId),
    /// The state of the window a start answered.
    WindowState(WindowState),
    /// The command was refused.
    Refused(Refusal),
}
