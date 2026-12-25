# The records answer: what a module shows one asker. Names are Text on the wire; checked name types are the caller's job.
@0x8c6ae39283a92967;

using Common = import "common.capnp";
using Change = import "change.capnp";

enum HiddenReason {
  noRight   @0;                                  # the asking person has no right to the field
  sensitive @1;                                  # the field is sensitive
}
struct HiddenField { path @0 :Text; reason @1 :HiddenReason; }

struct LangText { lang @0 :Text; text @1 :Text; }   # lang = BCP 47 as written
struct Value {
  path    @0 :Text;                                 # dotted field name of the module
  text    @1 :Text;                                 # the value as text
  textMap @2 :List(LangText);                       # answers only: all languages of a name the system gave; empty in a call
}

# One record as the module shows it to the asking person.
struct RecordView {
  id       @0 :Text;
  may      @1 :List(Text);                          # commands this person may run on it
  hidden   @2 :List(HiddenField);
  values   @3 :List(Value);                         # a repeating channel repeats its `path`, once per item
  revision @4 :Text;                                # opaque token; empty = none; sent back as `InvokeOptions.expect`
  kind     @5 :Text;                                # record kind from the STORE row, never from the module; empty = not named (an old row)
}

# Why a page is empty although nothing failed: a problem kind word and the name of a shared text.
struct Notice { kind @0 :Text; text @1 :Text; }

struct Page {
  records @0 :List(RecordView);
  count :union {                                    # of the shown records only
    unknown   @1 :Void;
    exact     @2 :UInt64;
    estimated @3 :UInt64;
  }
  may     @4 :List(Text);                           # commands this person may run on the SET (for example `task.create`)
  next    @5 :Common.Cursor;                        # empty = the end
  notice  @6 :Notice;                               # unset = an ordinary page; set = empty on purpose
}

# What a write made or changed; both texts empty = no record (for example a delete).
struct WriteResult { record @0 :Text; text @1 :Text; change @2 :Change.ChangeRef; }
