//! `ActorId`: who acts, a person or a seat, never a bare name.
//!
//! Pattern: Value Object over a closed set - the two kinds of actor cannot be mistaken for one another. Only the shape
//! is here; who may build one, and which seat kinds exist, is the door's rule.

use crate::names::{ParticipantName, SeatKind};
use fs_core_value::PersonRef;

/// The actor of a step: a person, or a seat (an AI or a bot). A seat named like a person is not that person, and the
/// other way round.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ActorId {
    /// A person, by their person reference.
    Person(PersonRef),
    /// A seat: its participant name and its kind.
    #[non_exhaustive]
    Seat {
        /// The participant name.
        name: ParticipantName,
        /// The kind of the seat.
        kind: SeatKind,
    },
}

impl ActorId {
    /// A seat actor.
    #[must_use]
    pub const fn seat(name: ParticipantName, kind: SeatKind) -> Self {
        Self::Seat { name, kind }
    }
}
