//! `BootId` and `Ticks`: the boot-time facts a stamp and the host clock count on.
//!
//! Pattern: Value Object - `BootId` is one clean line that names a boot; `Ticks` is the time since that boot (suspend
//! included), which never goes back inside one boot and does not depend on the wall clock. Neither reads the machine:
//! the host that owns the counter does.

use std::time::Duration;

use fs_core_value::{CheckedName, ValueProblem};

/// The longest boot id, in characters.
pub const BOOT_ID_MAX: usize = 64;

/// Pattern: Value Object - the id of one boot: 1 to [`BOOT_ID_MAX`] characters of `[0-9a-zA-Z-]`. A stamp carries it, so
/// it dies at a reboot. Case counts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BootId(String);

impl CheckedName for BootId {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        if text.len() > BOOT_ID_MAX {
            return Err(ValueProblem::TooLong);
        }
        if !text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(ValueProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for BootId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object - the time since boot, suspend included. Boot time, not wall time: compare two `Ticks` only
/// under one [`BootId`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticks(Duration);

impl Ticks {
    /// The ticks of a time since boot.
    #[must_use]
    pub const fn since_boot(elapsed: Duration) -> Self {
        Self(elapsed)
    }

    /// The time since boot.
    #[must_use]
    pub const fn elapsed(self) -> Duration {
        self.0
    }

    /// These ticks moved on by `by`; `None` when the number does not fit.
    #[must_use]
    pub fn checked_add(self, by: Duration) -> Option<Self> {
        self.0.checked_add(by).map(Self)
    }
}

/// The boot-time counter a part counts its deadlines on, and the id of the boot it belongs to (on Linux `CLOCK_BOOTTIME`,
/// which counts suspend; never an `Instant`, never wall time). The layer that knows the machine implements it; tests hand
/// in a fake. A family without such a counter answers `None`, and every caller then fails closed.
pub trait TicksSource: Send + Sync {
    /// The id of the boot; `None` when this family has no such counter.
    fn boot(&self) -> Option<BootId>;

    /// The time since that boot; `None` as above.
    fn now(&self) -> Option<Ticks>;
}
