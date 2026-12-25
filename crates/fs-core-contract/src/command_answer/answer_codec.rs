//! The canonical bytes of an answer, `fs-command-answer/1`.
//!
//! Layout: version byte, the domain tag as a field, the answer tag byte (0 record, 1 object, 2 window state, 3 refused),
//! then: 16 id bytes; or one state byte (0 opened, 1 raised, 2 closed, 3 reused); or a refusal: the code text as a
//! field, a presence byte for the detail, and the detail as a field (zero length when absent).
//!
//! Pattern: Builder and Parser, as for the command in `fs-core-command`.

use fs_core_command::{CommandError, FieldReader, write_field};

use super::{
    ANSWER_DOMAIN_TAG, AnswerError, CommandAnswer, MAX_DETAIL, Refusal, RefusalCode, VERSION,
    WindowState,
};

const CODE_MAX: usize = 63 + 7;

/// The canonical bytes of an answer.
///
/// # Errors
/// `DetailTooLong`: a detail over 1 KiB.
pub fn encode_answer(answer: &CommandAnswer) -> Result<Vec<u8>, AnswerError> {
    let mut out = vec![VERSION];
    write_field(
        &mut out,
        ANSWER_DOMAIN_TAG.as_bytes(),
        ANSWER_DOMAIN_TAG.len(),
    )?;
    match answer {
        CommandAnswer::Record(id) => {
            out.push(0);
            out.extend_from_slice(id.as_bytes());
        }
        CommandAnswer::Object(id) => {
            out.push(1);
            out.extend_from_slice(id.as_bytes());
        }
        CommandAnswer::WindowState(state) => {
            out.push(2);
            out.push(match state {
                WindowState::Opened => 0,
                WindowState::Raised => 1,
                WindowState::Closed => 2,
                WindowState::Reused => 3,
            });
        }
        CommandAnswer::Refused(refusal) => {
            out.push(3);
            write_field(&mut out, refusal.code.as_text().as_bytes(), CODE_MAX)?;
            let detail = refusal.detail.as_deref().unwrap_or("");
            out.push(u8::from(refusal.detail.is_some()));
            write_field(&mut out, detail.as_bytes(), MAX_DETAIL)
                .map_err(|_| AnswerError::DetailTooLong)?;
        }
    }
    Ok(out)
}

/// Read the canonical bytes of an answer.
///
/// # Errors
/// Wrong version or domain, truncation, an unknown tag or state, a bad code, a bad presence byte, a detail over 1 KiB, text
/// that is not UTF-8, trailing bytes.
pub fn decode_answer(bytes: &[u8]) -> Result<CommandAnswer, AnswerError> {
    let mut r = FieldReader::new(bytes);
    r.tag(VERSION, ANSWER_DOMAIN_TAG)?;
    let answer = match r.byte()? {
        0 => CommandAnswer::Record(r.object_id()?),
        1 => CommandAnswer::Object(r.object_id()?),
        2 => CommandAnswer::WindowState(match r.byte()? {
            0 => WindowState::Opened,
            1 => WindowState::Raised,
            2 => WindowState::Closed,
            3 => WindowState::Reused,
            _ => return Err(AnswerError::UnknownTag),
        }),
        3 => {
            let code = RefusalCode::parse(r.text(CODE_MAX)?)?;
            let present = r.byte()?;
            let detail = r.text(MAX_DETAIL).map_err(|e| match e {
                CommandError::FieldTooLong => AnswerError::DetailTooLong,
                other => AnswerError::Read(other),
            })?;
            let detail = match (present, detail.is_empty()) {
                (0, true) => None,
                (1, _) => Some(detail.to_owned()),
                _ => return Err(AnswerError::BadPresence),
            };
            CommandAnswer::Refused(Refusal { code, detail })
        }
        _ => return Err(AnswerError::UnknownTag),
    };
    r.finish()?;
    Ok(answer)
}
