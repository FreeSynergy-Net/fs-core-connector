# fs-core-contract

The few shapes every program needs, as Cap'n Proto schemas with committed generated Rust: the eight module words, the
records answer, the door stamp and the instance socket. Draft quality, but real: it compiles, it round-trips, others build
against it.

The wire (the schemas) carries names as text. The generic values (`CheckedName`, `KindName`, `CommandWord`, `ModuleName`, `ProgramName`, `ObjectId`, `Reference`, `PersonRef`, `PartyKind`, `Revision`, `MediaType`, `ChangeOrigin`, `ValueProblem`) live in `fs-core-value`; import them from there. Here live the names only the contract needs (`names`) and the
shapes of the door stamp (`Stamp`, `StampParts`, `Acting`, `ActorId`, `PeerFacts`, `ConnectionId`). The boot-time facts the stamp carries (`BootId`, `Ticks`, and the port `TicksSource`) live in `fs-core-time`; import them from there. A `Stamp`
is plain unchecked data and proves nothing about a caller; only the door client's `Verified` may be trusted. `canonical` works on that
`Stamp`, the one stamp type. No crate of the old kernel is a dependency.

## The eight words (`schema/module.capnp`, interface `Module`)

1. `hello` - the level the module speaks (a plain number, `LEVEL`) and who it is.
2. `page` - records of a form for the asker, one page at a time; `where` is the condition filter, kept as it was.
3. `blob` - the bytes of an image or file field of one record.
4. `invoke` - a write command; its options are one struct: `expect` (revision), `step`, `kind`, `activity`, `trail` (frames) and `source` (a blob capability for an upload).
5. `changes` - the changes of the own program, newest first.
6. `watch` - push every change in a scope to a `ChangeSink`.
7. `revert` - take a change back as a new undo change.
8. `introduce` - name the program of this connection (history and undo, never a right).

The same eight words are data in `WORDS`.

## Call framing

The connector hands a host handler a body after the door stamp check; the host kit dispatches on it. One byte form:

| Body | Bytes |
| --- | --- |
| call | 2 bytes ordinal (big-endian), then the params as a Cap'n Proto message (stream framing, unpacked) |
| answer | 1 byte status (0 ok, 1 problem), then the results message (ok) or a `Common.Problem` message (problem) |

`split_call` refuses a body under 2 bytes, an unknown ordinal and an empty message; `split_answer` refuses an empty body, a
status other than 0 or 1 and an empty message. Neither parses the message. Access classes (`Word::access`): read = `hello`,
`page`, `blob`, `changes`, `watch`; write = `invoke`, `revert`; session = `introduce` (states who the caller is, writes no
record; the stamp is still checked). `WORDS` holds the data of each word as `WordInfo`.

## What changed from the thirteen words

1. `invokeIf`, `invokeBy` and `invokeWithBlob` are folded into `invoke` as `InvokeOptions`; `narrowToAi` is gone.
2. AI narrowing and acting for someone are not options: they are read from the door stamp (`Stamp.acting` with its four values person, ai, machine, run, and `Stamp.delegated`). No field carries them, so a caller cannot send them.
3. `RecordPage` is `Page` with the next cursor inside and one `count` union (unknown, exact, estimated) in place of the two bool pairs; `ChangeRef.kind` is an enum.
4. Answers of `invoke` and `revert` are one `InvokeAnswer`.

## Refused old options

A module refuses a caller that still sends an old option, and never ignores it silently. The names are data in
`REFUSED_OLD_OPTIONS` for the kit that proves it (the kit rule is a later head):

1. `narrowToAi`
2. `invokeBy`
3. `invokeIf`
4. `invokeWithBlob`

## The stamp bytes

`canonical` holds the one encoder and decoder of the signed bytes `fs-door-stamp/2` of a `Stamp` (version
byte, then length-prefixed fields, strict decode; one tick is one millisecond). Signing and verifying stay in the door. The bytes of `fs-door-stamp/2` are fixed by the golden vectors of this crate,
which win where this text differs.

## The answer of a call

The answer of a call (`CommandAnswer`, `Refusal`, `RefusalCode`, the bytes `fs-command-answer/1`) is in `fs-core-command` and names no part type: its output is a generic `AnswerValue` and a door refuses with a `CodeWord`. Here stay the two part types that convert at their own edge: `WindowState` (`TryFrom` to and from `AnswerValue`: the basic type `choice` with the text `opened`, `raised`, `closed` or `reused`) and `DoorCode` in `names` (`From` to and from `CodeWord`).
The command itself (`Command`, `Target`, `FrontendName`, `ParamName`, `WorkflowName` and the bytes `fs-command/1`) is in `fs-core-command`; import it from there. The answer reads its fields with the `FieldReader` of that crate and refuses with the `AnswerError` of that crate, which carries the shared field reasons of `CommandError` whole (`AnswerError::Read`).

## Deliberately absent

1. `tree` and its shapes (`TreeAsk`, `Node`, `Disclosure`): they belong to the object host.
2. The eighteen topic schemas, the object envelope and the change feed of the old common schema: each topic contract imports this crate's `SCHEMA_DIR` later.
3. Any crypto: `Stamp` is a schema only; the door signs and checks the canonical bytes `fs-door-stamp/2`.
4. Checked name types (see above).

## Generated code

`capnp-gen.toml` names the schema folder, the output folder, the schema list and the imported folders with their file ids
(the provide map). `cargo run -p fs-core-contract-regenerate` writes `src/*_capnp.rs` with our own pure-Rust compiler;
`-- --check` compares only. The generated files are committed, and the test `regenerates_committed` fails when they differ
from a fresh run. `SCHEMA_DIR` points at `schema/` for topic contracts that import these files. The generator lives in
`crates/regenerate` (a copy of the generator head of the contract-config work; changes to it are reported, not forked).

Licensed under MIT OR Apache-2.0. Written with the help of an AI (Claude).
