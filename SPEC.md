# Praxis

Praxis is the language of knowledge and work. Its graph is made of claims. A claim is a proposition and a task at once: an entry of a statement, premises, and at most one conclusion, named by the hash of that entry. The graph reads no statement, so a statement's language is its machine's, and the language that is Praxis's own is the structure of claims and what is derived from the executions on them. A machine is one command, named by the hash of its bytes: it reads a claim's context on stdin, writes its answer on stdout and its trace on stderr, and exits 0 to accept the claim. An execution of a machine on a claim is the one act that can accept a claim, and every execution is kept. A claim is accepted when an execution accepted it, or when it is the conclusion of an accepted claim whose premises are all accepted. A claim is contested when the executions on it disagree, and the graph reports a contradiction while a claim with premises and no conclusion is accepted together with every one of its premises. A pair assigns a machine to a claim, and an environment is a set of machines over the one set of claims: alpha, beta, prod, and a what-if are environments, a machine does the same work in every environment that holds it, and no claim names one. No entry changes: a change is a revision, one log orders every event, the graph at any event can be read again in any environment, and the diff of two such readings shows what a change made worse. Reconciliation starts, for the claims its caller's query names, each pair whose machine an environment holds, whose claim's premises are accepted there, and whose machine has not yet run on it. Every read is a query, an s-expression whose value is a sequence of claims. Interfaces translate their protocols into the same core functions.

This file is the design, and the code follows it. Every implementation detail is derived again from this file against the technology at hand. The formats that something outside one implementation depends on are part of the design: the encodings of a claim, an execution, and an environment, which give every store the same ids; a machine's context, which machines are written against; and the query's grammar, in which people and LLMs write. The open questions and the work are kept outside this file.

```mermaid
flowchart TB
  ifc["interfaces: a person, an LLM session, a script"]
  log[("the log: claim, revise, execute, assign, unassign, declare")]
  g["the graph: a fold over claims, revisions, and executions"]
  rel["the pairs and the environments: a fold over assigns, unassigns, and declared environments"]
  rec["reconciliation: at an event, in an environment, for a query"]
  live[("live state: the leases, the pieces of a trace")]
  cas[("the CAS: bytes by hash")]
  m["machine: one command"]
  ifc --> log
  log --> g
  log --> rel
  g --> rec
  rel --> rec
  rec --> live
  rec -- "stdin: context; stdout: answer; stderr: trace; exit code" --> m
  rec --> log
  log --> cas
  live -.-> log
```

The interfaces and reconciliation write events to the log, and the graph, the pairs, and the environments are folds over it. The dashed arrow is a read: the live state reads the log, and the log reads nothing beside itself.

## Principles

| Principle | Rule |
|---|---|
| Bytes only | Praxis stores, hashes, and hands on the bytes a machine prints. Files, repositories, and version control belong to the machines. |
| No approval gates | No human gate stands between an execution and its accept. |
| A machine is an oracle | A machine is any oracle: a person, an LLM, a compiler, a proof checker. Its execution on a claim accepts the claim when it exits 0. No machine has a mode: what a machine does is its bytes, which claims it works on are its pairs, and where it runs is the environments that hold it. |
| The promise | Praxis represents what its machines answered, never the world itself. A claim is accepted only because an execution accepted that exact claim, or because it follows from accepted claims. Every execution is kept forever, and the graph says nothing beyond that. |
| The logic is the graph's | How accepted flows through premises (AND) and through several claims with one conclusion (OR), modus ponens, and the reading of a contradiction are fixed. Each claim written in that logic, a claim with premises or a NOT, is a claim a machine accepts. |
| Closed events, open folds | The log's events are a closed set. The graph, the pairs, the environments, and any reading another party writes are folds over them; no reading adds an event. Truth is monotone: no reading of accepted, contested, or contradiction reads a pair, so an unassign changes what runs and never what is accepted. |
| Each change at its own rate | A pair changes as intent changes; which worker runs what, and when, changes as fast as work does and lives in the lease and in the query a call to `reconcile` takes, never in the log. |
| No names | Every reference is a hash, or a store's own number for a claim. A machine is the hash of its bytes, and an environment the hash of its entry, so an edit to either makes another, which a revision relates to the first. Nothing is found by a file's name. |
| Nothing kept by hand | No file, folder, or configuration of a store is edited by a person or an LLM. Everything a store holds enters through an act of an interface. |
| Each object in its own shape | A machine's context is length-prefixed records, a machine is a command, a query is an s-expression, and configuration is arguments. |
| Extractable and flat | No path leaves Praxis. An interface reaches `core` only and names no other interface. `core` shows its acts and reads, each whole and callable alone, and each of the log, the live state, the CAS, and a machine's process is reached by one module of `core` alone. |
| Fix forward | The log only grows. A correction is a new event beside the old one. |
| Structure, not checks | A structural property is held by the code's structure, such as a module's privacy or a type, and nothing reads the source's text to check a rule. A test runs the real program against a real boundary: a process, a signal, the clock. |
| Derived or asked | A choice is derived from a source or a need, or asked. No constant without a derivation; no code without a caller. |
| Prose, not a formal model | The design is this file's prose, and it restates known literature. No formal model is written. |

## The graph

### Claims

#### The words

Each word below names one thing, in this file and in every interface. A thing with no word here is described in these words and takes no noun of its own.

| Word | Meaning |
|---|---|
| entry | a claim, an execution, an environment, or an event, named by the hash of its bytes |
| claim | an entry of a statement, premises, and a conclusion: a thing that is true or false |
| statement | a claim's bytes, which machines read and the graph does not |
| premise | a claim that another claim names as an input |
| conclusion | the claim that a claim with premises names as its output |
| NOT | a claim with premises and no conclusion: its premises are not all true |
| machine | a command that runs on one claim, named by the hash of its bytes (Machines) |
| execution | one run of a machine on one claim, recorded |
| an accept | an execution that exits 0 |
| accepted | an execution that counts exited 0 on the claim, or the claim follows |
| follows | a claim follows when it is the conclusion of an accepted claim whose premises are all accepted |
| rests on | a claim rests on another when it would not be accepted if the other were not |
| contested | the executions on the claim disagree: one exits 0 and another does not |
| contradiction | accepts that cannot all stand: a NOT is accepted, and so is every one of its premises. It arrives with the accept that completes them, the graph reports it, and it is never an entry; each of those premises is in the contradiction |
| pair | a claim and a machine that an `assign` names and no later `unassign` removes: the machine is to run on the claim |
| environment | an entry of machines: the machines whose pairs run in it, and whose executions count in it |
| pending | a pair whose machine an environment holds, whose claim has every premise accepted in that environment, and whose machine has no execution on the claim |
| reconciliation | the run of an environment's pending pairs at an event, for the claims a query names, until none of those is pending |
| worker | a process that runs reconciliation and holds its leases |
| log | the ordered record of every event, in which nothing changes |
| event | one entry of the log, which names the events it follows; its act is named in the imperative present: `claim`, `revise`, `execute`, `assign`, `unassign`, or `declare` |
| branch | a line of the log: two events that name one parent start two branches |
| revision | an entry that replaces an earlier entry of its kind: a claim, a machine, or an environment |
| replaced | a claim is replaced by its revision: at once when the claim is not accepted, and otherwise when a revision of it is accepted |
| current | a claim that is not replaced |
| change | one revision and the work it starts |
| the graph at an event | every claim up to that event, each at its latest revision, read in one environment |
| diff | the claims that read differently at two events: accepted or not, contested or not, in a contradiction or not |
| violation | a claim that a change made read worse: it was accepted and neither it nor a revision of it is now, or it is newly in a contradiction |
| provenance | the claims a claim rests on, followed down its premises to the claims an execution accepted |
| the what-if machine | a machine that does nothing and exits 0 |
| ingest | an interface that takes plain language and writes claims |

