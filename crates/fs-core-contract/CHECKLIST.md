# Checklist

Open cards of this repo (one line each; a done card is deleted).

1. Typed accessors for the name fields of the wire (`InvokeOptions.kind`, `activity`, command keys) on top of `names`.
2. The kit rows of the 8 words (the conformance part): one refusal row per refused old option (`narrowToAi`, `invokeBy`, `invokeIf`, `invokeWithBlob`).
3. The problem value (`Problem`, with the coded refusal of a field) is not ported; the plain refusal of a typed text is `fs_core_value::ValueProblem`.
4. Not ported because nobody here uses them: `CommandKey`, `ProviderName`, `ObjectName`, `Utc`, `Clock`, `PageCursor`, `Answer`, `ObjectId::new`; take one over from `fs-core-types` when a real user appears.
