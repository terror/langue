---- MODULE Server ----
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS MaxMessages

VARIABLES
  messages, open, applied, document, published, pending, tasks, done, responses

client == <<messages, open>>

server == <<applied, document, published, pending, tasks, done, responses>>

vars == <<client, server>>

Edit == {"open", "change", "close"}

Edits(n) == Cardinality({i \in 1..n : messages[i].type \in Edit})

Requests == {i \in 1..Len(messages) : messages[i].type = "request"}

Answers(id) == {i \in 1..Len(responses) : responses[i].id = id}

Init ==
  /\ messages = <<>>
  /\ open = FALSE
  /\ applied = 0
  /\ document = [open |-> FALSE, version |-> 0]
  /\ published = 0
  /\ pending = {}
  /\ tasks = {}
  /\ done = {}
  /\ responses = <<>>

Send(type, id) ==
  /\ Len(messages) < MaxMessages
  /\ messages' = Append(messages, [type |-> type, id |-> id])
  /\ UNCHANGED server

DidOpen == ~open /\ Send("open", 0) /\ open' = TRUE

DidChange == open /\ Send("change", 0) /\ UNCHANGED open

DidClose == open /\ Send("close", 0) /\ open' = FALSE

Request == Send("request", Len(messages) + 1) /\ UNCHANGED open

Cancel ==
  \E id \in Requests : Send("cancel", id) /\ UNCHANGED open

Respond(id, canceled, version) ==
  responses' =
    Append(responses, [id |-> id, canceled |-> canceled, version |-> version])

ReceiveEdit(message) ==
  /\ message.type \in Edit
  /\ document' =
       [open |-> message.type /= "close", version |-> Edits(applied + 1)]
  /\ published' = IF document'.open THEN document'.version ELSE 0
  /\ UNCHANGED <<pending, tasks, done, responses>>

ReceiveRequest(message) ==
  /\ message.type = "request"
  /\ pending' = pending \cup {message.id}
  /\ tasks' = tasks \cup {[id |-> message.id, version |-> document.version]}
  /\ UNCHANGED <<document, published, done, responses>>

ReceiveCancel(message) ==
  /\ message.type = "cancel"
  /\ IF message.id \in pending
       THEN /\ pending' = pending \ {message.id}
            /\ Respond(message.id, TRUE, 0)
       ELSE UNCHANGED <<pending, responses>>
  /\ UNCHANGED <<document, published, tasks, done>>

Receive ==
  /\ applied < Len(messages)
  /\ applied' = applied + 1
  /\ \/ ReceiveEdit(messages[applied + 1])
     \/ ReceiveRequest(messages[applied + 1])
     \/ ReceiveCancel(messages[applied + 1])
  /\ UNCHANGED client

Run(task) ==
  /\ tasks' = tasks \ {task}
  /\ done' = done \cup {task}
  /\ UNCHANGED <<client, applied, document, published, pending, responses>>

Complete(task) ==
  /\ done' = done \ {task}
  /\ IF task.id \in pending
       THEN /\ pending' = pending \ {task.id}
            /\ Respond(task.id, FALSE, task.version)
       ELSE UNCHANGED <<pending, responses>>
  /\ UNCHANGED <<client, applied, document, published, tasks>>

Next ==
  \/ DidOpen
  \/ DidChange
  \/ DidClose
  \/ Request
  \/ Cancel
  \/ Receive
  \/ \E task \in tasks : Run(task)
  \/ \E task \in done : Complete(task)

Spec == Init /\ [][Next]_vars

TypeOK ==
  /\ Len(messages) <= MaxMessages
  /\ applied \in 0..Len(messages)
  /\ document.version \in 0..MaxMessages
  /\ published \in 0..MaxMessages
  /\ pending \subseteq Requests

Fresh == published = IF document.open THEN document.version ELSE 0

AnsweredOnce == \A id \in Requests : Cardinality(Answers(id)) <= 1

Causal ==
  \A i \in 1..Len(responses) :
    ~responses[i].canceled => responses[i].version = Edits(responses[i].id)

Quiescent == applied = Len(messages) /\ tasks = {} /\ done = {}

Converges ==
  Quiescent =>
    /\ published = IF open THEN Edits(Len(messages)) ELSE 0
    /\ \A id \in Requests : Cardinality(Answers(id)) = 1

Monotonic == [][document'.version >= document.version]_vars

====
