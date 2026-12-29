# Changelog

## 0.1.0

Changed (breaking): word and program (AI-written, Claude Sonnet 5.5; breaking, security class; join `fs-door-stamp/2` in place while no repo is tagged): the stamp carries the one command word it was minted for (`StampParts::word`, `Stamp::word()`, schema `word @18`) so a stamp of a read word does not replay on a write command, and the short name of the program that asked (`StampParts::program`, `Stamp::program()`, schema `program @19`; the door makes it from its own measurement of the image against the installed catalog, never from the client). Both are appended after the nonce as two length-prefixed fields, empty for none; a word or program its type refuses is `BadValue`. The golden vector is regenerated. The version of the installed package joins `program` when this crate is on the core line that has `Version` (card). The host refusing a command whose word differs is the door client's rule, not this crate's.

Changed (breaking): Origin (AI-written, Claude Sonnet 5.5; breaking, security class; joins `fs-door-stamp/2` in place while no repo is tagged): the stamp carries the kind and the seat of the actor that started its chain (`StampParts::origin_acting`, `origin_seat`, `Stamp::origin_acting()`, `Stamp::origin_seat()`; schema `originActing @16`, `originSeat @17`). For a stamp that is not a run they are its own `acting` and `seat`; a run copies them from its parent. The origin is never `Run`: the encoder and the decoder refuse it (`StampError::BadOrigin`). The AI mark and the AI ceiling read the origin, never `acting`. The golden vector is regenerated, the old one is gone.

Changed (breaking): principal (AI-written, Claude Sonnet 5.5; breaking, security class): the stamp carries the principal, the person who gave the order or is accountable for it (`StampParts::principal`, `Stamp::principal()`, schema field `principal @15`). The canonical bytes are `fs-door-stamp/2`: version byte 2, the principal field right after `delegated`, domain tag `fs-door-stamp/2`; version 1 is refused (`WrongVersion`); a stamp without a principal does not read back. The rules (a person acting alone is its own principal; `delegated` set means principal equals it; AI, machine and run get it from the door's records) are checked in the door client and set in the door service, not here.

Changed (breaking): `BootId`, `BOOT_ID_MAX`, `Ticks` and `TicksSource` are deleted here: they are in `fs-core-time` and every user imports them from there, no re-export. `BootId::parse` is an inherent method of the moved type and refuses with `BootIdProblem` in place of `ValueProblem`; the stamp bytes and every error text of the contract are unchanged (`StampError::BadBootId` stays). The tests of the moved types moved with them (rows BT-1 to BT-4 of `fs-core-time`).

Changed (breaking): `command_answer` (`CommandAnswer`, `Refusal`, `RefusalCode`, `encode_answer`, `decode_answer`, `fs-command-answer/1`) is deleted here: it is in `fs-core-command` and every user imports it from there, no re-export. Its bytes changed once (never released): the output is a generic `AnswerValue` (tag 2: basic type number, then the text as a field). `WindowState` stays as a local type in the crate root with `TryFrom` to and from `AnswerValue`; `DoorCode` stays in `names`, wraps `CodeWord` and converts both ways.

Changed (breaking): `FormatName` and `AnswerError` are no longer here: they are in `fs-core-command` and every user imports them from there, no re-export. Every error text is unchanged.

Changed (breaking): the answer of a call has its own error `AnswerError` (`BadName`, `DetailTooLong`, `UnknownTag`, `BadPresence`, `Read(CommandError)`) and reads its fields with the public `FieldReader` and `write_field` of `fs-core-command`; the small copy of the reader is deleted. `encode_answer`, `decode_answer`, `RefusalCode::parse`, `FormatName::parse` and `DoorCode::parse` return `AnswerError` (breaking). The bytes of `fs-command-answer/1` are unchanged.

Changed (breaking): the command moves out: the command (`Command`, `Mode`, `Target`, `FrontendName`, `ParamName`, `WorkflowName`, `encode`, `decode`, `CommandError` and the bytes `fs-command/1`) is now `fs-core-command`; `fs-core-contract` deleted its copies and imports from there, no re-export. The answer of a call stays here as `command_answer` (with `FormatName`, `DoorCode`). The canonical bytes are unchanged.

Changed (breaking): the generic values are in `fs-core-value` and are no longer here or re-exported (`CheckedName`, `check_kebab`, `KindName`, `CommandWord`, `ModuleName`, `ProgramName`, `ObjectId`, `Reference`, `PersonRef`, `PartyKind`, `Revision`, `MediaType`, `ChangeOrigin`); `TypeProblem` became `fs_core_value::ValueProblem`. Wire and canonical bytes are unchanged. The names only the contract needs stay in `names`.

Added (AI-written, Claude Sonnet 5.5): the values this repo needs now live here and no crate of the old kernel is a dependency any more: `names` (`KindName`, `CommandWord`, `ModuleName`, `ProgramName`, `ProfileName`, `HostName`, `ParticipantName`, `SeatKind`, with `CheckedName`, and the command names `FrontendName`, `WorkflowName`, `ParamName`, `FormatName`, `DoorCode`), `Reference` (with `canonical`), `PersonRef`, `PartyKind`, `ObjectId`, `Revision`, `MediaType`, `ChangeOrigin`, `TypeProblem`, and the door stamp shapes (`Stamp`, `StampParts`, `Acting`, `ActorId`, `PeerFacts`, `ConnectionId`, `BootId`, `Ticks`, `TicksSource`). The canonical bytes of the stamp and of a command are unchanged (every golden vector holds).

Changed: `WorkflowName` takes the dotted shape of the shipped flows (`object.create.direct`): 1 to 8 kebab segments joined by single dots, at most 128 bytes; the field of a workflow target in the canonical command bytes may now be 128 bytes long. `command::names` is gone: the names are in `names`.

Changed (breaking): the canonical stamp requires the 16-byte nonce the door mints; `encode` and `decode` refuse any other size with the new `StampError::BadNonce`, and `NONCE_LEN` is exported.

Added: the eight module words (`Module`), `InvokeOptions`, `InvokeAnswer`, the records answer (`RecordView` with `kind`,
`Page`, `Value`, `WriteResult`), the change shapes, the door `Stamp` schema, the `Instance` socket, the common shapes,
`canonical` (the stamp bytes `fs-door-stamp/1`), `LEVEL`, `WORDS`, `REFUSED_OLD_OPTIONS`, `SCHEMA_DIR`, and the `regenerate` tool and `capnp-gen.toml`.

Added: the call framing (`Word` enum, `Access`, `encode_call`, `split_call`, `encode_answer`, `split_answer`, `WireError`). Changed: the data struct `Word` of `WORDS` is now `WordInfo`; `Word` is the closed enum.

Added: `command` - the one `Command` (mode, target, params sorted by name), its canonical bytes `fs-command/1`, the `CommandAnswer` with its bytes `fs-command-answer/1`, and the refusal codes.
