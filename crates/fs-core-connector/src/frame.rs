//! Strict frames: four bytes big-endian length, then that many bytes.
//!
//! Pattern: Value Object (a frame is its bytes). The limit is checked before the buffer is made, so a peer cannot make the host
//! allocate by lying about a length.

use std::io::{self, Read, Write};

/// The most bytes one frame may carry (1 MiB).
pub const MAX_FRAME: usize = 1 << 20;

/// Why a frame was not read or written.
#[derive(Debug)]
#[non_exhaustive]
pub enum FrameError {
    /// The length is over the limit (nothing was allocated).
    TooLong,
    /// The stream ended inside a frame.
    Truncated,
    /// The stream ended cleanly between two frames.
    Closed,
    /// Another I/O error.
    Io(io::Error),
}

/// Writes one frame.
///
/// # Errors
/// [`FrameError::TooLong`] over [`MAX_FRAME`], [`FrameError::Io`] on a write error.
pub fn write_frame(out: &mut impl Write, bytes: &[u8]) -> Result<(), FrameError> {
    if bytes.len() > MAX_FRAME {
        return Err(FrameError::TooLong);
    }
    let length = u32::try_from(bytes.len()).map_err(|_| FrameError::TooLong)?;
    out.write_all(&length.to_be_bytes())
        .and_then(|()| out.write_all(bytes))
        .and_then(|()| out.flush())
        .map_err(FrameError::Io)
}

/// Reads one frame.
///
/// # Errors
/// [`FrameError::Closed`] when the stream ended before the first byte, [`FrameError::Truncated`] inside a frame,
/// [`FrameError::TooLong`] for a length over the limit (nothing is allocated for it).
pub fn read_frame(input: &mut impl Read) -> Result<Vec<u8>, FrameError> {
    let mut head = [0_u8; 4];
    let mut got = 0;
    while got < head.len() {
        match input.read(&mut head[got..]) {
            Ok(0) if got == 0 => return Err(FrameError::Closed),
            Ok(0) => return Err(FrameError::Truncated),
            Ok(n) => got += n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(FrameError::Io(error)),
        }
    }
    let length = usize::try_from(u32::from_be_bytes(head)).map_err(|_| FrameError::TooLong)?;
    if length > MAX_FRAME {
        return Err(FrameError::TooLong);
    }
    let mut bytes = vec![0_u8; length];
    input.read_exact(&mut bytes).map_err(|error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            FrameError::Truncated
        } else {
            FrameError::Io(error)
        }
    })?;
    Ok(bytes)
}
