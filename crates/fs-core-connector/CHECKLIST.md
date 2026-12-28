# fs-core-connector: open cards

- [ ] Card (26.12.2026): nothing makes a WRITE word ask `Verified::writes_allowed`, so the fail-closed rule after a silent rights epoch holds only if every write word checks it: a dispatch that declares each word read or write checks it once (see the repo CHECKLIST).
- [ ] Card (26.12.2026): a runtime adapter (the core is blocking `std::io`; the host kit decides the runtime), the socket-folder check at bind (`check_private_dir` of `fs-os-unix-peer`), and the old same-user pipe rows (`process_is_me`, `client_is_me`, `server_is_me`) once `fs-os-unix-peer` has them.
- [ ] Windows: `in_process()` is Unix only; the pair over named pipes comes with the Windows transport (card above).
