//! The answer of the word `hello`, from the module side, and its reading: one writer and one reader for every module, host and fake.
//!
//! Pattern: Value Object pair (writer and reader of the one results message `hello_results`: the level and the provider name, framed as an Ok answer). A module
//! answers `hello` with [`hello_answer`]; the host's handshake reads it with [`read_hello_answer`]; nobody writes the capnp by hand.

use capnp::message::{Builder, ReaderOptions};
use capnp::serialize;

use crate::module_capnp::module::hello_results;
use crate::{Answer, WireError, encode_answer, split_answer};

/// Why an answer to `hello` could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HelloAnswerError {
    /// The body is not a well-framed answer.
    Wire(WireError),
    /// The module answered with a problem, not with its level.
    Problem,
    /// The results message is not the `hello` results.
    Unreadable,
    /// Bytes follow the one results message.
    Trailing,
    /// The provider is not a short name (1..=64 bytes of ASCII letters, digits, `-`, `_`, `.`).
    BadProvider,
}

/// The longest provider name, in bytes.
const PROVIDER_NAME_MAX: usize = 64;

fn is_provider_name(text: &str) -> bool {
    (1..=PROVIDER_NAME_MAX).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// The encoded Ok answer of the word `hello`: the status byte, then the results message with `level` and `provider`.
#[must_use]
pub fn hello_answer(level: u32, provider: &str) -> Vec<u8> {
    let mut message = Builder::new_default();
    {
        let mut results = message.init_root::<hello_results::Builder>();
        results.set_level(level);
        results.set_provider(provider);
    }
    encode_answer(Answer::Ok(&serialize::write_message_to_words(&message)))
}

/// Reads the answer of `hello`: the level and the provider name. The one reader for every host: the provider must be a short name and no byte may follow the message.
///
/// # Errors
/// [`HelloAnswerError`].
pub fn read_hello_answer(body: &[u8]) -> Result<(u32, String), HelloAnswerError> {
    let message = match split_answer(body).map_err(HelloAnswerError::Wire)? {
        Answer::Ok(message) => message,
        Answer::Problem(_) => return Err(HelloAnswerError::Problem),
    };
    let mut rest = message;
    let reader = serialize::read_message(&mut rest, ReaderOptions::new())
        .map_err(|_| HelloAnswerError::Unreadable)?;
    if !rest.is_empty() {
        return Err(HelloAnswerError::Trailing);
    }
    let results = reader
        .get_root::<hello_results::Reader>()
        .map_err(|_| HelloAnswerError::Unreadable)?;
    let provider = results
        .get_provider()
        .map_err(|_| HelloAnswerError::Unreadable)?
        .to_str()
        .map_err(|_| HelloAnswerError::Unreadable)?;
    if !is_provider_name(provider) {
        return Err(HelloAnswerError::BadProvider);
    }
    Ok((results.get_level(), provider.to_owned()))
}
