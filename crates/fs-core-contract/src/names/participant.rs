//! The name of a participant: the AI or bot that holds a seat.
//!
//! Pattern: Value Object - checked once. It comes from a fact of the door (a seat), never from what a caller says about
//! itself.

use fs_core_value::{CheckedName, ValueProblem};

/// The longest participant name, in bytes.
pub const PARTICIPANT_NAME_MAX: usize = 64;

/// A participant (a seat): 1 to [`PARTICIPANT_NAME_MAX`] bytes of lower-case ASCII letters, digits, `-`, `_` and `.`; the
/// first and the last a letter or digit; no two separators in a row.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParticipantName(String);

impl ParticipantName {
    /// A name from the spelling a person or a seat gave: trimmed and lower-cased, then [`parse`](CheckedName::parse)d.
    /// `Claude-1 ` and `claude-1` are the same participant.
    ///
    /// # Errors
    /// As [`parse`](CheckedName::parse), on the folded text.
    pub fn from_spelling(text: &str) -> Result<Self, ValueProblem> {
        Self::parse(&text.trim().to_lowercase())
    }
}

impl CheckedName for ParticipantName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        let (Some(first), Some(last)) = (text.bytes().next(), text.bytes().next_back()) else {
            return Err(ValueProblem::Empty);
        };
        if text.len() > PARTICIPANT_NAME_MAX {
            return Err(ValueProblem::TooLong);
        }
        let word = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        let formed = word(first)
            && word(last)
            && text
                .bytes()
                .all(|b| word(b) || matches!(b, b'-' | b'_' | b'.'))
            && !text
                .as_bytes()
                .windows(2)
                .any(|w| !word(w[0]) && !word(w[1]));
        if formed {
            Ok(Self(text.to_owned()))
        } else {
            Err(ValueProblem::Character)
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ParticipantName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
