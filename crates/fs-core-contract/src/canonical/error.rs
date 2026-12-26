//! Why canonical stamp bytes are refused.
//!
//! Pattern: Value Object - a closed list of reasons; the receiver gives the caller one equal refusal and puts the reason
//! only into its own audit line.

use std::fmt;

/// Why a stamp is refused when it is written or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StampError {
    /// The first byte is not the version this crate reads.
    WrongVersion,
    /// The bytes end inside a field or before the last field.
    Truncated,
    /// A field is longer than the limit.
    FieldTooLong,
    /// A field has the wrong size (a number, the connection id, the acting byte).
    WrongFieldSize,
    /// The acting byte is none of person, ai, machine, run.
    UnknownActing,
    /// The origin acting byte is `run`: a chain starts with a person, an AI or a machine, never a run.
    BadOrigin,
    /// A text field is not valid UTF-8.
    NotText,
    /// The boot id is empty, longer than 64 characters or holds a character outside `[0-9a-zA-Z-]`.
    BadBootId,
    /// The nonce is not exactly 16 bytes.
    BadNonce,
    /// A field is not a valid value of its type (a name, a reference, a number of ticks).
    BadValue,
    /// Bytes remain after the last field.
    TrailingBytes,
}

impl fmt::Display for StampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::WrongVersion => "wrong version",
            Self::Truncated => "truncated",
            Self::FieldTooLong => "a field is too long",
            Self::WrongFieldSize => "a field has the wrong size",
            Self::UnknownActing => "unknown acting",
            Self::BadOrigin => "bad origin",
            Self::NotText => "a text field is not valid text",
            Self::BadBootId => "bad boot id",
            Self::BadNonce => "bad nonce",
            Self::BadValue => "a field is not a valid value",
            Self::TrailingBytes => "trailing bytes",
        })
    }
}

impl std::error::Error for StampError {}