There is one kind of claim. "A claim with premises" and "NOT" say which of a claim's parts are filled, and no part of a claim says which it is. A machine's trace is its stderr (Machines), and provenance is the word for the path from a claim to what it rests on. "Run" is a word for people, for a machine's work on a claim, and no name in code carries it. Truth maintenance systems hold the same structure under other names: lecture notes on the field say "A justification node has inputs from sentence nodes, its premises or justifiers, and has output to a sentence node, its conclusion or justificand." [2] Praxis keeps its own words, and "a claim with premises" stands where that field says "justification".

#### A claim's parts

A claim is an entry of three parts:

| Part | Holds | Read by |
|---|---|---|
| statement | bytes | machines only |
| premises | a set of claims, possibly empty | the graph |
| conclusion | one claim, or none | the graph |

The graph reads no statement: a language exists only once a machine reads a claim. Every entry, a claim, an execution, or an environment, takes one form, as every git object does: `<kind> <length>\0`, then one line `<key> <value>` for each of its parts, in an order its kind fixes, and, for a claim alone, a blank line and the statement. An entry's id is the SHA-256 of that form. A claim's lines are `premise <id>` for each premise in the order of the ids and `conclusion <id>` when the claim has one. So one entry is one claim in every store, and two claims with one statement and different premises are two claims. A store also numbers its claims `px-N`, in the order it made them, to find one by; only the hash crosses stores. A claim carries no time, since time belongs to the executions, and no environment, since pairs and environments name it from outside: "commit A runs" is one claim, and prod's machines and beta's machines each run on it.

| Premises | Conclusion | The claim states |
|---|---|---|
| none | none | its statement |
| one or more | one | that its premises give its conclusion |
| one or more | none | that its premises are not all true |
| none | one | nothing: it is refused, since it would mean only that its conclusion is accepted |

A claim with no premises has a statement, and an empty one is refused. A claim with premises has an empty statement: its premises and its conclusion, or the lack of one, are all it states, so words beside them would make one claim two. One set of premises with one conclusion, or with none, is one claim in every store.

#### Premises and a conclusion

A claim with premises states that its premises give its conclusion. What it states is itself true or false, so it is a claim, and it does three things a binary edge cannot:

| It | Example |
|---|---|
| groups its premises, so AND differs from OR: "c needs a and b" and "c needs a or b" are the same two edges | AND is one claim, {a, b} ⇒ c; OR is two, {x = 2} ⇒ x² = 4 and {x = −2} ⇒ x² = 4 |
| is accepted or not apart from its premises, since it can be untrue when its premises are true | {12 is divisible by 3, 12 is divisible by 4} ⇒ 12 is divisible by 12 is accepted, since 3 and 4 share no factor; {12 is divisible by 2, 12 is divisible by 4} ⇒ 12 is divisible by 8 is not, and its premises stay accepted |
| holds a NOT, which has no conclusion for an edge to reach | {x = 2, x = 3}: the two are not both true |

```text
AND    a ──┐
           ├──► ({a, b}, c) ──► c
       b ──┘

OR     a ──► ({a}, c) ──┐
                        ├──► c
       b ──► ({b}, c) ──┘

NOT    a ──┐
           ├──► ({a, b}, none)
       b ──┘
```

Each letter is a claim with a statement, and each pair in parentheses is a claim with premises, written as its premises and its conclusion. Under AND, c is accepted when ({a, b}, c), a, and b are. Under OR, c is accepted when ({a}, c) and a are, or when ({b}, c) and b are. Under NOT, nothing is concluded.

Read as a circuit, a claim with premises and a conclusion is an AND gate, and the claims with one conclusion are wires that meet for OR. A circuit of AND and OR alone is monotone: turning an input on never turns an output off, so one least answer remains. Unlike a circuit's gate, each such claim passes nothing until a machine accepts it. The shape is Horn clauses, as in Prolog and Datalog:

| Claim | Horn clause | Prolog |
|---|---|---|
| c, accepted | c | `c.` |
| {a, b} ⇒ c | a ∧ b → c | `c :- a, b.` |
| two claims with conclusion c | two clauses with head c | two rules for `c` |
| {a, b}, no conclusion | a ∧ b → ⊥ | `:- a, b.` |

Prolog takes a rule as given; Praxis takes a claim with premises as a claim a machine accepts, since a claim with premises can be untrue, and one accepted by no machine would let any writer make any conclusion follow. A claim with premises is no proof: a proof is a machine's work, which shows that the premises give the conclusion.

The move from an accepted claim and its accepted premises to its conclusion, modus ponens, is the graph's, and modus ponens is no claim: a claim for it would need another claim to apply it, without end.

A claim has at most one conclusion: "the premises give c₁ and c₂" is two claims, so each meaning keeps one form, and "the premises give c₁ or c₂" would make neither accepted and leave two least answers in place of one. A conclusion has no premises of its own: {a} ⇒ ({b} ⇒ c) is {a, b} ⇒ c.

Two properties hold by construction, and nothing checks or refuses a cycle:

| Property | Holds by |
|---|---|
| Shape: each claim with premises is a Horn clause, with one conclusion or none | the entry's three parts, and a conclusion's own premises, which must be none |
| Well-foundedness: every accepted claim has a finite derivation that ends at accepts | accepted being the least fixpoint of the accepts under the rule above |

A loop of claims, (1) ⇒ (2) ⇒ (3) ⇒ (1), states an equivalence: nothing on it is accepted unless a claim on it is accepted another way, and then each carries it to the next.

`premise (claim, premise)` and `conclusion (claim, conclusion)` are relations read from each claim's entry, so nothing is rebuilt from the log. A claim that is some claim's conclusion may also be accepted by an execution on it.

Each arc of a system design is a claim of its own, such as writes(runner, token) in a lease's design, so each arc is accepted, revised, and a premise as any claim is, and a machine checks it apart from the design's other arcs. The words of a statement are read by machines only, so one set of bytes is one claim whichever interface writes it: a precise statement is its author's work, checked by machines, not reconciled after the fact. A system design rests on a library of claims made before it, about servers, hardware limits, distributed messaging, and the speed of light, which its claims reach as premises.

#### A NOT and a contradiction

