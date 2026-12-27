//! The largest legal command, stamped, goes through the call layout and the frame; one byte more than the frame is refused by the
//! frame, and a client of another layout gets no reading (the host answers it with the one refusal).
//!
//! Pattern: Table of rows over the pure layout (no node, no fake).

use fs_core_command::MAX_COMMAND_BYTES;
use fs_core_connector::frame::{FrameError, MAX_FRAME, read_frame, write_frame};
use fs_core_connector::{Message, Signed};

/// The largest stamp the layout reads (4096 canonical bytes).
const MAX_STAMP_BYTES: usize = 4096;

fn stamped(body_len: usize) -> Message {
    Message {
        stamp: Some(Signed {
            bytes: vec![7; MAX_STAMP_BYTES],
            signature: [3; 64],
        }),
        body: vec![5; body_len],
    }
}

#[test]
fn the_largest_legal_command_with_the_largest_stamp_fits_the_layout_and_the_frame() {
    let message = stamped(MAX_COMMAND_BYTES);
    let bytes = message.to_bytes();
    assert!(bytes.len() <= MAX_FRAME);
    let mut wire = Vec::new();
    write_frame(&mut wire, &bytes).unwrap();
    let read = read_frame(&mut std::io::Cursor::new(wire)).unwrap();
    let back = Message::from_bytes(&read).unwrap();
    assert_eq!(back.body.len(), MAX_COMMAND_BYTES);
    assert_eq!(back.stamp.unwrap().bytes.len(), MAX_STAMP_BYTES);
}

#[test]
fn a_call_over_the_frame_is_refused_by_the_frame_before_anything_is_sent() {
    let too_big = stamped(MAX_FRAME).to_bytes();
    assert!(matches!(
        write_frame(&mut Vec::new(), &too_big),
        Err(FrameError::TooLong)
    ));
}

#[test]
fn a_stamp_over_the_layout_limit_and_another_layout_are_not_read() {
    let mut over = stamped(0);
    over.stamp.as_mut().unwrap().bytes = vec![7; MAX_STAMP_BYTES + 1];
    assert!(Message::from_bytes(&over.to_bytes()).is_none());
    assert!(
        Message::from_bytes(&[2, 0, 0]).is_none(),
        "a client of another layout"
    );
}
