//! The one command and its canonical bytes, `fs-command/1`, and the answer it gives, `fs-command-answer/1`.
//!
//! Every notation (command line, markdown link, html element, program file) gives the same [`Command`]: a [`Mode`], a
//! [`Target`] and a list of named text parameters, sorted by name. The bytes defined here are the one form the notations
//! are compared by; a notation never adds meaning to them. The answer is a [`CommandAnswer`].
//!
//! Layout: a version byte `1`, the domain tag as a length-prefixed field, the mode byte (0 act, 1 render), the target
//! tag byte (0 word, 1 object, 2 program, 3 workflow) and the target fields, each text field behind a four-byte big-endian
//! length. An object id is its 16 raw bytes; an absent frontend is a presence byte 0 and a zero-length field. Then the
//! parameter count (two bytes, big-endian) and each name and value as length-prefixed fields, names strictly ascending.
//!
//! Decoding is strict: a wrong version or tag, a truncation at any point, trailing bytes, unsorted or repeated
//! parameters, an unknown tag, a breached bound and a bad name are all refused.
//!
//! The checked names of a frontend, a workflow, a parameter, a format and a door code are defined here (see
//! [`names`]); they are the kebab rule of `fs-kernel-types`. The names of a module, word, kind and program are the
//! `fs-kernel-types` types.
//!
//! Pattern: Value Object - a command is plain data with one canonical form; Builder - `Command::new` is the only way in
//! and holds every bound.

mod answer;
mod answer_codec;
mod codec;
mod decode;
mod encode;
mod error;
mod model;
pub mod names;

pub use answer::{CommandAnswer, Refusal, RefusalCode, WindowState};
pub use answer_codec::{decode_answer, encode_answer};
pub use decode::decode;
pub use encode::encode;
pub use error::CommandError;
pub use model::{Command, Mode, Target};
pub use names::{DoorCode, FormatName, FrontendName, ParamName, WorkflowName};

/// The version byte that starts the canonical bytes of a command and of an answer.
pub const VERSION: u8 = 1;

/// The domain tag at the start of the bytes of a command.
pub const DOMAIN_TAG: &str = "fs-command/1";

/// The domain tag at the start of the bytes of an answer.
pub const ANSWER_DOMAIN_TAG: &str = "fs-command-answer/1";

/// The longest canonical target text, in bytes.
pub const MAX_TARGET_TEXT: usize = 2048;

/// The most parameters a command holds.
pub const MAX_PARAMS: usize = 32;

/// The longest value of a parameter, in bytes.
pub const MAX_VALUE: usize = 1024;

/// The longest detail text of a refusal, in bytes.
pub const MAX_DETAIL: usize = 1024;
