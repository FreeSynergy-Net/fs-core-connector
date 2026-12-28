# fs-core-connector

How one process carries a call to another in the core, and the facts a call needs. Four crates:

1. `fs-core-contract`: the contract: the eight module words, the records answer, the door stamp (schema and the canonical bytes `fs-door-stamp/1`), the instance socket and the call framing. Cap'n Proto schemas with committed generated Rust (`crates/regenerate` makes it, one config file per contract crate).
2. The OS facts the layer needs (the boot id and counter, the peer of a Unix socket, the same-user rule, the private folder) are no longer a crate of this repo: the platform-free contract is `fs-os-contract` (repo `fs-os`), the Unix and Linux family is `fs-os-unix-peer` (repo `fs-os-unix`).
3. `fs-core-connector`: strict frames, the hello with the connection id, accepting a connection (peer measured once, another user refused), the serve loop that hands a handler only what its stamp checker made, and the client.
4. `fs-core-contract-regenerate` (`crates/regenerate`): the generator; its test proves the committed code is what the schemas generate.

The connector knows no door: the stamp check is a port (`Checker`); the door client in `fs-core-door` implements it. Unix first; the Windows transport is a card.

AI participation: written with Claude (Anthropic); see the commit trailers.

Licence: MIT OR Apache-2.0.
