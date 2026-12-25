//! The names only the contract needs, in one place; the generic ones (`CheckedName`, `KindName`, `CommandWord`,
//! `ModuleName`, `ProgramName`, `check_kebab`) live in `fs-core-value` and are imported from there.
//!
//! Two shapes, both Value Objects checked once and then read as written:
//!
//! * [`ProfileName`], [`HostName`], [`ParticipantName`], [`SeatKind`] - the names a stamp carries. They implement
//!   `fs_core_value::CheckedName` and refuse with a `fs_core_value::ValueProblem`.
//! * [`FormatName`], [`DoorCode`] - the names of the refusals of an answer. They refuse with `AnswerError::BadName` of
//!   `fs-core-command`; the names of a command itself (`FrontendName`, `ParamName`, `WorkflowName`) are in `fs-core-command`.
//!
//! The kebab rule of a profile, host, seat kind and format is the one function
//! `fs_core_value::check_kebab`.

mod kebab_types;
mod local;
mod participant;

pub use kebab_types::{
    HOST_NAME_MAX, HostName, PROFILE_NAME_MAX, ProfileName, SEAT_KIND_MAX, SeatKind,
};
pub use local::{DoorCode, FormatName};
pub use participant::{PARTICIPANT_NAME_MAX, ParticipantName};
