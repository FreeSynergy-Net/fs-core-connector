# Who changed what: origin, step, change reference, conflict, and the receiver of pushed changes.
@0xfc08dd57febb7921;

using Common = import "common.capnp";

struct Origin {                                     # where a change came from: given by `introduce`, never a right
  person   @0 :Text;                                # from the stamp of the connection, never from the caller
  program  @1 :Text;                                # given; empty allowed
  instance @2 :Text;                                # given; empty allowed
  device   @3 :Text;                                # device key, never a display name; empty allowed
}

struct StepRef { run @0 :Text; step @1 :Text; }     # the same non-empty step acts once; both empty = no run

enum ChangeKind { create @0; update @1; delete @2; undo @3; }

struct ChangeRef {
  activity @0 :Common.Uuid;                         # id of the change
  object   @1 :Text;                                # record id
  revision @2 :Text;                                # revision after the change (decimal text)
  before   @3 :Text;                                # revision before; empty at create
  origin   @4 :Origin;
  kind     @5 :ChangeKind;
  at       @6 :Common.Timestamp;
  undoes   @7 :Common.Uuid;                         # at kind = undo: the change taken back; else 0
}

struct FieldClash { path @0 :Text; current @1 :Text; mine @2 :Text; }
struct Conflict   { by @0 :ChangeRef; fields @1 :List(FieldClash); }

struct Frame { workflow @0 :Text; input @1 :Text; }  # one running workflow above a command

# Receiver of pushed changes: a stream; `ended` is the last call; never answer with an error.
interface ChangeSink {
  changed @0 (change :ChangeRef) -> stream;
  ended   @1 (problem :Common.Problem) -> ();
}
