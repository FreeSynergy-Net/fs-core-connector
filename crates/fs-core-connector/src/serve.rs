//! The serve loop of one connection.
//!
//! Pattern: Template Method (the loop is fixed, the host plugs in the [`Handler`] and the [`Audit`]). The handler gets a call only as a
//! `Verified` that the [`Checker`] made for THIS message on THIS connection; a bare stamp cannot reach it.

use std::io::{Read, Write};

use crate::frame::{FrameError, MAX_FRAME, read_frame, write_frame};
use crate::{Accepted, Checker, ConnectionFacts, Hello, Message, REFUSED_REPLY};

/// What the host does with a call whose stamp held. It sees the stamp only as [`Verified`].
///
/// A handler that asks for a bare stamp is not a handler (the rule of the door: every host entry point takes `Verified`):
///
/// ```compile_fail
/// use fs_core_connector::Handler;
/// use fs_kernel_types::Stamp;
/// struct Bare;
/// impl Handler for Bare {
///     fn handle(&self, _call: &Stamp, _body: &[u8]) -> Vec<u8> { Vec::new() }
/// }
/// ```
///
/// and nobody outside the door client can make a `Verified` to hand in:
///
/// ```compile_fail
/// fn forge(stamp: fs_kernel_types::Stamp) -> fs_core_door_client::Verified {
///     fs_core_door_client::Verified { stamp, writes: true }
/// }
/// ```
pub trait Handler<V> {
    /// Answers one call.
    fn handle(&self, call: &V, body: &[u8]) -> Answer;
}

/// What a handler says: a body, or a refusal with a code that only the host's audit sees.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The body of the answer.
    Body(Vec<u8>),
    /// The call was declined (an unknown word, a write while writes are stopped, ...): the caller gets the one refusal, the audit the code.
    Refused(&'static str),
}

/// The reason the serve loop itself gives when a frame is not the layout of a call.
#[derive(Clone, Copy, Debug)]
struct Unreadable;

/// The host's own audit line: where the reason of a refusal goes. The caller never sees it.
pub trait Audit {
    /// A message was refused for this reason.
    fn refused(&self, facts: &ConnectionFacts, reason: &dyn std::fmt::Debug);

    /// The handler declined a call with this code (the caller got the one refusal).
    fn declined(&self, facts: &ConnectionFacts, code: &str);

    /// The connection was dropped because its framing broke.
    fn dropped(&self, facts: &ConnectionFacts, why: &FrameError);
}

/// Serves one connection until the peer closes it: says hello, then answers every call. A refusal is always [`REFUSED_REPLY`].
///
/// # Errors
/// The [`FrameError`] that ended the connection (a clean close is `Ok`).
pub fn serve<S: Read + Write, C: Checker>(
    stream: &mut S,
    accepted: &Accepted,
    checker: &C,
    handler: &dyn Handler<C::Verified>,
    audit: &dyn Audit,
) -> Result<(), FrameError> {
    let facts = &accepted.facts;
    write_frame(stream, &Hello(facts.connection).to_bytes())?;
    loop {
        let frame = match read_frame(stream) {
            Ok(frame) => frame,
            Err(FrameError::Closed) => return Ok(()),
            Err(error) => {
                audit.dropped(facts, &error);
                return Err(error);
            }
        };
        let reply = match Message::from_bytes(&frame) {
            None => {
                audit.refused(facts, &Unreadable);
                REFUSED_REPLY.to_vec()
            }
            Some(message) => match checker.check(facts, message.stamp.as_ref()) {
                Err(reason) => {
                    audit.refused(facts, &reason);
                    REFUSED_REPLY.to_vec()
                }
                Ok(verified) => match handler.handle(&verified, &message.body) {
                    Answer::Refused(code) => {
                        audit.declined(facts, code);
                        REFUSED_REPLY.to_vec()
                    }
                    // The status byte takes one place of the frame: a longer answer is the one refusal, never a dropped connection.
                    Answer::Body(body) if body.len() >= MAX_FRAME => {
                        audit.declined(facts, "answer-too-long");
                        REFUSED_REPLY.to_vec()
                    }
                    Answer::Body(body) => [&[0][..], &body].concat(),
                },
            },
        };
        write_frame(stream, &reply)?;
    }
}
