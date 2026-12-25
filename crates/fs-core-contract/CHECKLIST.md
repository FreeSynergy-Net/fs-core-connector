# Checklist

Open cards of this repo (one line each; a done card is deleted).

1. Typed accessors for the name fields of the wire (`InvokeOptions.kind`, `activity`, command keys) on top of `fs-kernel-types`.
2. The `regenerate` crate still carries a `types` source that points at the old types crate; make it optional or repoint it when `fs-kernel-types` ships a schema folder.
3. The kit rows of the 8 words (the conformance part): one refusal row per refused old option (`narrowToAi`, `invokeBy`, `invokeIf`, `invokeWithBlob`).
4. The checked names of frontend, workflow and param names (and of formats and door codes) move to the shared types crate when a second repo needs them.
