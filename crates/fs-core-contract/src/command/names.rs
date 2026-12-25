//! The checked kebab names this module defines itself.
//!
//! `fs-kernel-types` has no public kebab name for these five, and its kebab rule is private; each type here checks with
//! the rule of `ModuleName` (1 to 63 bytes of lower-case letters, digits and `-`, the first a letter, the last a letter
//! or digit, no `--`), so there is one rule. They move to the shared types crate when a second repo needs them.
//!
//! Pattern: Value Object - checked once, then read as written.

use std::fmt;

use fs_kernel_types::{CheckedName, ModuleName};

use super::CommandError;

pub(super) fn check_kebab(text: &str) -> Result<(), CommandError> {
    ModuleName::parse(text)
        .map(|_| ())
        .map_err(|_| CommandError::BadName)
}

macro_rules! kebab_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// The name `text`, kept as written.
            ///
            /// # Errors
            /// [`CommandError::BadName`] when `text` is not a kebab word.
            pub fn parse(text: &str) -> Result<Self, CommandError> {
                check_kebab(text)?;
                Ok(Self(text.to_owned()))
            }

            /// The name as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

kebab_name!(
    /// The name of a frontend a program opens in.
    FrontendName
);
kebab_name!(
    /// The name of a workflow.
    WorkflowName
);
kebab_name!(
    /// The name of a parameter; a command holds each at most once.
    ParamName
);
kebab_name!(
    /// The name of a format (`markdown`, `program-file`): the first part of a syntax refusal code.
    FormatName
);
/// The code a door refuses with: a kebab word that is neither `word-unknown` nor ends in `-syntax`, so a code read back is
/// never taken for another kind of refusal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DoorCode(String);

impl DoorCode {
    /// The door code `text`.
    ///
    /// # Errors
    /// [`CommandError::BadName`] when `text` is not a kebab word, is `word-unknown` or ends in `-syntax`.
    pub fn parse(text: &str) -> Result<Self, CommandError> {
        if text == "word-unknown" || text.ends_with("-syntax") {
            return Err(CommandError::BadName);
        }
        check_kebab(text)?;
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
