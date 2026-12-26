# Checklist of fs-core-os

- [ ] 26.12. `BootClock::read` on a non-Linux family answers `None` (fails closed); a row with a reboot between the two boot id looks cannot be run on a real machine, the fake of `fs-core-time` row BT-5 proves the pairing.
- [ ] 26.12. Process proofs (`process_is_me`, `client_is_me`, `server_is_me` of fs-kernel-trusted-path): NOT ported on purpose: the four cases need `peer_facts` + `same_user` only (door and connector); the module host's "server is my child or runs my service file" (pidfd and program image) is a card of the module host. Trusted paths are DONE (`check_trusted_path`).
- [ ] 26.12. Standard folders (`FolderKind`, `StandardFolders`, the separator) and the checked absolute place (`Anchor`, `PlaceRefusal`): ask whether the place type lives in `fs-kernel-types`.
- [ ] 26.12. The no-follow handle rule for files (open once with the link not followed, judge by fstat on the handle: owner, hard links, permission bits).
- [ ] 26.12. Windows and macOS: the boot counter and the peer facts answer none or a refusal today (fail closed); the real sources are a card.
- [ ] 26.12. THREATS entry of this part before its first release and before its first consumer switches (plan 5, item 10).
- [ ] 26.12. K1 (trusted-path review): `check_trusted_path` walks by handle but returns only `Ok(())`; it should give back the final open handle of the target folder (like `open_private_dir`), so the caller opens its files relative to the folder that was judged and no path is looked up again. Owner: this part.
- [ ] 26.12. K2 (trusted-path review): `process_image` reads the path with `read_link` of `/proc/<pid>/exe` and the device and inode from a SECOND open of it; take both from ONE open of `exe` (the path from that handle, the identity from its `fstat`), so the pair always names the same file. Owner: this part.
- [ ] 26.12. K3 (trusted-path review): `OFlags::PATH` (the folder walk of `check_trusted_path`) exists on Linux only; on another Unix (macOS, the BSDs) use `O_RDONLY|O_DIRECTORY|O_NOFOLLOW` (or `O_SEARCH` where it exists) behind a cfg, and give a stated refusal where neither works, never a silent pass. Owner: this part.
