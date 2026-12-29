//! The canonical bytes of the door stamp, `fs-door-stamp/2`: the one encoder and decoder.
//!
//! The door signs these bytes and every door client verifies the signature over exactly these bytes; signing and
//! verifying are not here. The layout is fixed, never serde-dependent and never Cap'n Proto: a version byte first, then
//! every field in the order of [`Stamp`](crate::Stamp), each with a four-byte big-endian length prefix. The signature itself is not
//! part of the bytes it signs.
//!
//! Decoding is strict: a wrong version, an unknown acting, a truncated field, an over-long field, a field of the wrong
//! size, text that is not valid UTF-8, a value its type refuses (a name, a reference, a boot id) and trailing bytes are all refused, never read leniently.
//!
//! The value is the [`Stamp`] of this crate: there is no second stamp type. An absent seat, delegate, home, command word or program is
//! an empty field; the word, the package id and the version of the program are the last three fields, after the nonce (the program is both package fields or none). One tick is one millisecond since boot. The signature (`protected`) is not part of the signed bytes, so
//! a decoded stamp has it empty.
//!
//! Pattern: Value Object - the stamp is plain data with one canonical form; Memento - the bytes are the reference
//! the signature is made over.

mod decode;
mod encode;
mod error;

pub use decode::decode;
pub use encode::encode;
pub use error::StampError;

use crate::Acting;

const fn acting_code(acting: Acting) -> u8 {
    match acting {
        Acting::Person => 0,
        Acting::Ai => 1,
        Acting::Machine => 2,
        Acting::Run => 3,
    }
}

const fn acting_from_code(code: u8) -> Result<Acting, StampError> {
    match code {
        0 => Ok(Acting::Person),
        1 => Ok(Acting::Ai),
        2 => Ok(Acting::Machine),
        3 => Ok(Acting::Run),
        _ => Err(StampError::UnknownActing),
    }
}

/// The version byte that starts the canonical bytes (`fs-door-stamp/2`).
pub const VERSION: u8 = 2;

/// The domain tag a signer puts before the bytes, so a signature over a stamp can never be read as another message.
pub const DOMAIN_TAG: &str = "fs-door-stamp/2";

/// The exact size of the nonce the door mints, in bytes; any other size is refused both ways.
pub const NONCE_LEN: usize = 16;

/// The longest a text field may be, in bytes.
pub const MAX_FIELD: usize = 1024;