A NOT is a claim with premises and no conclusion, and it states that its premises are not all true. Nothing else sets it apart: its statement is empty, as every claim with premises has it, and a machine accepts it as it accepts any claim. A NOT carries nothing forward and turns nothing off: it is a constraint, as `:- a, b.` is in Datalog, and AND and OR alone can never make accepted claims conflict, so a NOT is the one form in which the graph says that claims cannot all hold. A machine accepts a NOT when it finds its premises' statements incompatible, which it can tell from their content alone, as a calendar tells that one person is not in two cities at 3pm.

One invariant is asked of the graph: its accepted claims can all be true together, so no NOT is accepted with every one of its premises. A contradiction is that invariant broken. It comes from accepts and from nothing else: it arrives with the execution whose accept leaves a NOT and every premise of that NOT accepted. Reading the graph at an event gives the accepted claims and, among them, every accepted NOT whose premises are all accepted; that second set is the contradictions, read as accepted is read, and nothing schedules, checks, or writes it. Since the log begins empty, the contradictions at an event are the violations between the empty log and that event (A violation and its provenance).

A NOT's machine, as any machine, starts on it once its premises are all accepted (Reconciliation), which is the moment a contradiction could arrive. One NOT stands in both graphs below.

```mermaid
flowchart LR
  A["The mutex is a file lock on one kernel"]:::off
  B["Praxis may manage a fleet of machines"]:::acc
  N(["{A, B}, no conclusion: no execution"]):::off
  A --> N
  B --> N
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
```

Green is accepted and gray is not accepted. One premise is not accepted, so the NOT's machine has not started, and the graph reports nothing: the NOT stands written, to be checked if the file lock is ever accepted.

```mermaid
flowchart LR
  A["The mutex is a file lock on one kernel"]:::acc
  B["Praxis may manage a fleet of machines"]:::acc
  N(["{A, B}, no conclusion: accepted"]):::acc
  R["contradiction: reported, not stored"]:::bad
  A --> N
  B --> N
  N -.-> R
  classDef acc fill:#d4edda
  classDef bad fill:#f8d7da
```

Green is accepted and red is the report; the dashed arrow marks that the report is no entry. An accept of the file lock has arrived, the NOT's machine started on it and accepted it, and the invariant is broken.

A library of NOTs is the graph's guard against conflicts that no revision shows: a drug interaction, a conflict of interest, a separation of duties, a physical limit. A machine that finds a claim c untrue accepts the NOT of c, the claim with the one premise c and no conclusion, so a refutation stands beside the accept it refutes: a machine that exits other than 0 on c leaves c contested, and a machine that accepts the NOT of c leaves a contradiction once c is accepted. A contradiction takes nothing from what is accepted, and no state is false. No entry withdraws, voids, or discounts an accept: every entry is a best attempt at truth, and Praxis reads each as it stands. A person answers a contradiction by adding entries: a revision of a premise, or an execution on the NOT that does not accept it.

#### Executions and accepted

An execution is one run of a machine on one claim: the claim's context on stdin, the machine's answer on stdout, its trace on stderr, and its exit code (Machines). An execution that exits 0 is an accept, and no other act accepts. A machine is any oracle: a person, an LLM, a compiler, a proof checker. Nothing stands apart from the machine to accept for it, and each accept carries its machine. A person is a machine, and an accept by hand is the person's execution, exiting 0.

A claim is accepted in an environment when an execution that counts there accepted it, or when it is the conclusion of a claim accepted there whose premises are all accepted there. The executions that count in an environment are those of the machines it holds (Environments), so a claim is accepted relative to an environment, never absolutely. Praxis ranks no machine above another by its kind, since a machine's kind is its user's meaning. How a claim is accepted, by which machines or from which premises, is data that an interface shows. Followed down through premises, a conclusion ends at the accepts it rests on, such as a person's for a hypothesis, a proof checker's, or an LLM's.

A claim is accepted for one of two reasons, and only the second can stop:

| Reason | Stops when |
|---|---|
| a machine ran on the claim and exited 0 | never: no entry withdraws an accept |
| the claim follows | one of the premises is replaced by a revision, so the claim that concludes it no longer has all its premises accepted |

No machine inspects a claim that only follows, and no machine withdraws anything when it stops following: the accept of the claim with premises stands, and the premise under it is replaced. A new accept never makes another claim not accepted, since accepted only grows; only a revision takes a claim's support away. Not accepted means that no machine accepted the claim and that it does not follow; it never means false, and a premise that no machine accepts stays not accepted. Premise and conclusion are what a claim is to another claim, and one claim is both: the conclusion of one claim and a premise of the next, or of a NOT. A claim that names another changes nothing in it.

The readings do not depend on the order in which machines ran: accepted is built of AND and OR alone, adding an accept never removes one, and so the accepted claims and the contradictions at an event are the same whatever the order of the executions among its events. The CALM theorem states the general form: "the programs that have consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic" [3]. The order of the executions changes when a reading arrives and what work is spent, and never what it is.

