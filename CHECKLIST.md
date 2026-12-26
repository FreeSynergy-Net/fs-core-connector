# fs-core-connector: open cards of the repo

Each crate keeps its own CHECKLIST.md; this file holds the cards that belong to the repo as a whole.

- [ ] Card (26.12.2026): `fs-core-value`, `fs-core-command` and `fs-core-time` (with `BootId`, `Ticks`, `TicksSource`) are not published yet; until it is, the workspace builds them through a local `--config` aid (a `[patch.freesynergy]` file kept outside the repo), and `Cargo.lock` holds them without a registry source. Rebuild the lock against the registry after the first publish.
- [ ] Card (26.12.2026): Windows transport (named pipes) and the Windows rules of `fs-core-os` (every Unix-only item is gated; a Windows run has not been proven yet).
- [ ] Card (26.12.2026): every write word checks `Verified::writes_allowed` (a write while writes are stopped is refused, a read passes): the registry dispatch declares each word read or write, and the check is made once in its dispatch.
- [ ] Card (26.12.2026): a runtime adapter (the core is blocking `std::io`; the module host decides the runtime), the socket-folder check at bind (`fs-core-os::open_private_dir`), and the old same-user pipe rows (`process_is_me`, `client_is_me`, `server_is_me`).
- [ ] Card (26.12.2026): a row in the host base that every production handler is `Handler<fs_core_door_client::Verified>` and that the test checker of this crate never reaches a host binary.
- [ ] Card (26.12.2026): `serve` is public; make it crate-private or door-only, so a handler is only ever reached through the door client's checker.
- [ ] Card (26.12.2026): the peer facts are read in two steps (pid, then start time and owner); read them from one handle so a reused pid cannot pass (F6).
- [ ] Card (26.12.2026): no rate bound per peer on accept; add one with the door's rate bound.
- [ ] Card (26.12.2026): commit Cargo.lock after fs-core-value (and fs-core-command, fs-core-code) are published in the index; today a local patch file builds them.
- [ ] Card (27.12.2026): Windows half of the trusted path (`check_trusted_path`, `trust_system_tool`, `check_module_folder`, `open_in_folder`): every part answers a coded refusal on a family without the fact, so a caller fails closed; the Windows walk (no reparse point, owner, ACL) needs its own rows on the Windows runner.
- [ ] Card (27.12.2026): the runner of an elevated program executes the kept handle (`fexecve` / `execveat`) where the family has it, for a call made by the process that holds it; `proc_path` is never handed to a child (`sudo`). Row on the real run path (the package helper).
- [ ] Card (27.12.2026): the package that installs packaged modules puts them below `PACKAGED_MODULES`; agree the subfolder with the module host and the package builder before the first rpm.
