# fs-core-connector: open cards of the repo

Each crate keeps its own CHECKLIST.md; this file holds the cards that belong to the repo as a whole.

- [ ] Card (26.12.2026): the stamp VALUE types (`Stamp`, `Acting`, `ActorId`, `BootId`, `Ticks`, `TicksSource`, `PeerFacts`, `ConnectionId`) are IN `fs-kernel-types` (C6 head c8f7ee2f, unreleased); the dependency on `fs-kernel-types` in the contract, os and connector crates is re-pointed in ONE change when that release is in the index.
- [ ] Card (26.12.2026): Windows transport (named pipes) and the Windows rules of `fs-core-os` (every Unix-only item is gated; a Windows run has not been proven yet).
- [ ] Card (26.12.2026, A4 row 9101 K1): every write word checks `Verified::writes_allowed`: the registry dispatch (C5) declares words read or write.
- [ ] Card (26.12.2026): a runtime adapter (the core is blocking `std::io`; the module host decides the runtime), the socket-folder check at bind (`fs-core-os::check_private_dir`), and the old same-user pipe rows (`process_is_me`, `client_is_me`, `server_is_me`).
