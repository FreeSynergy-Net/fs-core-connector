# Checklist of fs-core-os

- [ ] 26.12. Cargo.lock: not committed with the first head; the dependency `fs-kernel-types` 0.1 is not in the index yet (a local path patch builds it). Commit the lock after the index has it.
- [ ] 26.12. Trusted paths (root-owned, no writable parent) and the process proofs (`process_is_me`, `client_is_me`, `server_is_me` of fs-kernel-trusted-path; rows in the inventory of the door owner).
- [ ] 26.12. Standard folders (`FolderKind`, `StandardFolders`, the separator) and the checked absolute place (`Anchor`, `PlaceRefusal`): ask whether the place type lives in `fs-kernel-types`.
- [ ] 26.12. The no-follow handle rule for files (open once with the link not followed, judge by fstat on the handle: owner, hard links, permission bits).
- [ ] 26.12. Windows and macOS: the boot counter and the peer facts answer none or a refusal today (fail closed); the real sources are a card.
- [ ] 26.12. THREATS entry of this part before its first release and before its first consumer switches (plan 5, item 10).
