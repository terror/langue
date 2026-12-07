---- MODULE Server ----
EXTENDS Naturals, Sequences

CONSTANTS MaxMessages, Fixed

VARIABLES messages, open, applied, tasks, document, published

vars == <<messages, open, applied, tasks, document, published>>

Closed == [open |-> FALSE, version |-> 0]

Init ==
  /\ messages = <<>>
  /\ open = FALSE
  /\ applied = 0
  /\ tasks = {}
  /\ document = Closed
  /\ published = 0

Send(kind) ==
  /\ Len(messages) < MaxMessages
  /\ messages' = Append(messages, kind)
  /\ UNCHANGED <<applied, tasks, document, published>>

DidOpen == ~open /\ Send("open") /\ open' = TRUE

DidChange == open /\ Send("change") /\ UNCHANGED open

DidClose == open /\ Send("close") /\ open' = FALSE

Received(version) ==
  [open |-> messages[version] /= "close", version |-> version]

Apply ==
  /\ applied < Len(messages)
  /\ applied' = applied + 1
  /\ document' = Received(applied + 1)
  /\ tasks' = tasks \cup
       {[version |-> applied + 1, diagnostics |->
          IF Received(applied + 1).open THEN applied + 1 ELSE 0]}
  /\ UNCHANGED <<messages, open, published>>

Publish(task) ==
  /\ tasks' = tasks \ {task}
  /\ published' =
       IF Fixed
         THEN IF document.open THEN document.version ELSE 0
         ELSE task.diagnostics
  /\ UNCHANGED <<messages, open, applied, document>>

Next ==
  \/ DidOpen
  \/ DidChange
  \/ DidClose
  \/ Apply
  \/ \E task \in tasks : Publish(task)

Spec == Init /\ [][Next]_vars

TypeOK ==
  /\ Len(messages) <= MaxMessages
  /\ applied \in 0..Len(messages)
  /\ document.version \in 0..MaxMessages
  /\ published \in 0..MaxMessages

Quiescent == applied = Len(messages) /\ tasks = {}

Converges ==
  Quiescent => published = IF open THEN Len(messages) ELSE 0

Monotonic == [][document'.version >= document.version]_vars

====
