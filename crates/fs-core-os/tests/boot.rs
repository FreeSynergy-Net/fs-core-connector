//! The boot id and the boot-time counter of this machine.
//!
//! Pattern: Contract test - the port `TicksSource` as the OS part answers it.

#![cfg(any(target_os = "linux", target_os = "android"))]

use fs_core_contract::TicksSource as _;
use fs_core_os::BootClock;

#[test]
fn the_boot_id_is_a_checked_name_and_stays_the_same() {
    let first = BootClock.boot().expect("a boot id");
    assert_eq!(BootClock.boot(), Some(first));
}

#[test]
fn the_ticks_never_go_back() {
    let a = BootClock.now().expect("ticks");
    let b = BootClock.now().expect("ticks");
    assert!(b >= a);
    assert!(a.elapsed().as_nanos() > 0);
}