An execution is an entry, in the one form every entry takes (A claim's parts): `execution <length>\0`, then the lines `machine`, `claim`, `exit`, `answer`, and `time`, each with its value, the machine and the answer by their hashes. Events are ordered by the log, never by the clock, whose time is data. The leases and the pieces of a running machine's trace are live state outside the log, and the log reads neither.

A machine's context holds statements only: those of the claim, its premises, and its conclusion, never a proof, since a claim is used through its statement, as a theorem in Lean is. A machine starts on a claim once the claim's premises are accepted in the environment it runs for. Work built on a premise that may never be accepted, such as P ≠ NP, is done in an environment in which the what-if machine accepts that premise, and every accept such work gains stands, on its exact claim, for any environment that holds the same machine. A pair is pending even when its claim is already accepted by another machine, because every machine paired with a claim should run. Reconciliation accepts nothing of its own: each execution that exits 0 is an accept.

#### Contested

A claim is contested when the executions on it disagree: one exits 0 and another does not. Contested is read from the executions alone, and no claim records it. Executions on a claim and on its revision are executions on two claims. A contradiction is a separate reading, from an accepted NOT and its premises: a claim may be contested with no NOT that names it, and a contradiction may stand among claims on which every execution exited 0. An execution that does not exit 0 states only that its machine did not accept the claim, which is less than a NOT. Two machines on one claim that disagree show a disagreement in the world: a machine that deploys commit A accepts "commit A runs", and a health check that does not accept it leaves it contested. Every execution stands forever, on the exact claim it names, and no reading picks a latest one. What a truth depends on is a premise: "the tests pass" is the conclusion of a claim whose premise is "the code is at commit A", and the test machine exits 0 on that claim. When the code changes, the premise is replaced by a revision and the conclusion no longer follows, while the execution stays true of commit A. A claim with no premises that a machine accepts stays accepted, so a statement that does not pin itself is its author's work to make precise. No reading compares machines, so a machine's hash is data on the event, for the environments and for the reading.

A claim reads one of three ways: not accepted; accepted; or accepted and resting on a contested claim, when it would not be accepted if the contested claims were not. Resting on a contradiction is read the same way from the premises of each contradiction, and is a second reading beside the first. A claim left contested is no violation; an interface raises it as it sees fit, and in the simplest interface it is a line of text an LLM shows a person. An interface shows, from any claim, the contested claims and the contradictions it rests on, with the machine of each execution, so that a person decides at the exact place. Praxis decides nothing there.

#### Truth over time

A claim's statement, premises, and conclusion are part of its hash, so they are fixed when it is made, and a change is a new claim. `revision (entry, of)` reads "entry is a revision of `of`", after W3C PROV's `wasRevisionOf`: every edit is an entry and a `revise` event, and the earlier entry keeps what it had, a claim its accepts. A premise is pinned: a claim whose premise is revised still names the premise it was made with. A revert is allowed: restating an earlier entry gives that earlier entry, and the revision back to it is ordered after the one away from it. `revision` stays outside premises and conclusions. Knowledge grows by new claims and by revisions, and nothing is changed in place.

A machine and an environment are revised the same way. An edit to a machine's bytes makes another machine with another hash, and a `revise` event relates the new machine to the one it replaces; an execution names the exact machine that ran, so a revision of a machine leaves every execution as it stands. An edit to an environment is a new environment entry and a `revise` event. A pair is no entry and has no revision: an `assign` puts it in force and an `unassign` removes it.

Each event names the event it follows, as a commit in git names its parent: every write names, as its parent, the event its caller last read, as a commit names the HEAD its author had. The interface keeps that event as its own state, so the store holds no branch head and no name for a line of the log. Two events may name one parent, so the log is a graph of events and a branch is one line of it, and an event may name several parents, as a merge commit does. The graph at an event is the replay of that event and every event it descends from, `at (event, environment)`, a fold over the log: the current claims as of that event, read in that environment. A claim that is not accepted is replaced as soon as it has a revision. An accepted claim is not replaced until a revision of it is accepted. A revert makes the earlier claim current again. A claim that is not accepted is current too, a new revision included, so the graph holds candidate claims beside accepted ones. Accepted, contested, and contradiction are read on that graph from the executions up to that event, so a claim with premises concludes nothing once one of its premises is replaced, and the graph at an earlier event reads as it did. The diff of two events is the claims that read differently in their graphs: no longer accepted, newly accepted, or newly in a contradiction. A revision written to try something goes on a branch, so that reconciliation at another event does not see it; a branch serves any such work, and a what-if is one use of it.

A revision starts work, and a change is one revision with the work it starts. Each claim that names the revised claim as a premise, and has no later revision of its own, is built again: a new claim with the revision in that premise's place and the same conclusion. The claim so built is a revision of the one it was built from, so every pair of the claim it was built from applies to it (Environments), and it has no execution yet, so each of those pairs is pending once its premises are accepted. A machine that runs on it accepts it or does not, and a machine writes no claim. A claim that its answer calls for, such as a revision of the conclusion or a NOT, comes through an interface: a person writes it, or the ingest does from that answer. A revision of a conclusion starts the same work one claim further on, and the change has ended when no claim of it is pending.

#### Environments

The pairs and the environments, each a fold over the log, say which machines run on which claims, and where.

| Fold | Holds | Written by |
|---|---|---|
| The pairs | a claim and a machine: the machine is to run on the claim | `assign`, one pair at a time; `unassign` removes the pairs whose `assign` events it names |
| The environments | a set of machines | `declare`, an environment's entry; `revise`, a new entry that replaces it |

A pair applies to its claim and every revision of that claim, and to its machine at the machine's latest revision, so no pair needs a new `assign` when a claim or a machine is revised. One machine is paired with as many claims as it works on. An environment holds the machines it lists and no others. Environments compose by union when one is declared: prod is declared with a base environment's machines and its own, and a later revision of the base reaches prod only through a revision of prod.

A pair runs in an environment when the environment holds its machine, so a machine does the same work in every environment that holds it, and two environments differ only in the machines they hold. An execution counts in an environment when the environment holds its machine or a revision of its machine, whether or not a pair is still in force. All environments read the one set of claims, so "commit A runs" is one claim, paired with prod's deploy machine and with beta's, each held by its own environment, and no environment holds claims of its own. A setting that tells two environments apart, such as a region, is in a machine's bytes, so a difference between environments is always a different machine.

The pairs are the one fold that shrinks, and only planning reads them. They form an observed-remove set: the `assign` events and the `unassign` events only grow, each `unassign` removes the `assign` events it names and no other, and an `assign` written on another branch at the same time survives the merge. So stores still converge by the union of their events, the log stays append-only, and every reading of truth stays monotone, since none reads a pair. A pair changes at the rate of intent: what worker runs what, and when, is a lease and the query a call to `reconcile` takes (Reconciliation), however fast it changes.

An environment's id is the SHA-256 of its encoding, in the one form every entry takes (A claim's parts): `environment <length>\0`, then a line `machine <machine hash>` for each machine in the order of the hashes. An interface may tag an environment, as `prod`, for a person to find it by; the tag is the interface's, and the store refers to an environment by its hash alone.

A person's accept counts in every environment that holds the person, as any machine's does, so a person declared into every environment with the base's machines accepts once for all of them. Accepting a claim by hand writes the person's execution, and a pair of the claim and the person when the person is to see the claim among the work pending for them. An environment's order beside another, such as beta before prod, is no part of either: each environment is a declaration of what should be so and by which machines, an accept in one forces nothing in another, and which one a person reconciles first is that person's.

#### Reconciliation and a what-if

The graph starts nothing. Reconciliation is the run of an environment's pending pairs at an event: each pending pair names a claim and a machine, and reconciliation starts that machine on that claim, one after another, until none is pending. Realizing and a what-if are reconciliation in two environments: one that holds machines that act on the world, so that a claim not yet accepted becomes accepted, and one that holds the what-if machine, paired with each claim to be supposed, and machines that only check. No environment that acts holds the what-if machine; that is the protocol of the people who make environments, as the what-if machine is no special machine but one that does nothing and exits 0.

In a what-if, the what-if machine accepts each supposed claim, the claims that rest on it become pending for the machines that check them, and the reading in the what-if's environment shows what the supposition leads to. The diff between that reading and the reading of the environment that acts is the what-if's result. A contradiction under the what-if is found by the one rule, and its provenance ends at the claim the what-if machine accepted. Every accept the what-if gains from a machine that only checks stands, on its exact claim, and counts in any environment that holds the same machine, so realizing the supposition later is one act.

A hospital asks what would follow if it prescribed aspirin to a patient on warfarin, with the NOT {the patient takes warfarin, the patient takes high-dose aspirin} in the graph and the pharmacy's interaction table paired with it:

| Step | In the what-if's environment | Accepted there | Reading |
|---|---|---|---|
| 0 | the pharmacist's accept of "the patient takes warfarin" counts | warfarin | nothing |
| 1 | the what-if machine accepts "the patient takes high-dose aspirin" | warfarin, aspirin | nothing: the NOT has no execution |
| 2 | every premise of the NOT is accepted, so its pair is pending, and the interaction table accepts it | warfarin, aspirin, the NOT | a contradiction |

