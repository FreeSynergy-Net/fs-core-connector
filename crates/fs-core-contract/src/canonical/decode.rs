//! The canonical decoder: strict, nothing is read leniently.
//!
//! Pattern: Parser - a cursor over the bytes that takes one length-prefixed field at a time.

use std::time::Duration;

use crate::names::{HostName, ParticipantName};
use crate::{Acting, ConnectionId, PeerFacts, Stamp, StampParts, StampProgram};
use fs_core_time::{BootId, Ticks};
use fs_core_value::{CheckedName, CommandWord, PackageName, Reference, Version};

use super::{MAX_FIELD, NONCE_LEN, StampError, VERSION, acting_from_code};

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn field(&mut self) -> Result<&'a [u8], StampError> {
        let (prefix, rest) = self
            .0
            .split_first_chunk::<4>()
            .ok_or(StampError::Truncated)?;
        let length = u32::from_be_bytes(*prefix) as usize;
        if length > MAX_FIELD {
            return Err(StampError::FieldTooLong);
        }
        if rest.len() < length {
            return Err(StampError::Truncated);
        }
        let (bytes, rest) = rest.split_at(length);
        self.0 = rest;
        Ok(bytes)
    }

    fn text(&mut self) -> Result<String, StampError> {
        String::from_utf8(self.field()?.to_vec()).map_err(|_| StampError::NotText)
    }

    fn optional<T>(
        &mut self,
        parse: impl FnOnce(&str) -> Option<T>,
    ) -> Result<Option<T>, StampError> {
        let text = self.text()?;
        if text.is_empty() {
            return Ok(None);
        }
        parse(&text).map(Some).ok_or(StampError::BadValue)
    }

    fn ticks(&mut self) -> Result<Ticks, StampError> {
        Ok(Ticks::since_boot(Duration::from_millis(
            u64::from_be_bytes(self.array()?),
        )))
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], StampError> {
        self.field()?
            .try_into()
            .map_err(|_| StampError::WrongFieldSize)
    }
}

/// Read canonical stamp bytes. The signature is not in them: the stamp read has `protected` empty.
///
/// # Errors
/// Every reason in [`StampError`]: wrong version, truncated or over-long or mis-sized field, unknown acting, bad text,
/// a value its type refuses, bad boot id, trailing bytes.
pub fn decode(bytes: &[u8]) -> Result<Stamp, StampError> {
    let (version, rest) = bytes.split_first().ok_or(StampError::Truncated)?;
    if *version != VERSION {
        return Err(StampError::WrongVersion);
    }
    let mut r = Reader(rest);
    let caller = r.text()?;
    let acting = acting_from_code(r.array::<1>()?[0])?;
    let seat = r.optional(|t| ParticipantName::parse(t).ok())?;
    let delegated = r.optional(|t| Reference::parse(t).ok())?;
    let principal = r.text()?;
    let origin_acting = acting_from_code(r.array::<1>()?[0])?;
    if origin_acting == Acting::Run {
        return Err(StampError::BadOrigin);
    }
    let origin_seat = r.optional(|t| ParticipantName::parse(t).ok())?;
    let audience = r.text()?;
    let home = r.optional(|t| Reference::parse(t).ok())?;
    let connection = ConnectionId::from_bytes(r.array::<16>()?);
    let uid = u32::from_be_bytes(r.array()?);
    let pid = u32::from_be_bytes(r.array()?);
    let started = r.ticks()?;
    let boot = BootId::parse(&r.text()?).map_err(|_| StampError::BadBootId)?;
    let issued = r.ticks()?;
    let expiry = r.ticks()?;
    let rights_epoch = u64::from_be_bytes(r.array()?);
    let nonce = r.field()?.to_vec();
    if nonce.len() != NONCE_LEN {
        return Err(StampError::BadNonce);
    }
    let word = r.optional(|t| CommandWord::parse(t).ok())?;
    let package = r.optional(|t| PackageName::parse(t).ok())?;
    let version = r.optional(|t| Version::parse(t).ok())?;
    // there is no half program: both or none
    let program = match (package, version) {
        (Some(package), Some(version)) => Some(StampProgram::new(package, version)),
        (None, None) => None,
        _ => return Err(StampError::BadValue),
    };
    if !r.0.is_empty() {
        return Err(StampError::TrailingBytes);
    }
    Ok(Stamp::from_parts(StampParts {
        caller: Reference::parse(&caller).map_err(|_| StampError::BadValue)?,
        acting,
        seat,
        delegated,
        origin_acting,
        origin_seat,
        principal: Reference::parse(&principal).map_err(|_| StampError::BadValue)?,
        audience: HostName::parse(&audience).map_err(|_| StampError::BadValue)?,
        home,
        peer: PeerFacts { uid, pid, started },
        connection,
        boot,
        issued,
        expiry,
        rights_epoch,
        nonce,
        word,
        program,
        protected: Vec::new(),
    }))
}
