//! The core contract: the few shapes every program needs, as Cap'n Proto schemas with committed generated Rust.
//!
//! * [`module_capnp`] - the eight module words (`Module`), their options and answer
//! * [`records_capnp`] - the records answer: `RecordView` (with its `kind`), `Page`, `Value`, `WriteResult`
//! * [`change_capnp`] - who changed what: `ChangeRef`, `Origin`, `StepRef`, `Conflict`, `ChangeSink`
//! * [`stamp_capnp`] - the door stamp as a schema (the door signs and checks it; no crypto here)
//! * [`canonical`] - the one encoder and decoder of the stamp bytes `fs-door-stamp/1`
//! * [`WindowState`] - what a start answers about its window, converted to and from the generic output of the answer of a call
//!   at its edge (the answer itself, `fs-command-answer/1`, and the command are in `fs-core-command`)
//! * [`names`] - the names only the contract needs (the generic values and names are in `fs-core-value`); [`Stamp`], [`Acting`],
//!   [`BootId`], [`Ticks`], [`TicksSource`] - the value shapes of the door stamp (plain unchecked data)
//! * [`instance_capnp`] - the single-instance socket of a program window
//! * [`common_capnp`] - ids, times, cursors, problems, byte capabilities, conditions
//!
//! The wire carries names as text. Checked name types are the caller's job; a later head adds typed accessors.
//!
//! * [`Word`], [`encode_call`], [`split_call`], [`encode_answer`], [`split_answer`] - the call framing of the eight words
//!
//! Hand-written: [`LEVEL`] (the protocol level `hello` answers), [`WORDS`] (the eight words as data) and
//! [`REFUSED_OLD_OPTIONS`] (the options of the old contract that are refused as data).
//!
//! Pattern: Remote Proxy - the host talks to a module through the `Module` capability as to an object;
//! Value Object - every struct is plain data.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod boot;
pub mod canonical;
mod door;
mod level;
pub mod names;
mod refused;
mod window_state;
mod wire;
mod words;

pub use boot::{BOOT_ID_MAX, BootId, Ticks, TicksSource};
pub use door::{ACTING_WORDS, Acting, ActorId, ConnectionId, PeerFacts, Stamp, StampParts};
pub use level::LEVEL;
pub use refused::{REFUSED_OLD_OPTIONS, RefusedOption};
pub use window_state::WindowState;
pub use wire::{
    Access, Answer, AnswerRef, WireError, Word, encode_answer, encode_call, split_answer,
    split_call,
};
pub use words::{WORDS, WordInfo};

/// The folder of the schema files, for a crate whose schemas import `common.capnp` and the others: pass it as an import
/// path to the schema compiler. It lies inside the crate, so it is also right in the unpacked package and in a path
/// dependency (`CARGO_MANIFEST_DIR` is the crate folder in both).
pub const SCHEMA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/schema");

#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
pub mod common_capnp;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
pub mod records_capnp;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
pub mod change_capnp;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
pub mod module_capnp;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
pub mod stamp_capnp;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
pub mod instance_capnp;