The environment that acts never holds the what-if machine, so in it the aspirin is not accepted, and nothing is prescribed.

Where the world can be copied, as code can, a what-if may also be done in fact: in a copy of the world that holds a store of its own, such as a git worktree with its own store. A command opens the store nearest the directory it starts in, and a machine runs in the directory reconciliation started in, so the same machines act on the copy and accept in its store.

An act that cannot be repeated, such as a sent message or a deploy, is kept to once by the pending rule and by the machine. The pending rule's part is Praxis's: a pair whose machine has an execution on the claim is never pending again, so no claim that a machine ran on comes back to it, and a new claim, such as a claim built again, is the only new work. A run that is killed leaves no execution, so its pair is pending again once its lease lapses. The machine's part is its author's: a claim states what is so and never an instruction, so a machine that acts looks first and acts only when the claim is not yet true. Praxis cannot hold a machine to that, since the graph reads no statement and types no machine.

The ingest is an interface: plain language goes in, from a chat window or a stream, and it writes claims. It reads nothing out of the graph on its own, and no change runs it; reconciliation may hand it a machine's answer.

#### A change in the fleet

The example is a fleet whose size a person revises from 100 nodes to 10. In its graphs a rounded box is a claim with premises, and the calculator is the machine. The calculator is paired with each claim with premises, the person with the fleet's size, and the environment holds both. Reconciliation, which the person started, starts the calculator on each pending pair, and each of t0 to t3 is the event its sentence names.

At t0, before the change, every claim is accepted.

```mermaid
flowchart LR
  N["The fleet has 100 nodes"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 100,000"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["claim with premises: accepted by the calculator"]):::acc
  H["The fleet serves peak load"]:::acc
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 --> H
  classDef acc fill:#d4edda
```

Green is accepted.

At t1, the person revises "the fleet has 100 nodes" to "the fleet has 10 nodes" and accepts the revision. The claim that named the earlier claim is built again with the revision; the calculator's pair applies to it, its premises are accepted, and it has no execution, so it is pending. The claim it was built from is still current, since no revision of it is accepted yet, and concludes nothing, since its premise "the fleet has 100 nodes" is replaced. No claim beyond it is accepted any longer.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator, its premise '100 nodes' replaced"]):::acc
  K1b(["built again with '10 nodes': pending"]):::que
  C["Capacity is 100,000"]:::off
  P["Peak load is 60,000"]:::acc
  K2(["claim with premises: accepted by the calculator"]):::acc
  H["The fleet serves peak load"]:::off
  R --> K1
  K1 --> C
  N --> K1b
  R --> K1b
  K1b -.-> C
  C --> K2
  P --> K2
  K2 --> H
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
  classDef que fill:#fff3cd
```

Green is accepted, gray is not accepted, and yellow is pending. A dashed arrow is the conclusion of a claim that is not accepted.

At t2, the calculator runs on the pending claim and does not accept it, since 10 × 1,000 is not 100,000. From its answer, an interface writes "capacity is 10,000" as a revision of the conclusion, with the claim with premises that concludes it, a revision of the pending claim, and the calculator accepts that claim. The claim accepted at t0 now has an accepted revision, which replaces it. The next claim named the earlier capacity, so it is built again, and it is pending.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision, from the calculator's answer"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again with 'capacity is 10,000': pending"]):::que
  H["The fleet serves peak load"]:::off
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 --> H
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
  classDef que fill:#fff3cd
```

Green is accepted, gray is not accepted, and yellow is pending.

At t3, the calculator runs on that claim. 10,000 is below 60,000, so it does not accept the claim. From its answer, an interface writes the NOT of the capacity, the peak load, and "the fleet serves peak load", since the three are not all true, and pairs the calculator with it. When "the fleet serves peak load" was only ever a conclusion, it is no longer accepted, so the NOT's pair is not pending: the NOT has no execution, and the graph reports nothing. Nothing is pending, and the change has ended.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision, from the calculator's answer"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again: the calculator did not accept it"]):::off
  H["The fleet serves peak load"]:::off
  X(["the NOT of the three: no execution"]):::off
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 -.-> H
  C --> X
  P --> X
  H --> X
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
```

Green is accepted and gray is not accepted. A dashed arrow is the conclusion of a claim that is not accepted.

When the person has also accepted "the fleet serves peak load" by an execution of their own, it stays accepted from t0 to t3. Every premise of the NOT is then accepted, so its pair is pending, the calculator accepts it, and the graph reports a contradiction.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision, from the calculator's answer"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again: the calculator did not accept it"]):::off
  H["The fleet serves peak load: accepted by the person"]:::acc
  X(["the NOT of the three: accepted by the calculator"]):::acc
  Z["contradiction: reported, not stored"]:::bad
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 -.-> H
  C --> X
  P --> X
  H --> X
  X -.-> Z
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
  classDef bad fill:#f8d7da
```

Green is accepted, gray is not accepted, and red is the report of a contradiction.

| Claim | t0 | t3, a conclusion only | t3, also accepted by the person |
|---|---|---|---|
| The fleet has 100 nodes | accepted | replaced by its revision | replaced by its revision |
| Capacity is 100,000 | accepted | replaced by its revision | replaced by its revision |
| The fleet serves peak load | accepted | not accepted | accepted, in a contradiction |

#### A violation and its provenance

A violation is the one reading of something made worse, and a change is what it is read against: the graph before a change is taken as it reads, so every accepted claim is watched. A violation is a claim that the change made read worse in an environment: it was accepted, and now neither it nor a revision of it is accepted, or it is newly in a contradiction. A claim replaced by an accepted revision has changed and is no violation. One comparison of how each claim reads at the two events finds both. A contradiction is one reason a claim reads worse, and the violations between the empty log and an event are the contradictions at that event. An interface prints a violation plainly, as `violation: The fleet serves peak load`, with a line of reason, that the claim no longer follows or that it cannot stand with the claims named, and shows its provenance. A person may narrow what is shown to chosen claims.

Provenance follows premises downward: from a contradiction to its NOT's premises, and from a claim to the accepted claim that concludes it and on to that claim's premises, until every branch ends at a claim an execution accepted. For a claim newly in a contradiction, the provenance is the contradiction's, read at the later event. For a claim no longer accepted, it is the claim's own, read at the earlier event, where the claim was accepted. The cause of a violation is the revision that started the change, as against the revisions its work brings; at the earlier event it shows as the claim that revision replaced. The core finds the cause at the ends of the provenance. If a `revise` event between the two events made one of those claims, that claim is the cause. If such an event replaced one of those claims, its revision is the cause. The provenance also lists each claim with each machine that accepted it, so a person can follow a violation down to a claim and a machine. For the fleet, with the claim also accepted by the person, the provenance ends at four claims, and "the fleet has 10 nodes" is the revision the person made at t1.

