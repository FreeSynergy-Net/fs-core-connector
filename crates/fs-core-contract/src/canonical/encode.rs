//! The canonical encoder.
//!
//! Pattern: Builder - writes the fields in their one fixed order.

use crate::{Acting, Stamp};
use fs_core_time::Ticks;
use fs_core_value::{CheckedName, Reference};

use super::{MAX_FIELD, NONCE_LEN, StampError, VERSION, acting_code};

fn field(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), StampError> {
    if bytes.len() > MAX_FIELD {
        return Err(StampError::FieldTooLong);
    }
    let length = u32::try_from(bytes.len()).map_err(|_| StampError::FieldTooLong)?;
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

/// Ticks as whole milliseconds; a value that has a rest below a millisecond or does not fit 64 bits has no canonical form.
fn millis(ticks: Ticks) -> Result<u64, StampError> {
    let elapsed = ticks.elapsed();
    if !elapsed.subsec_nanos().is_multiple_of(1_000_000) {
        return Err(StampError::BadValue);
    }
    u64::try_from(elapsed.as_millis()).map_err(|_| StampError::BadValue)
}

/// The canonical bytes of a stamp: deterministic, so the same stamp always gives the same bytes. The signature
/// (`protected`) is not written.
///
/// # Errors
/// A field over the limit, a nonce that is not 16 bytes, or ticks that are not whole milliseconds: the bytes would not read back.
pub fn encode(stamp: &Stamp) -> Result<Vec<u8>, StampError> {
    let mut out = vec![VERSION];
    field(&mut out, stamp.caller().canonical().as_bytes())?;
    let acting = acting_code(stamp.acting());
    field(&mut out, &[acting])?;
    field(
        &mut out,
        stamp.seat().map_or("", CheckedName::as_str).as_bytes(),
    )?;
    field(
        &mut out,
        stamp
            .delegated()
            .map_or_else(String::new, Reference::canonical)
            .as_bytes(),
    )?;
    field(&mut out, stamp.principal().canonical().as_bytes())?;
    if stamp.origin_acting() == Acting::Run {
        return Err(StampError::BadOrigin);
    }
    field(&mut out, &[acting_code(stamp.origin_acting())])?;
    field(
        &mut out,
        stamp
            .origin_seat()
            .map_or("", CheckedName::as_str)
            .as_bytes(),
    )?;
    field(&mut out, stamp.audience().as_str().as_bytes())?;
    field(
        &mut out,
        stamp
            .home()
            .map_or_else(String::new, Reference::canonical)
            .as_bytes(),
    )?;
    field(&mut out, stamp.connection().as_bytes())?;
    field(&mut out, &stamp.peer().uid.to_be_bytes())?;
    field(&mut out, &stamp.peer().pid.to_be_bytes())?;
    field(&mut out, &millis(stamp.peer().started)?.to_be_bytes())?;
    field(&mut out, stamp.boot().as_str().as_bytes())?;
    field(&mut out, &millis(stamp.issued())?.to_be_bytes())?;
    field(&mut out, &millis(stamp.expiry())?.to_be_bytes())?;
    field(&mut out, &stamp.rights_epoch().to_be_bytes())?;
    field(&mut out, stamp.nonce())?;
    if stamp.nonce().len() != NONCE_LEN {
        return Err(StampError::BadNonce);
    }
    // appended after the nonce: an absent word is an empty field, an absent program is two empty fields
    field(
        &mut out,
        stamp.word().map_or("", CheckedName::as_str).as_bytes(),
    )?;
    let (package, version) = stamp.program().map_or_else(
        || (String::new(), String::new()),
        |program| {
            (
                program.package().as_str().to_owned(),
                program.version().to_string(),
            )
        },
    );
    field(&mut out, package.as_bytes())?;
    field(&mut out, version.as_bytes())?;
    Ok(out)
}
