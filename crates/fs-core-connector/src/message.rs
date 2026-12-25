//! One call on the wire and the one refusal.
//!
//! Pattern: Value Object. Layout of a call frame: a flag byte (0 = no stamp, 1 = stamp); with a stamp: four bytes big-endian length of
//! the canonical stamp bytes (at most 4096), those bytes, the 64 signature bytes; then the body to the end. Another flag, a stamp over
//! the limit or a short frame is refused. A reply frame is a status byte (0 = answer, 1 = refused) and the body; a refusal has an
//! EMPTY body and is always the same bytes, whatever the reason.

use crate::Signed;

/// The one reply of a refusal: status 1, no body. The same bytes for every cause.
pub const REFUSED_REPLY: [u8; 1] = [1];

const MAX_STAMP: usize = 4096;

/// A call: the stamp the caller got from the door (or none) and the body for the handler.
#[derive(Clone, Debug)]
pub struct Message {
    /// The stamp, when the caller sent one.
    pub stamp: Option<Signed>,
    /// What the handler reads.
    pub body: Vec<u8>,
}

impl Message {
    /// The bytes of the frame.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match &self.stamp {
            None => out.push(0),
            Some(signed) => {
                out.push(1);
                out.extend_from_slice(
                    &u32::try_from(signed.bytes.len())
                        .unwrap_or(u32::MAX)
                        .to_be_bytes(),
                );
                out.extend_from_slice(&signed.bytes);
                out.extend_from_slice(&signed.signature);
            }
        }
        out.extend_from_slice(&self.body);
        out
    }

    /// Reads the frame strictly; `None` for anything that is not the layout.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (flag, rest) = bytes.split_first()?;
        match flag {
            0 => Some(Self {
                stamp: None,
                body: rest.to_vec(),
            }),
            1 => {
                let (length, rest) = rest.split_first_chunk::<4>()?;
                let length = usize::try_from(u32::from_be_bytes(*length)).ok()?;
                if length > MAX_STAMP || rest.len() < length.checked_add(64)? {
                    return None;
                }
                let (stamp, rest) = rest.split_at(length);
                let (signature, body) = rest.split_at(64);
                Some(Self {
                    stamp: Some(Signed {
                        bytes: stamp.to_vec(),
                        signature: signature.try_into().ok()?,
                    }),
                    body: body.to_vec(),
                })
            }
            _ => None,
        }
    }
}
