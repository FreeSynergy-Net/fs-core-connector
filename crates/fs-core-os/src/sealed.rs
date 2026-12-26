//! The seal of the security parts.
//!
//! Pattern: Sealed trait - `Sealed` is public in a PRIVATE module, so no crate outside `fs-core-os` can name it and therefore none
//! can implement a part that has it as supertrait. Only the node types of this crate (and the dev-only fake) do. This is what stops a
//! caller from handing the door an invented peer, path, program, key, clock or elevation.

/// Implemented by the node types of this crate only.
pub trait Sealed {}
