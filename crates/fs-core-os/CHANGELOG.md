# Changelog

## 0.1.0 (not released)

- (written with AI help, Claude Sonnet 5.5) First head: `BootClock` (boot id and `CLOCK_BOOTTIME` ticks, the port `TicksSource`), `peer_facts` and `same_user` (the peer of a Unix socket, read once, with the start of its process; refusals for a gone, an unlookable and an unnamed peer), `check_private_dir` (a private folder of this user, 0700, no link followed). Ported with thought from fs-kernel-os (link/peer), fs-kernel-trusted-path and fs-kernel-host-clock; nothing of the frozen kernel is a dependency.
