# The eight module words every module serves. `tree` is not here: it belongs to the object host.
# The handshake is a plain level number (`hello`); a change that breaks is not a new level. Levels only append.
# Who asks (person, AI seat, acting for someone) is read from the door STAMP of the connection, never from an argument.
# Errors: `hello`, `page`, `blob`, `changes`, `watch` fail with an RPC exception that carries a `Common.Problem`.
# `invoke` and `revert` answer every domain refusal in the ANSWER (`failed = true` plus `problem`); an RPC exception there
# means only "line or service broken".
@0x87eda1bbd19cb0b8;

using Common = import "common.capnp";
using Records = import "records.capnp";
using Change = import "change.capnp";

# What a write may carry beyond command, record and arguments. Every field is data of the caller, foreign for the module:
# no right depends on it. There is no sender, no AI name and no acting subject here: the stamp says those.
struct InvokeOptions {
  expect   @0 :Text;                          # revision of the record (compare-and-set); empty = any
  step     @1 :Change.StepRef;
  kind     @2 :Text;                          # kind of the record the command is about
  activity @3 :Text;                          # the activity of the change
  trail    @4 :List(Change.Frame);            # workflows above the command, outermost first; empty = sent directly
  source   @5 :Common.Blob;                   # bytes the CALLER serves for an upload; unset = none
}

struct InvokeAnswer {
  failed   @0 :Bool;                          # false: done, `problem` empty
  problem  @1 :Common.Problem;
  result   @2 :Records.WriteResult;           # a refused write leaves it empty
  conflict @3 :Change.Conflict;               # filled with the problem `conflict`
}

interface Module {
  hello @0 () -> (level :UInt32, provider :Text);
  # The level of this contract the module speaks and who it is (`fake` for example data). A caller refuses a level it does not know.

  page @1 (form :Text, scope :Text, cursor :Common.Cursor, limit :UInt32, where :Common.ConditionSpec, type :Text)
       -> (page :Records.Page, type :Text);
  # Records for a form (`name@x.y.z`); `scope` narrows them (meaning belongs to the module; empty = all the asker may see).
  # `limit = 0` = the module's own default; `page.next` empty = the end. `where` unset = every record; it is asked after rights.
  # `type` names the source that asks; the answer echoes the type of the entry that answered.

  blob @2 (record :Text, field :Text) -> (blob :Common.Blob);
  # The bytes of an image or file field of one record.

  invoke @3 (command :Text, record :Text, args :List(Records.Value), options :InvokeOptions) -> (answer :InvokeAnswer);
  # A write command: contract key, record, arguments by field name, options.

  changes @4 (scope :Text, cursor :Common.Cursor, run :Text, limit :UInt32) -> (items :List(Change.ChangeRef), next :Common.Cursor);
  # The changes of the own program, newest first; `run` set = only those of this run.

  watch @5 (form :Text, scope :Text, sink :Change.ChangeSink) -> (subscription :Common.Subscription);
  # Every change in the scope, by whomever, after the commit. Dropping the subscription ends it.

  revert @6 (change :Common.Uuid, step :Change.StepRef) -> (answer :InvokeAnswer);
  # Writes the before-images of the unit as a new `undo` change.

  introduce @7 (program :Text, instance :Text, device :Text) -> ();
  # Names the program of THIS connection for history and undo; never a right.
}
