//! The connector of the core: it carries one call between two processes and lets a handler see it only after its stamp was checked.
//!
//! * [`frame`]: strict length-prefixed frames with a limit that is checked BEFORE anything is allocated; a short or over-long frame is
//!   refused, never read leniently.
//! * [`Hello`]: the first frame of every accepted connection, from the host to the client: the random 128-bit id of THIS connection,
//!   made by the host. The client takes it to the door to get a stamp bound to it.
//! * [`accept`]: measures the peer ONCE (`fs-core-os`), refuses another user, and makes the connection id.
//! * [`serve`]: reads messages, asks the [`Checker`] (the door client) to check the stamp of EACH one, and calls the [`Handler`] only
//!   with the checker's own `Verified`, never with a bare stamp. Every refusal is the same bytes on the wire; the reason goes only to
//!   the [`Audit`] of the host.
//! * [`Client`]: reads the hello and sends calls.
//! * [`in_process`]: one connection with both ends in this process; it runs the same [`accept`] and [`serve`], no shortcut.
//!
//! Unix first: `accept` and the peer lookup need Unix sockets; frames, hello, messages, the serve loop and the client are generic over
//! `std::io` and build everywhere. The Windows transport (named pipes) is a card.
//!
//! Pattern: Facade over Template Method (one serve loop, the host plugs in the handler and the audit). Deviation: none.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod accept;
mod check;
mod client;
pub mod frame;
mod hello;
#[cfg(unix)]
mod in_process;
mod message;
mod serve;

#[cfg(fs_core_os_fake)]
pub use accept::accept_with_node;
pub use accept::{AcceptRefused, accept};
pub use check::{Accepted, Checker, ConnectionFacts, Signed};
pub use client::{CallError, Client};
pub use hello::Hello;
#[cfg(unix)]
pub use in_process::{HostEnd, InProcessRefused, in_process};
pub use message::{Message, REFUSED_REPLY};
pub use serve::{Answer, Audit, Handler, serve};
