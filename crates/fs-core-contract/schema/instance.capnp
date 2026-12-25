# Single instance of a program window. The first window serves `Instance` on `<runtime dir>/<program>.window.sock`; a second
# start of the same program connects, calls `open` with its words and ends. Nothing here executes the words.
@0x89d42b2a9175606c;

interface Instance {
  open @0 (words :List(Text)) -> (accepted :Bool);
  # accepted = true: the running window took the words; false: refused (unknown words), nothing was done.
}
