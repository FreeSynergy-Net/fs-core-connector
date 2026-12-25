//! Shared helpers of the round-trip tests: build a message, write it to bytes, read it back.

use capnp::message::{Builder, HeapAllocator, Reader, ReaderOptions};
use capnp::serialize::{self, OwnedSegments};

/// A fresh message to build into.
pub fn new_message() -> Builder<HeapAllocator> {
    Builder::new_default()
}

/// Write the message to its wire bytes and read it back, as a receiver would.
pub fn over_the_wire(message: &Builder<HeapAllocator>) -> Reader<OwnedSegments> {
    let mut bytes = Vec::new();
    serialize::write_message(&mut bytes, message).expect("write the message");
    serialize::read_message(&mut &bytes[..], ReaderOptions::new()).expect("read the message")
}
