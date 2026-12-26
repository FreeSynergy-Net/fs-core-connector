# fs-core-os

The few OS facts layer 0 of FreeSynergy needs, each read once and carried as a value (written with AI help, Claude Sonnet 5.5):

1. the boot id and the boot-time counter (`BootClock`, the port `TicksSource` of `fs-core-time`, answered by its one method `read` from one consistent look; Linux and Android, `CLOCK_BOOTTIME`, counts suspend; other families answer none and every caller fails closed);
2. the facts of the peer on a Unix socket (`peer_facts`: user id and process id from `SO_PEERCRED`, read once, and the start of that process; a gone, unlookable or unnamed peer is refused) and the same-user rule (`same_user`);
3. the check of a private folder (`check_private_dir`: a folder, this user's, mode 0700, opened without following a link).

Later parts: trusted paths, the standard folders, the no-follow handle for files. No wire code, no process, no wall clock.

Licence: MIT OR Apache-2.0.
