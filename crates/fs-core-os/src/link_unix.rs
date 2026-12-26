//! The Unix stream as a link: the first node-made `Duplex`.
//!
//! Pattern: Adapter - a connected `UnixStream` is a `Duplex`; its own descriptor is the `end` the peer part reads. Only this crate
//! can make the implementation (the trait is sealed), so no other crate can hand the connector a stream that lies about its end.

use std::os::fd::AsFd as _;
use std::os::unix::net::UnixStream;

use crate::handle::OsBorrowed;
use crate::parts::Duplex;
use crate::sealed::Sealed;

impl Sealed for UnixStream {}

impl Duplex for UnixStream {
    fn end(&self) -> OsBorrowed<'_> {
        self.as_fd()
    }
}