```mermaid
flowchart TB
  Z["violation: The fleet serves peak load"]:::bad
  X(["the NOT of the three: accepted by the calculator"]):::acc
  H["The fleet serves peak load: accepted by the person"]:::acc
  P["Peak load is 60,000"]:::acc
  C["Capacity is 10,000: a conclusion"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  R["Each node serves 1,000 requests a second"]:::acc
  N["The fleet has 10 nodes: revised at t1"]:::chg
  Z --> X
  X --> H
  X --> P
  X --> C
  C --> K1
  K1 --> R
  K1 --> N
  classDef acc fill:#d4edda
  classDef chg fill:#fff3cd
  classDef bad fill:#f8d7da
```

Red is the violation, green is accepted, and yellow is the cause; each arrow runs from a claim to what it rests on. A contradiction does not single out any premise of its NOT. So the core returns one violation for each premise that was accepted at the earlier event. An interface prints the contradiction once, under one of those premises, and lists the others on its line of reason; the interface chooses which premise, and a person's narrowing can set it. When that claim was only ever a conclusion, its provenance at t0 runs through the capacity to "the fleet has 100 nodes", the claim the person's revision replaced, so the cause is the same.

#### What a person sees

The graph before a change is taken as it reads, so an interface shows nothing that is accepted and unchanged. A person speaks in plain language through the ingest and sees what a change disturbs, and never a premise, a conclusion, or a NOT. The three screens below are illustrations.

A what-if:

```text
> what if we cut the fleet to 10 nodes?

1 violation
  The fleet serves peak load
    cannot stand with: Capacity is 10,000 · Peak load is 60,000
    cause: The fleet has 10 nodes   (your what-if)

1 claim would change
  Capacity is 100,000  ->  Capacity is 10,000
```

The what-if, changed until no violation is left:

```text
> and if each node also served 8,000?

no violations

2 claims would change
  Capacity is 100,000  ->  Capacity is 80,000
  Each node serves 1,000  ->  Each node serves 8,000

1 claim not yet accepted in the world
  Each node serves 8,000   (your what-if)
```

The what-if made real:

```text
> do it

The fleet has 10 nodes        accepted by: the scaling machine, 14:02
Each node serves 8,000        not accepted: the load test exited 1
```

| Shown | Meaning |
|---|---|
| violations | what a change makes worse, each with its cause |
| claims that would change | what a change replaces by a revision |
| claims not yet accepted | the work still to do |
| contested claims | where machines disagree, each machine named |

Each line opens into its provenance, down to the machines, and under a what-if the what-if machine is among them.

#### Case studies

The same structure holds work in code and outside it. Each case below uses only the words above.

A NOT is written where an incompatibility is known before the work that would meet it:

| Field | NOT | Its machine | The contradiction arrives when |
|---|---|---|---|
| Law | {the firm represents A, the firm represents B}, A suing B | the conflict-of-interest check | intake accepts the second client |
| Medicine | {the patient takes warfarin, the patient takes high-dose aspirin} | the pharmacy's interaction table | the second prescription is accepted |
| Accounting | {Bob requested payment P, Bob approved payment P} | the separation-of-duties rule | Bob's approval is accepted |
| Calendars | {Alice is in New York at 3pm, Alice is in London at 3pm} | a calendar | the second booking is accepted |
| Capacity | {capacity is 10,000, peak load is 60,000, the fleet serves peak load} | a calculator | all three are accepted, as in the fleet |

Approvals are claims and people are machines, so the controls that matter need no gate, and the one that does not has no place:

| Practice | In Praxis |
|---|---|
| Separation of duties: the person who requests is not the one who approves | the NOT {Bob requested P, Bob approved P} |
| Dual control: two people both accept | two people paired with one claim, both held, both accepting |
| The same approval again in each environment | none: a person's accept counts in every environment that holds the person |

Shipping code is the same act in every environment. "Commit A runs" is one claim, paired with beta's deploy machine and with prod's, each held by its own environment, and with a health check held by both. In prod, the deploy machine accepts "commit A runs" when it has made it so, and the health check accepts it when it finds it so. When the two disagree, the claim is contested, and that is a broken release read directly, with no state of its own. The way back is a new claim that pins the release, such as "release 8 runs commit Z", and not a restatement of the earlier claim: restating "commit Z runs" gives that earlier claim, on which prod's deploy machine already has an execution, so its pair is not pending and nothing runs. A claim about the world that can become untrue again pins itself, as a premise pins the code at a commit.

A difference between two environments is always a difference in the machines they hold:

| Wanted | In Praxis |
|---|---|
| A load test in staging and not in prod | prod does not hold the load tester |
| A deploy to us-west and to us-east | two deploy machines, the region in each one's bytes |
| A deploy in two waves | one call of `reconcile` with a query for the first wave, and a later call for the second |
| A scanner that runs on a claim in beta and not in prod, while prod holds the scanner for other claims | a second scanner, whose bytes skip that check, held by prod |

Work across a company is the same graph, with people among its machines:

| A tracker's notion | In Praxis |
|---|---|
| A ticket | a claim |
| Blocked by | a premise |
| Assignee | a pair of the claim and the person |
| To do, in progress, done | pending, leased, accepted: read, never set |
| Assigned to me | the pending pairs whose machine is my key |
| A board | a query, read in an environment |

Dispatch by hand and dispatch without end are one call. A person reads `at (event, environment)`, the pending pairs and a what-if's diff, as a plan is read before it is applied, and then reconciles at that event with a query of one claim or a selection. A process that works without end calls `reconcile` with the query `*` each time events arrive, as a controller reconciles in a loop. Neither puts a schedule in the log.

### The log

The log holds every event, each naming the event or events it follows, and nothing in it changes. Its events are a closed set, each one act named in the imperative present:

| Event | Records |
|---|---|
| `claim` | a claim's entry, once: an entry already among the events it descends from gives its id and writes nothing |
| `revise` | an entry and the entry it is a revision of: two claims, two machines, or two environments. For a claim, each claim built again is a `claim` event and a `revise` event of its own, in the same act |
| `execute` | an execution |
| `assign` | a pair: a claim and a machine |
| `unassign` | the `assign` events whose pairs it removes |
| `declare` | an environment's entry, once, as `claim` writes a claim's |

The log refuses a claim whose parts break a claim's shape (A claim's parts), a premise or a conclusion that is no claim, a pair whose claim is no claim, an `unassign` that names an event that is no `assign`, a revision of an entry by itself, and a revision across kinds. A hash's kind is read from the events: a claim is a hash that a `claim` event made, an environment one that a `declare` event made, and a machine one that a pair, an environment, an execution, or a revision of a machine names. A machine's bytes enter the CAS in the act that first names the machine. One act writes its events in one transaction, and an act that writes several events chains them, each naming the one before.

