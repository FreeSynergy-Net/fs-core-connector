//! The names that are plain kebab words only the contract needs: profile, host and seat kind.
//!
//! Pattern: Value Object - checked once, then read as written. Each is its own type, so a module can never be passed where a
//! host is meant.

use fs_core_value::{CheckedName, KEBAB_WORD_MAX, ValueProblem, check_kebab};

macro_rules! kebab_word {
    ($(#[$doc:meta])* $name:ident, $max:ident, $max_doc:literal) => {
        #[doc = $max_doc]
        pub const $max: usize = KEBAB_WORD_MAX;

        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, ValueProblem> {
                check_kebab(text)?;
                Ok(Self(text.to_owned()))
            }

            fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

kebab_word!(
    /// The name of a permit profile (`bot-seat`): a kebab word.
    ProfileName,
    PROFILE_NAME_MAX,
    "The longest name of a permit profile, in bytes."
);
kebab_word!(
    /// The name of a host (`object-host`): the one host a stamp is for. A kebab word.
    HostName,
    HOST_NAME_MAX,
    "The longest name of a host, in bytes."
);
kebab_word!(
    /// The kind of a seat (`ai`, `bot`): a fact of the door, as a kebab word.
    SeatKind,
    SEAT_KIND_MAX,
    "The longest kind of a seat, in bytes."
);
