# Shared shapes of the core contract: ids, times, cursors, problems, byte capabilities, conditions.
# Evolution (Cap'n Proto): only append, never renumber or remove.
@0xdfdb69e4cd1a628c;

struct Uuid      { hi @0 :UInt64; lo @1 :UInt64; }          # 128 bits; ids of objects are UUIDv7
struct Timestamp { unixMillis @0 :Int64; }
struct Cursor    { opaque @0 :Data; }                       # pagination; empty = start / end; opaque to the caller

# One RFC 9457 extension member; a key may repeat.
struct Extension { key @0 :Text; value @1 :Text; }
struct Problem {                                            # RFC 9457 shape
  type       @0 :Text;
  title      @1 :Text;
  detail     @2 :Text;
  status     @3 :UInt16;
  extensions @4 :List(Extension);
}

interface Blob {                                            # bytes behind a capability
  size @0 () -> (bytes :UInt64, mediaType :Text);
  read @1 (offset :UInt64, length :UInt32) -> (data :Data); # may answer fewer bytes than asked; empty = the end
}

interface Subscription { }                                  # dropping it ends the subscription

# A condition as data (the `where` filter of `page`): a kind (`all`, `any`, `one`, `not`, or a leaf of a module),
# the arguments of a leaf, the parts of a combinator.
struct ConditionArg  { path @0 :Text; text @1 :Text; }
struct ConditionSpec { kind @0 :Text; args @1 :List(ConditionArg); parts @2 :List(ConditionSpec); }
