//! The answer of a call, `fs-command-answer/1`: one output object, a window state, or a refusal.
//!
//! A call shape, not a command: the command itself (its model, names and canonical bytes `fs-command/1`) is in
//! `fs-core-command`. An answer names its object by id and does not carry the object itself. Its refusals read
//! [`FormatName`] (in `fs-core-command`) and [`DoorCode`] (the names that only a refusal carries) and are refused with
//! `fs_core_command::AnswerError`; the
//! fields are read with the one `FieldReader` of `fs-core-command`.
//!
//! Layout: see [`encode_answer`] and [`decode_answer`].
//!
//! Pattern: Value Object - closed, plain data with one canonical form.

mod answer;
mod answer_codec;

pub use answer::{CommandAnswer, Refusal, RefusalCode, WindowState};
pub use answer_codec::{decode_answer, encode_answer};

/// The version byte that starts the canonical bytes of an answer.
pub const VERSION: u8 = 1;

/// The domain tag at the start of the bytes of an answer.
pub const ANSWER_DOMAIN_TAG: &str = "fs-command-answer/1";

/// The longest detail text of a refusal, in bytes.
pub const MAX_DETAIL: usize = 1024;
