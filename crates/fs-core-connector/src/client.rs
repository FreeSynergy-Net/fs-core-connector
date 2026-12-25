//! The client side: read the hello, send calls, read the reply.
//!
//! Pattern: Proxy (a call over the stream looks like a call). Deviation: none.

use std::io::{Read, Write};

use fs_core_contract::ConnectionId;

use crate::frame::{FrameError, read_frame, write_frame};
use crate::{Hello, Message, Signed};

/// Why a call did not give an answer.
#[derive(Debug)]
#[non_exhaustive]
pub enum CallError {
    /// The framing broke.
    Frame(FrameError),
    /// The first frame was not a hello.
    BadHello,
    /// The reply is not a status byte and a body.
    BadReply,
    /// The host refused the call (the one refusal, whatever the cause).
    Refused,
}

/// A connection to a host, after its hello.
pub struct Client<S: Read + Write> {
    stream: S,
    connection: ConnectionId,
}

impl<S: Read + Write> Client<S> {
    /// Reads the hello of the host: the id of this connection.
    ///
    /// # Errors
    /// [`CallError`] when there is no hello.
    pub fn connect(mut stream: S) -> Result<Self, CallError> {
        let frame = read_frame(&mut stream).map_err(CallError::Frame)?;
        let Hello(connection) = Hello::from_bytes(&frame).ok_or(CallError::BadHello)?;
        Ok(Self { stream, connection })
    }

    /// The id of this connection, to take to the door for a stamp bound to it.
    #[must_use]
    pub const fn connection(&self) -> ConnectionId {
        self.connection
    }

    /// Sends one call and reads the reply.
    ///
    /// # Errors
    /// [`CallError`]; a refusal is [`CallError::Refused`].
    pub fn call(&mut self, stamp: Option<Signed>, body: Vec<u8>) -> Result<Vec<u8>, CallError> {
        write_frame(&mut self.stream, &Message { stamp, body }.to_bytes())
            .map_err(CallError::Frame)?;
        let reply = read_frame(&mut self.stream).map_err(CallError::Frame)?;
        match reply.split_first() {
            Some((0, body)) => Ok(body.to_vec()),
            Some((1, [])) => Err(CallError::Refused),
            _ => Err(CallError::BadReply),
        }
    }
}
