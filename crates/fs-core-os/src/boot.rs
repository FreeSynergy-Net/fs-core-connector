//! The boot id and the boot-time counter: the OS part of the port `TicksSource`.
//!
//! Pattern: Strategy - one implementation per family. Linux and Android: the boot id from `/proc/sys/kernel/random/boot_id`
//! (trimmed, checked by `BootId`) and the ticks from `CLOCK_BOOTTIME`, which counts suspend (never `Instant`, never
//! `CLOCK_MONOTONIC`, never wall time). Any other family answers `None`, and every caller fails closed (a card).

use fs_kernel_types::{BootId, Ticks, TicksSource};

/// The boot-time counter of this machine.
#[derive(Clone, Copy, Debug, Default)]
pub struct BootClock;

impl TicksSource for BootClock {
    fn boot(&self) -> Option<BootId> {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            use fs_kernel_types::CheckedName as _;
            let text = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
            BootId::parse(text.trim()).ok()
        }
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        {
            None
        }
    }

    fn now(&self) -> Option<Ticks> {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            let at = rustix::time::clock_gettime(rustix::time::ClockId::Boottime);
            let secs = u64::try_from(at.tv_sec).ok()?;
            let nanos = u32::try_from(at.tv_nsec).ok()?;
            Some(Ticks::since_boot(std::time::Duration::new(secs, nanos)))
        }
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        {
            None
        }
    }
}
