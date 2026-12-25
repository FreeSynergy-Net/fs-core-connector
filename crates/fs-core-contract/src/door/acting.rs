//! `Acting`: in which way the caller of a stamp acts.
//!
//! Pattern: Value Object over a closed set - there is no flag beside it: that a caller is an AI is read from `Acting`,
//! never from an option. An unknown word is refused when read, never read leniently.

use fs_core_value::ValueProblem;

/// In which way the caller acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Acting {
    /// A person, at their own seat.
    Person,
    /// An AI.
    Ai,
    /// A machine (a host or a bot without a person at the keys).
    Machine,
    /// A run (a workflow run for someone).
    Run,
}

/// The words of [`Acting`] in the order of the enum.
pub const ACTING_WORDS: &[&str] = &["person", "ai", "machine", "run"];

impl Acting {
    /// The word of this way, one of [`ACTING_WORDS`].
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Person => ACTING_WORDS[0],
            Self::Ai => ACTING_WORDS[1],
            Self::Machine => ACTING_WORDS[2],
            Self::Run => ACTING_WORDS[3],
        }
    }

    /// The way of a word, the reverse of [`Self::word`].
    ///
    /// # Errors
    /// `NotInList` for every other word (also another case): an unknown acting is refused.
    pub fn from_word(word: &str) -> Result<Self, ValueProblem> {
        [Self::Person, Self::Ai, Self::Machine, Self::Run]
            .into_iter()
            .find(|acting| acting.word() == word)
            .ok_or(ValueProblem::NotInList)
    }

    /// Whether the caller is an AI.
    #[must_use]
    pub const fn is_ai(self) -> bool {
        matches!(self, Self::Ai)
    }
}
