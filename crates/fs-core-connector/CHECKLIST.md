# fs-core-connector: open cards

- [ ] Card (26.12.2026, A4 row 9101 K1): nothing makes a WRITE word ask `Verified::writes_allowed`, so the fail-closed rule after a silent rights epoch holds only if every write word checks it. Needs a host-kit row (a write with `writes_allowed` false is refused) or a separate write entry point of the handler; owner: host kit (C5) with this crate.
- [ ] Card (26.12.2026): a runtime adapter (the core is blocking `std::io`; the host kit decides the runtime), the socket-folder check at bind (`fs-core-os::check_private_dir`), and the old same-user pipe rows (`process_is_me`, `client_is_me`, `server_is_me`) once `fs-core-os` has them.
