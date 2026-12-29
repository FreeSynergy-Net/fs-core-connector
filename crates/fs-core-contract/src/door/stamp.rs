//! `Stamp`: what the door says about the caller of one connection.
//!
//! Pattern: Value Object - plain data. No signing, no checking, no canonical bytes: the door signs and checks, and the
//! canonical encoding belongs to the contract crate. `protected` holds the signature bytes and is opaque here.

use crate::names::{HostName, ParticipantName};
use crate::{Acting, ConnectionId, PeerFacts};
use fs_core_time::{BootId, Ticks};
use fs_core_value::{CommandWord, ProgramName, Reference};

/// The parts of a [`Stamp`], as a decoder or the door has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StampParts {
    /// The actor, by its reference: the stamp carries the id only, not the kind or a frozen copy.
    pub caller: Reference,
    /// In which way the caller acts.
    pub acting: Acting,
    /// The seat, when the caller holds one.
    pub seat: Option<ParticipantName>,
    /// The person this stamp acts for (the intersection of both rights counts), when delegated.
    pub delegated: Option<Reference>,
    /// The principal: the person who gave the order or is accountable for it. For a person acting alone it is the caller;
    /// when `delegated` is set it equals it. The door sets it from its own records, never from the call.
    pub principal: Reference,
    /// The kind of the actor that started the chain this stamp belongs to. For a stamp that is not a run it is the own `acting`;
    /// a run copies it from its parent, so a chain keeps the kind of its first actor. It is never `Run`. The door sets it from the
    /// seat, never from a call.
    pub origin_acting: Acting,
    /// The seat of that actor, when it held one (the own `seat` of a stamp that is not a run; a run copies it from its parent).
    pub origin_seat: Option<ParticipantName>,
    /// The one host the stamp is for.
    pub audience: HostName,
    /// The home of the caller, when it has one.
    pub home: Option<Reference>,
    /// The peer facts of the connection.
    pub peer: PeerFacts,
    /// The connection it is bound to.
    pub connection: ConnectionId,
    /// The boot it belongs to.
    pub boot: BootId,
    /// When it was issued, in boot ticks.
    pub issued: Ticks,
    /// When it ends, in boot ticks.
    pub expiry: Ticks,
    /// The rights epoch it was issued under.
    pub rights_epoch: u64,
    /// The nonce.
    pub nonce: Vec<u8>,
    /// The one command word this stamp was minted for, when it is minted for one: a stamp of a read word does not replay on a write
    /// command. The door sets it from the command it checked, never from a client value; the host refuses a command whose word differs.
    pub word: Option<CommandWord>,
    /// The program that asked, when the door knows it: made by the door from its own measurement of the image against the installed
    /// catalog, never a value the client sends. The version of the installed package joins it when this crate is on the core line
    /// that has `Version`.
    pub program: Option<ProgramName>,
    /// The signature bytes (Ed25519); opaque here.
    pub protected: Vec<u8>,
}

/// The stamp of one connection. Read it with the accessors; make it with [`Stamp::from_parts`].
///
/// A `Stamp` is plain unchecked data: a value of this type proves nothing about a caller. Only the door client's `Verified`
/// may be trusted, and a host API takes that, never a bare `Stamp`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Stamp {
    parts: StampParts,
}

impl Stamp {
    /// The stamp of these parts. Nothing is signed or checked here.
    #[must_use]
    pub const fn from_parts(parts: StampParts) -> Self {
        Self { parts }
    }

    /// The parts back, to encode them.
    #[must_use]
    pub const fn parts(&self) -> &StampParts {
        &self.parts
    }

    /// The actor, by its reference: the stamp carries the id only, not the kind or a frozen copy.
    #[must_use]
    pub const fn caller(&self) -> &Reference {
        &self.parts.caller
    }

    /// In which way the caller acts; whether it is an AI is read from here.
    #[must_use]
    pub const fn acting(&self) -> Acting {
        self.parts.acting
    }

    /// The seat, when the caller holds one.
    #[must_use]
    pub const fn seat(&self) -> Option<&ParticipantName> {
        self.parts.seat.as_ref()
    }

    /// The person this stamp acts for, when delegated.
    #[must_use]
    pub const fn delegated(&self) -> Option<&Reference> {
        self.parts.delegated.as_ref()
    }

    /// The principal: the person who gave the order or is accountable for it, by reference (the id only, like the caller). It is
    /// always a person: a door never mints a stamp whose principal is an AI, a machine, a run or a group.
    #[must_use]
    pub const fn principal(&self) -> &Reference {
        &self.parts.principal
    }

    /// The kind of the actor that started the chain (see [`StampParts::origin_acting`]). The AI mark and the AI ceiling read THIS,
    /// never [`Stamp::acting`], which says only `Run` for a run.
    #[must_use]
    pub const fn origin_acting(&self) -> Acting {
        self.parts.origin_acting
    }

    /// The seat of the actor that started the chain, when it held one.
    #[must_use]
    pub const fn origin_seat(&self) -> Option<&ParticipantName> {
        self.parts.origin_seat.as_ref()
    }

    /// The one host the stamp is for.
    #[must_use]
    pub const fn audience(&self) -> &HostName {
        &self.parts.audience
    }

    /// The home of the caller, when it has one.
    #[must_use]
    pub const fn home(&self) -> Option<&Reference> {
        self.parts.home.as_ref()
    }

    /// The peer facts of the connection.
    #[must_use]
    pub const fn peer(&self) -> &PeerFacts {
        &self.parts.peer
    }

    /// The connection it is bound to.
    #[must_use]
    pub const fn connection(&self) -> ConnectionId {
        self.parts.connection
    }

    /// The boot it belongs to.
    #[must_use]
    pub const fn boot(&self) -> &BootId {
        &self.parts.boot
    }

    /// When it was issued.
    #[must_use]
    pub const fn issued(&self) -> Ticks {
        self.parts.issued
    }

    /// When it ends.
    #[must_use]
    pub const fn expiry(&self) -> Ticks {
        self.parts.expiry
    }

    /// The rights epoch it was issued under.
    #[must_use]
    pub const fn rights_epoch(&self) -> u64 {
        self.parts.rights_epoch
    }

    /// The nonce.
    #[must_use]
    pub fn nonce(&self) -> &[u8] {
        &self.parts.nonce
    }

    /// The one command word the stamp was minted for, when it is minted for one.
    #[must_use]
    pub const fn word(&self) -> Option<&CommandWord> {
        self.parts.word.as_ref()
    }

    /// The program that asked, when the door knows it.
    #[must_use]
    pub const fn program(&self) -> Option<&ProgramName> {
        self.parts.program.as_ref()
    }

    /// The signature bytes, opaque here.
    #[must_use]
    pub fn protected(&self) -> &[u8] {
        &self.parts.protected
    }
}
