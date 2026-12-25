//! The protocol level of the module words.
//!
//! Pattern: Value Object - one plain number.

/// The level of the `Module` contract that `hello` answers, a plain number, never a name like `_v2`.
///
/// Levels are cumulative: a higher level only appends words and fields. A change that breaks is not a new level (it
/// raises the minimum of the crate). A caller refuses a level it does not know, visibly.
pub const LEVEL: u32 = 1;
