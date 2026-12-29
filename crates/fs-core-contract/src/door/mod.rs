//! The value shapes of the door stamp: plain data, no crypto and no checks of the door.
//!
//! Pattern: Value Object - what the door says about a caller, in types. Signing, verifying and the canonical bytes
//! belong to the door and the contract crate.

mod acting;
mod actor;
mod peer;
mod program;
mod stamp;

pub use acting::{ACTING_WORDS, Acting};
pub use actor::ActorId;
pub use peer::{ConnectionId, PeerFacts};
pub use program::StampProgram;
pub use stamp::{Stamp, StampParts};
