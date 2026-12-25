//! The names only the contract needs, in one place; the generic ones (`CheckedName`, `KindName`, `CommandWord`,
//! `ModuleName`, `ProgramName`, `check_kebab`) live in `fs-core-value` and are imported from there.
//!
//! Two shapes, both Value Objects checked once and then read as written:
//!
//! * [`HostName`], [`ParticipantName`], [`SeatKind`] - the names a stamp carries (the profile name, `fs_core_value::ProfileName`, is imported from there). They implement
//!   `fs_core_value::CheckedName` and refuse with a `fs_core_value::ValueProblem`.
//! * [`DoorCode`] - the code a door refuses with. It wraps the `CodeWord` of `fs-core-command` (converting both ways) and refuses
//!   with `AnswerError::BadName`, where `FormatName` (the other name of a refusal) lives; the names of a command itself (`FrontendName`, `ParamName`, `WorkflowName`) are in `fs-core-command`.
//!
//! The kebab rule of a host and seat kind is the one function
//! `fs_core_value::check_kebab`.

mod kebab_types;
mod local;
mod participant;

pub use kebab_types::{HOST_NAME_MAX, HostName, SEAT_KIND_MAX, SeatKind};
pub use local::DoorCode;
pub use participant::{PARTICIPANT_NAME_MAX, ParticipantName};
