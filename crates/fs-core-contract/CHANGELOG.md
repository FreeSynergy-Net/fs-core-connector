# Changelog

## 0.1.0 (unreleased)

Changed (breaking): the canonical stamp requires the 16-byte nonce the door mints; `encode` and `decode` refuse any other size with the new `StampError::BadNonce`, and `NONCE_LEN` is exported.

Added: the eight module words (`Module`), `InvokeOptions`, `InvokeAnswer`, the records answer (`RecordView` with `kind`,
`Page`, `Value`, `WriteResult`), the change shapes, the door `Stamp` schema, the `Instance` socket, the common shapes,
`canonical` (the stamp bytes `fs-door-stamp/1`), `LEVEL`, `WORDS`, `REFUSED_OLD_OPTIONS`, `SCHEMA_DIR`, and the `regenerate` tool and `capnp-gen.toml`.

Added: the call framing (`Word` enum, `Access`, `encode_call`, `split_call`, `encode_answer`, `split_answer`, `WireError`). Changed: the data struct `Word` of `WORDS` is now `WordInfo`; `Word` is the closed enum.

Added: `command` - the one `Command` (mode, target, params sorted by name), its canonical bytes `fs-command/1`, the `CommandAnswer` with its bytes `fs-command-answer/1`, and the refusal codes.
