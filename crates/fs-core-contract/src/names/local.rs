//! The code a door refuses with.
//!
//! Pattern: Value Object - checked once, then read as written. A kebab word ([`check_kebab`]); it refuses with
//! `fs_core_command::AnswerError::BadName`.

use std::fmt;

use fs_core_command::AnswerError;
use fs_core_value::check_kebab;

fn check(text: &str) -> Result<(), AnswerError> {
    check_kebab(text).map_err(|_| AnswerError::BadName)
}

/// The code a door refuses with: a kebab word that is neither `word-unknown` nor ends in `-syntax`, so a code read back is
/// never taken for another kind of refusal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DoorCode(String);

impl DoorCode {
    /// The door code `text`.
    ///
    /// # Errors
    /// [`AnswerError::BadName`] when `text` is not a kebab word, is `word-unknown` or ends in `-syntax`.
    pub fn parse(text: &str) -> Result<Self, AnswerError> {
        if text == "word-unknown" || text.ends_with("-syntax") {
            return Err(AnswerError::BadName);
        }
        check(text)?;
        Ok(Self(text.to_owned()))
    }

    /// The code as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DoorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