An event is an entry, in the one form every entry takes (A claim's parts): `event <length>\0`, then a line `parent <event id>` for each event it follows in the order of the ids, a line `act <word>` that names its kind, `claim`, `revise`, `execute`, `assign`, `unassign`, or `declare`, and one line for each hash the act records, in an order the act fixes. Its id is the SHA-256 of that form, so one event is one event in every store, and an `unassign` names the `assign` events it removes by their ids. The log holds the CAS's hashes and never reads the CAS. `at` reads an event and every event it descends from, in order, and the core reads everything else from that sequence and the live state.

### The lease

A lease is a mutex on one claim and one machine, with one holder and no roles. Two machines can work on one claim at once, each under its own lease, and one execution counts in every environment that holds its machine, so a pair runs once however many environments hold its machine. A lease's holder is a worker. Reconciliation takes a short lease before it starts a machine, renews it while the machine works, and releases it at the machine's end, so a dead runner's lease lapses within one renewal period, on the store's one clock and on any host. Reconciliation alone takes, renews, and releases a lease, as steps of each machine it starts, and no function of `core` offers them apart.

Each lease taken on a claim and a machine carries a number that only grows, a fencing token: "a fencing token is simply a number that increases (e.g. incremented by the lock service)" [1]. The resource a machine acts on checks the token, since "this requires the storage server to take an active role in checking tokens, and rejecting any writes on which the token has gone backwards" [1]. The log never checks it: every execution with an exit code is recorded, whatever became of its lease. How the token reaches a machine is decided when a resource that checks one exists.

A run that is killed is no execution, since it has no exit code: nothing records it, no state names it, and its claim reads as a claim nobody ran. The lease serves planning, the avoiding of work done twice, and truth needs none. Executions only accumulate, so any number of workers may run on one claim with no lease: every execution stands, a disagreement reads as contested, and an environment says which executions count. A lease, or an authority that assigns claims (Many stores), keeps the cost of the same work from being paid twice, and whoever runs reconciliation chooses to hold one or not. Without one, an act may be done twice, and that is accepted.

## The CAS

The CAS holds bytes named by their SHA-256, written as 64 lowercase hex digits. Storing bytes already stored changes nothing, and nothing in the CAS changes. The CAS knows no claim and no machine. A blob is bytes: there is no manifest and no tree format. A machine's bytes, a context, a trace, and an answer are blobs.

## Machines

A machine is one command: its bytes, named by their hash, which reconciliation runs from the CAS with no arguments.

| Channel | Carries |
|---|---|
| stdin | the claim's context |
| stdout | the answer |
| stderr | the trace |
| exit code | 0 accepts the claim; any other code does not |

A machine is an oracle. An LLM wrapped in a script, a compiler, a proof checker: each is a machine, and what it calls and how is the script's. A machine that checks the world and a machine that acts on it are both machines, told apart by nothing in Praxis: each is its bytes, its pairs say which claims it works on, and the environments that hold it say where it runs. A person is one more machine. A machine names every setting of its run in its own bytes, so a change to a setting makes another machine. A machine runs in the directory reconciliation started in. It leads its own process group, reads its whole input on stdin, and prints its answer on stdout and its trace on stderr. When it exits, whatever it left in its group is killed, so a machine has no side channels. A machine has no Praxis access and writes nothing to the graph, which its process's isolation holds.

| Outcome | End |
|---|---|
| exit 0 | an execution that accepts |
| any other exit | an execution that does not accept |
| a signal | no execution |
| the time limit | SIGTERM to the group, then SIGKILL after a grace; no execution |

### An execution's record

An execution is an `execute` event, and it holds:

| Part | Holds |
|---|---|
| `id` | the hash of the execution's encoding (Executions and accepted) |
| `machine` | the hash of the machine's bytes, or of a person's public key |
| `context`, `trace`, `answer` | the hashes of what it read on stdin, wrote on stderr, and wrote on stdout |
| `code` | its exit code |
| `time` | UTC, ISO 8601, millisecond precision |

While a machine works, each piece of its stderr enters the store as it arrives, live state under its lease, so a reader that comes late reads from the start and then follows. Joined, the pieces are the execution's trace, which the CAS holds whole once the machine ends.

A person's execution is an execution too. Its machine is the person, named by the hash of the person's public key, so a person keeps one identity across every interface and every build of Praxis. The key is one the person already holds: an interface reads it once, at its boundary, from the person's SSH agent or SSH files, as git reads a signing key, and the store keeps the hash alone; the interface the execution came through is no part of its machine. Its context is the claim's; its trace and its answer are the text it gives, which may be empty; it takes no lease.

A trace's format is its machine's, and Praxis reads none. A machine whose command writes a format renders it in its own script, so its trace is text a person reads, and an interface shows a trace's bytes as the machine wrote them.

### Context

```text
context = record("statement", the claim's statement)
          for each premise, in the order of the ids:  record("premise", its statement)
          with a conclusion:  record("conclusion", its statement)
record(key, value) = key " " byte-length(value) "\n" value "\n"
```

A length, not a delimiter, ends each value, so the form is total over any bytes. The records include no id, because a machine cannot reach Praxis and could do nothing with one. The context holds statements only.

## Reconciliation

### Pending pairs

A pair is pending in an environment at an event when the pair is in force up to that event, the environment holds its machine, the claim it applies to, at its latest revision up to that event, has every premise accepted in that environment, and the pair's machine has no execution on that claim. Pending is a reading of the log, as accepted is, and nothing writes it. A pending pair under a live lease is leased. A run that is killed leaves no execution, so its pair is pending again once its lease lapses. A person's execution takes no lease, and it ends its own pair's pending as any execution does.

### Its steps

`reconcile (event, environment, query)` is the only path that starts a machine, and it starts only pairs whose claims are in the query's value: one claim, a person's selection, or `*`.

1. Read the pending pairs of the environment at the event and the live leases at once. Take a pending pair whose claim is in the query's value and that has no live lease. If there is none, stop.
2. Build the claim's context, and store it in the CAS.
3. Take the lease of the claim and the machine.
4. Start the machine's bytes on the context, renew the lease while the machine works, and store each piece of its trace as it arrives.
5. On an exit code, store the trace and the answer in the CAS and write the `execute` event after that event, on its branch. On a signal or the time limit, write nothing.
6. Release the lease, and go to 1.

The readings do not depend on the order of the executions (Executions and accepted), so reconciliation takes pending pairs in any order. After a machine that does not accept, it continues. Each pass reads the log again, so a pair that an execution makes pending also runs. Reconciliation returns each claim and machine it started, with how the machine ended. Reconciliation never starts by itself. It is a process of its own that belongs to no interface and outlives whatever started it; an interface that starts it reads nothing back from it and sees its work through the store.

Hand dispatch and continuous dispatch are the same call. A person reads `at (event, environment)`, the pending pairs and a what-if's diff, and then reconciles at that same event with a query of one claim or a selection; the event fixes exactly what was read, since events written after it are outside the call. Continuous dispatch calls `reconcile` with the query `*` again as events arrive. When to call, and how much, belongs to whoever calls.

## Many stores

Praxis is many stores that sync, not one store with many workers. One store is the case of one, and one source of truth remains possible under many stores. Two stores sync by the union of their events, and since each event names the events it follows, the union keeps every branch of both. Sync is designed in outline only.

Praxis supports central planning and decentralized competition under the same rules of the graph. Under central planning, an authority gives each pending pair to a worker by a lease, which is scheduling and changes as fast as work does, and a worker is kept off a claim by never holding it: the authority leaves the claim out of the worker's stored graph. The lease's fencing token lets the resource a machine acts on refuse a worker whose lease another has since taken (The lease). Under competition, workers run on one claim with no lease, every execution stands, and an act done twice is accepted. The rules of competition are not designed.

Trust resolution, the reading of entries from stores that conflict, is open, and assumed to work.

## The query

### Grammar

```text
query    = set | "(" "sort" key set ")"
key      = "created" | "(" "topo" relation ")"
set      = "*" | literal | name
         | "(" "union" set set ")" | "(" "intersect" set* ")"
         | "(" "minus" set set ")" | "(" "image" relation set ")"
         | "(" "match" literal ")"
relation = name | "(" "converse" relation ")" | "(" "closure" relation ")"
literal  = '"' (any character but '"' or '\', or '\' then any character)* '"'
name     = [a-z] [a-z0-9-]*
```

Printing a term and parsing the text give back the term. A parse error names what the grammar expected, what it found, and the character offset.

### Semantics

| Term | Value |
|---|---|
| `*` | every claim |
| `"px-17"` | the claim with that number in this store, or with that id; ∅ if none has it |
| a name | the set the graph names |
| `(union A B)`, `(minus A B)` | A ∪ B, A ∖ B |
| `(intersect A B …)` | A ∩ B ∩ …, any number of terms; `*` is its identity, so `(intersect)` is every claim |
| `(image R S)` | everything one step of R reaches from S: `{y : x ∈ S, (x, y) ∈ R}` |
| `(converse R)` | R reversed: `{(y, x) : (x, y) ∈ R}` |
| `(closure R)` | R followed one or more times: the least transitive relation containing R |
| `(match "text")` | the claims whose id, `px-N`, or statement contains the text, ignoring case; a statement is read as UTF-8, with invalid bytes replaced |

A query's value is a sequence. A set's is its claims in creation order. A sort is outermost and takes one set:

| Query | Sequence |
|---|---|
| a set, `(sort created S)` | S in creation order |
| `(sort (topo R) S)` | S with each claim before every claim of S that `(closure R)` reaches from it, so a claim S leaves out still carries the order; ties in creation order; on a cycle, the oldest claim left first |

The graph that `at` returns interprets the names: the claims, and each named set and relation. The claims are the current claims at the graph's event, read in its environment, so `*` and every query leave out a replaced claim, which is read at an earlier event or by its id. The sets are `accepted`, `contested`, `contradiction` (each premise of an accepted NOT whose premises are all accepted), `pending`, and `leased`; the relations are `premise`, `conclusion`, and `revision`, each read claim to other. An interface adds named sets of its own to the graph before it queries it; the graph's named sets are data, and that is the plugin seam. A name the graph lacks is an error.

### Derived vocabulary

| Reading | Query |
|---|---|
| premises of x | `(image premise "x")` |
| the claims that name x as a premise | `(image (converse premise) "x")` |
| the conclusion of x | `(image conclusion "x")` |
| the claims that conclude x | `(image (converse conclusion) "x")` |
| not accepted | `(minus * accepted)` |
| claims with premises | `(image (converse premise) *)` |
| NOTs | `(minus (image (converse premise) *) (image (converse conclusion) *))` |
| pending and not leased | `(minus pending leased)` |

Aliases come after the primitives, as ergonomics.

## Interfaces

Each interface translates its own protocol into `core`'s functions and reaches nothing past `core`: a person's keys, an LLM session's tool calls, a script's arguments. Every write is one of the log's events, so the log's refusals hold for every interface. A claim is named by its `px-N` or by its id in each of them, and every function of `core` that takes a claim takes either. An interface's own state, such as a person's selection of claims, its tags for environments, and the event it last read, belongs to the interface and enters no store; every write an interface makes names that event as its parent. The interfaces that serve a person who is present take no lease. A store with no environment reads no claim as accepted and has no pending pair, and nothing in `core` declares one: an interface offers to declare a first environment from the machines the person picks, the person among them.

`core`'s functions are the acts and reads this file names, each whole and callable alone:

| Function | Takes | Gives |
|---|---|---|
| `open` | where the store is | the store |
| `claim` | a statement, or premises and a conclusion | the claim |
| `assign` | a claim, and a machine by its hash or its bytes | the pair |
| `unassign` | the `assign` events to remove | — |
| `declare` | machines, by hash or bytes | the environment |
| `revise` | a claim's parts and the claim it revises; a machine's bytes and the machine it revises; or an environment's machines and the environment it revises | the revision |
| `execute` | a claim, the person, an exit code, and an answer: a person's execution | the execution |
| `reconcile` | an event, an environment, a query, the worker, the time limit, and a clock | each claim and machine it started, with how the machine ended |
| `at` | an event and an environment | the graph at that event in that environment: each current claim with its parts, its `px-N`, and how it reads; the revisions, executions, and pairs of each claim; the pending pairs and the leases; and the named sets and relations a query reads, all read at once |
| `query` | a graph and a term | a sequence of claims |
| `diff` | two graphs | the violations, each with its provenance and its cause |
| `trace` | an execution, or a claim, and a writer | given an execution, its whole trace from the CAS; given a claim, the trace of its last lease from the start, followed while that lease is live |

A store is found as git finds `.git`: a command opens the nearest store up from the directory it starts in, and with none, the home directory's. Each command reads its environment variables, its directory, and its arguments once, at its boundary, and hands the paths down; no function below the boundary reads them.

## Not in Praxis

| Absent |
|---|
| Human approval gates |
| Counterparts to linters, typesetting, and toolchains: Praxis calls them as machines |
| s-expressions outside the query |
| Context files, folders, a workspace lifecycle, `publish` |
| Git or any version control inside Praxis |
| CAS manifests and file trees |
| Capability tokens and roles |
| A state machine over steps, or a queue that an act writes |
| Reconciliation that starts on its own |
| A mode on a machine: a mark that it acts, or that it only checks |
| An environment named in a claim, or claims that belong to one environment |
| A pair that names an environment, or a machine that does different work in two environments that hold it |
| A condition on a pair: a pair is a claim and a machine and nothing more |
| A branch head, or any name for a line of the log, held by the store |
| A worker, or a schedule of who runs what, held in the log |
| An order of environments, such as beta before prod, held by Praxis |
| An event added for one reading |
| A claim's material, or its projections: a rendering of claims is no part of the graph |
| A trace's format read by Praxis: a machine renders its own trace |
| A file, folder, or configuration of a store kept by hand |
| A name that finds a machine, a claim, or an environment, beside its hash and a store's `px-N` |
| The log reading the live state |
| A second door into `core` beside its functions |
| A function of `core` that is a step of another, such as taking a lease, or reading the log apart from the graph at an event |
| A second path that starts a machine beside the pending pairs |
| An interface that reaches another |

---

## Sources

[1] [Kleppmann, "How to do distributed locking"](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html)
[2] [Lecture notes on truth maintenance systems](https://cis.temple.edu/~giorgio/cis587/readings/tms.html)
[3] [Hellerstein and Alvaro, "Keeping CALM: When Distributed Consistency Is Easy"](https://arxiv.org/abs/1901.01930)
