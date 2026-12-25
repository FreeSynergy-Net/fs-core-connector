//! The one byte form of a call and of its answer, for the eight words.
//!
//! The connector hands a host handler a body after the door stamp is checked; the host kit dispatches on the word and the
//! argument bytes. Both use this form, so nobody invents another. Only the framing is here: the message inside is a
//! Cap'n Proto message (standard stream framing, unpacked) that the handler parses.
//!
//! Call body: 2 bytes ordinal (big-endian), then the params message. Answer body: 1 status byte (0 ok, 1 problem), then
//! the results message (ok) or a `Common.Problem` message (problem).
//!
//! Pattern: Value Object - framing is plain bytes, no state.

use std::fmt;

/// How a word touches the module's records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Reads only.
    Read,
    /// Writes records (a change is recorded).
    Write,
    /// States who the caller is to the module; writes no record. The door stamp is still checked.
    Session,
}

/// One of the eight module words, closed. The ordinal is the method ordinal in `module.capnp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Word {
    /// `hello`
    Hello,
    /// `page`
    Page,
    /// `blob`
    Blob,
    /// `invoke`
    Invoke,
    /// `changes`
    Changes,
    /// `watch`
    Watch,
    /// `revert`
    Revert,
    /// `introduce`
    Introduce,
}

impl Word {
    /// The eight words in wire order.
    pub const ALL: [Word; 8] = [
        Word::Hello,
        Word::Page,
        Word::Blob,
        Word::Invoke,
        Word::Changes,
        Word::Watch,
        Word::Revert,
        Word::Introduce,
    ];

    /// The method ordinal in `module.capnp`.
    #[must_use]
    pub const fn ordinal(self) -> u16 {
        self as u16
    }

    /// The word of a method ordinal, or `None` for an ordinal that is no word.
    #[must_use]
    pub fn from_ordinal(ordinal: u16) -> Option<Word> {
        Word::ALL.get(usize::from(ordinal)).copied()
    }

    /// The method name on the wire.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Word::Hello => "hello",
            Word::Page => "page",
            Word::Blob => "blob",
            Word::Invoke => "invoke",
            Word::Changes => "changes",
            Word::Watch => "watch",
            Word::Revert => "revert",
            Word::Introduce => "introduce",
        }
    }

    /// The access class of the word.
    #[must_use]
    pub const fn access(self) -> Access {
        match self {
            Word::Hello | Word::Page | Word::Blob | Word::Changes | Word::Watch => Access::Read,
            Word::Invoke | Word::Revert => Access::Write,
            Word::Introduce => Access::Session,
        }
    }
}

/// A body that is not a well-framed call or answer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WireError {
    /// Fewer than 2 bytes: no ordinal.
    CallTooShort,
    /// The ordinal is no word.
    UnknownWord(u16),
    /// The message part is empty.
    EmptyMessage,
    /// The answer body is empty: no status byte.
    AnswerTooShort,
    /// The status byte is neither 0 nor 1.
    BadStatus(u8),
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WireError::CallTooShort => write!(f, "call body shorter than 2 bytes"),
            WireError::UnknownWord(ordinal) => write!(f, "unknown word ordinal {ordinal}"),
            WireError::EmptyMessage => write!(f, "the message part is empty"),
            WireError::AnswerTooShort => write!(f, "answer body is empty"),
            WireError::BadStatus(status) => write!(f, "unknown answer status {status}"),
        }
    }
}

impl std::error::Error for WireError {}

/// Frame a call: the ordinal (2 bytes, big-endian), then the params message the caller wrote.
#[must_use]
pub fn encode_call(word: Word, args: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(2 + args.len());
    body.extend_from_slice(&word.ordinal().to_be_bytes());
    body.extend_from_slice(args);
    body
}

/// Split a call body into the word and the params message bytes. The message is not parsed here.
///
/// # Errors
/// [`WireError::CallTooShort`], [`WireError::UnknownWord`] or [`WireError::EmptyMessage`].
pub fn split_call(body: &[u8]) -> Result<(Word, &[u8]), WireError> {
    let [high, low, args @ ..] = body else {
        return Err(WireError::CallTooShort);
    };
    let ordinal = u16::from_be_bytes([*high, *low]);
    let word = Word::from_ordinal(ordinal).ok_or(WireError::UnknownWord(ordinal))?;
    if args.is_empty() {
        return Err(WireError::EmptyMessage);
    }
    Ok((word, args))
}

/// An answer to frame: the results message, or a `Common.Problem` message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer<'a> {
    /// The results message bytes.
    Ok(&'a [u8]),
    /// A `Common.Problem` message bytes.
    Problem(&'a [u8]),
}

/// A split answer; the same two cases as [`Answer`].
pub type AnswerRef<'a> = Answer<'a>;

/// Frame an answer: the status byte (0 ok, 1 problem), then the message bytes.
#[must_use]
pub fn encode_answer(answer: Answer<'_>) -> Vec<u8> {
    let (status, message) = match answer {
        Answer::Ok(message) => (0u8, message),
        Answer::Problem(message) => (1u8, message),
    };
    let mut body = Vec::with_capacity(1 + message.len());
    body.push(status);
    body.extend_from_slice(message);
    body
}

/// Split an answer body. The message is not parsed here.
///
/// # Errors
/// [`WireError::AnswerTooShort`], [`WireError::BadStatus`] or [`WireError::EmptyMessage`].
pub fn split_answer(body: &[u8]) -> Result<AnswerRef<'_>, WireError> {
    let [status, message @ ..] = body else {
        return Err(WireError::AnswerTooShort);
    };
    let answer = match status {
        0 => Answer::Ok(message),
        1 => Answer::Problem(message),
        other => return Err(WireError::BadStatus(*other)),
    };
    if message.is_empty() {
        return Err(WireError::EmptyMessage);
    }
    Ok(answer)
}
