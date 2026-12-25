//! What a start of a program or workflow answers about its window, and how it crosses the answer of a call.
//!
//! The answer of a call (in `fs-core-command`) carries a generic [`AnswerValue`]; this type converts at its own edge. The
//! plain encoding is the basic type `choice` with the word of the state as text: `opened`, `raised`, `closed`, `reused`.
//!
//! Pattern: Value Object - closed, plain data; Adapter at the edge: `TryFrom` to and from the generic output.

use fs_core_command::{AnswerError, AnswerValue};
use fs_core_value::BasicType;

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

impl WindowState {
    /// The word of the state, as written in the output.
    #[must_use]
    pub fn as_word(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::Raised => "raised",
            Self::Closed => "closed",
            Self::Reused => "reused",
        }
    }
}

impl TryFrom<WindowState> for AnswerValue {
    type Error = AnswerError;

    /// The output `choice` with the word of the state.
    ///
    /// # Errors
    /// Never in practice: the words are short and the kind is known; the type of the error is the one of the output.
    fn try_from(state: WindowState) -> Result<Self, Self::Error> {
        AnswerValue::new(BasicType::Choice, state.as_word())
    }
}

impl TryFrom<&AnswerValue> for WindowState {
    type Error = AnswerError;

    /// The state an output names.
    ///
    /// # Errors
    /// [`AnswerError::UnknownTag`] when the output is not of the kind `choice` or its text is no state word.
    fn try_from(value: &AnswerValue) -> Result<Self, Self::Error> {
        if value.kind() != BasicType::Choice {
            return Err(AnswerError::UnknownTag);
        }
        match value.text() {
            "opened" => Ok(Self::Opened),
            "raised" => Ok(Self::Raised),
            "closed" => Ok(Self::Closed),
            "reused" => Ok(Self::Reused),
            _ => Err(AnswerError::UnknownTag),
        }
    }
}
