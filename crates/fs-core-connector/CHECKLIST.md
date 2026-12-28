# fs-core-connector: open cards

- [ ] Card (26.12.2026): nothing makes a WRITE word ask `Verified::writes_allowed`, so the fail-closed rule after a silent rights epoch holds only if every write word checks it: a dispatch that declares each word read or write checks it once (see the repo CHECKLIST).
- [ ] Card (26.12.2026): a runtime adapter (the core is blocking `std::io`; the host kit decides the runtime), the socket-folder check at bind (`fs-core-os::check_private_dir`), and the old same-user pipe rows (`process_is_me`, `client_is_me`, `server_is_me`) once `fs-core-os` has them.
- [ ] Windows: `in_process()` is Unix only; the pair over named pipes comes with the Windows transport (card above).
- [ ] (A3 card, row 11825) `tests/../fs-core-os/src/test_root_state.rs`: the row "a root-owned folder below the anchor" takes the first sub-folder; on a host where another user owns it the row fails. Pick a sub-folder the floor accepts.
