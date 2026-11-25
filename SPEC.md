# Praxis

Praxis is the language of knowledge and work. Its graph is made of claims. A claim is a proposition and a task at once: an entry of a statement, premises, and at most one conclusion, named by the hash of that entry. The graph reads no statement, so a statement's language is its machine's, and the language that is Praxis's own is the structure of claims and what is derived from the executions on them. A machine is one command: it reads a claim's context on stdin, writes its answer on stdout and its trace on stderr, and exits 0 to accept the claim. An execution of a machine on a claim is the one act, and every execution is recorded. A claim is accepted when an execution accepted it, or when it is the conclusion of an accepted claim whose premises are all accepted. A claim is contested when the executions on it disagree, and the graph reports a contradiction while a claim with premises and no conclusion is accepted together with every one of its premises. No entry changes: a change is a revision, the log orders every event, the graph at any event can be read again, and the diff of two such graphs shows what a change left no longer accepted. A person queues claims, and reconciliation hands each queued claim to a machine, one at a time. Every read is a query, an s-expression whose value is a set of claims. Three interfaces, a TUI for a person, an MCP server for an LLM session, and a CLI for scripts, translate their protocols into the same core functions. A store is one SQLite file in a `.praxis/` folder, the code is Rust, and Praxis stores bytes only.

This file is the design. It overrides the `praxis-*` documents in djs's `artifacts/`, which are history. A decision lands as an edit to this file, in the same commit as any code it changes; the decisions are listed at the end. The claims and executions of the first paragraph are built (PD90), and every section describes the code as it stands. A thing decided and not built is marked so where it is described.

```mermaid
flowchart TB
  subgraph binary["the binary praxis"]
    tuiC["praxis tui: a person"]
    mcpC["praxis mcp: an LLM session"]
    cliC["praxis enqueue, diff: scripts"]
    workC["praxis work: reconciliation's process, no interface"]
  end
  surface["core's ten functions: open, claim, revise, execute, enqueue, reconcile, at, query, diff, trace"]
  db[("one SQLite file: the log, the queue, the lease, the CAS")]
  proc["machine: one command, a subprocess"]
  tuiC --> surface
  mcpC --> surface
  cliC --> surface
  workC --> surface
  tuiC -. "W starts" .-> workC
  surface --> db
  surface -- "stdin: context; stdout: answer; stderr: trace; exit code" --> proc
```

Each solid arrow is a call; the dashed arrow starts a process, which the TUI reads nothing back from.

| Area | Status | Code |
|---|---|---|
| Core's surface: ten functions, the query's lexer, and the one error | built | [`lib.rs`](core/src/lib.rs) |
| The store: `open` and its machines folder | built | [`store.rs`](core/src/store.rs) |
| Graph: the log of `claim`, `revise`, and `execute`, a claim's id by hash, a claim named by its `px-N` or its id, the claims built again on a revision, the queue | built | [`graph.rs`](core/src/graph.rs), [`schema.sql`](core/src/schema.sql) |
| CAS | built | [`cas.rs`](core/src/cas.rs) |
| Standing: `at`, the graph at a point, read in one transaction, with accepted, contested, contradiction, the queue, the leases, and the machines; `diff`, the violations, their provenance and their cause | built | [`standing.rs`](core/src/standing.rs) |
| Executions: a person's `execute`; `reconcile`, which takes the lease, starts the machine, writes its trace as it arrives, and records its execution; `trace` | built | [`execution.rs`](core/src/execution.rs), [`context.rs`](core/src/context.rs) |
| Query | built | [`query.rs`](core/src/query.rs) |
| Many stores (PD65) | decided; one store built | — |
| The what-if machine's script (PD80, PD93) | built | [`what-if`](machines/what-if) |
| An environment, the reading "rests on a contested claim", the ingest (PD75, PD78–PD80) | decided, not built | — |
| The declared `claude` machine script (PD88, PD91) | built | [`claude-vanilla`](machines/claude-vanilla) |
| A lease that reconciliation renews (PD89) | decided, not built | — |
| The binary `praxis`: five commands, one table | built | [`main.rs`](src/main.rs) |
| TUI, `praxis tui` | built; its keys, words, and layouts are candidates | [`tui.rs`](src/tui.rs) |
| MCP, `praxis mcp`, with its protocol, `Query` and `Mutation` | built | [`mcp.rs`](src/mcp.rs) |
| CLI: `praxis enqueue`, `praxis diff` | built | [`cli.rs`](src/cli.rs) |
| Reconciliation's process: `praxis work` | built | [`work.rs`](src/work.rs) |
| A trace a person reads: `claude-vanilla` renders its own events | built; its look is a candidate | [`claude-vanilla`](machines/claude-vanilla) |

## Principles

| Principle | Rule | Decision |
|---|---|---|
| Bytes only | Praxis stores, hashes, and hands on the bytes a machine prints. Files, repositories, and version control belong to the machines. Praxis is publishable without djs. | PD17 |
| No approval gates | No human gate stands between an execution and its accept. | PD2 |
| A machine is a judge | A machine is any oracle: a person, an LLM, a compiler, a proof checker. Its execution on a claim accepts the claim when it exits 0. | PD32, PD73 |
| The promise | Praxis represents what machines judged, never the world itself. A claim is accepted only because an execution accepted that exact claim, or because it follows from accepted claims. Every execution is kept forever, and the graph says nothing beyond that. | PD84 |
| Each object in its own shape | An event's detail is typed tables; configuration is arguments; a machine's context is length-prefixed records; a machine is a command; a query is an s-expression. | PD4, PD14, PD19, PD41 |
| Extractable, flat | No path leaves `praxis/`. Praxis is two crates: `core`, whose modules are private behind its ten functions, and the binary `praxis`, whose interfaces import `core` only and name no other interface. In `core`, the CAS names nothing of `core` but its error, and the graph never names the CAS. | PD8, PD9, PD94, PD96 |
| Fix forward | The log only grows. A correction is a new event beside the old one. | — |
| Derived or asked | A choice is derived from a source or a need, or asked. No constant without a derivation; no code without a caller. | — |

## The graph

### Claims

Built (PD66–PD85, PD90), but for an environment, the reading "rests on a contested claim", the ingest, and sync, each marked where it is described.

#### The words

Each word below names one thing, in this file and in every interface. A thing with no word here is described in these words and takes no noun of its own (PD76).

| Word | Meaning |
|---|---|
| entry | a claim or an execution, named by the hash of its bytes |
| claim | an entry of a statement, premises, and a conclusion: a thing that is true or false |
| statement | a claim's bytes, which machines read and the graph does not |
| premise | a claim that another claim names as an input |
| conclusion | the claim that a claim with premises names as its output |
| NOT | a claim with premises and no conclusion: its premises are not all true |
| machine | a command that runs on one claim (Machines) |
| execution | one run of a machine on one claim, recorded |
| an accept | an execution that exits 0 |
| accepted | an execution that counts exited 0 on the claim, or the claim follows |
| follows | a claim follows when it is the conclusion of an accepted claim whose premises are all accepted |
| rests on | a claim rests on another when it would not be accepted if the other were not |
| contested | the executions on the claim disagree: one exits 0 and another does not |
| contradiction | accepts that cannot all stand: a NOT is accepted, and so is every one of its premises. It arrives with the accept that completes them, the graph reports it, and it is never an entry; each of those premises is in the contradiction |
| log | the ordered record of every event, in which nothing changes |
| event | one row of the log, named in the imperative present: `claim`, `revise`, or `execute` |
| revision | a claim that replaces an earlier claim |
| replaced | a claim is replaced by its revision: at once when the claim is not accepted, and otherwise when a revision of it is accepted |
| current | a claim that is not replaced |
| change | one revision and the work it starts |
| the graph at a point | every claim in the log up to one event, each at its latest revision |
| standing | what a claim reads at a point: accepted or not, contested or not, in a contradiction or not |
| diff | the claims whose standing differs between two points |
| violation | a claim whose standing a change made worse: it was accepted and neither it nor a revision of it is now, or it is newly in a contradiction |
| provenance | the claims a claim rests on, followed down its premises to the claims an execution accepted |
| reconciliation | the run of the queue: each entry names a claim and a machine, and that machine is started on that claim, until the queue is empty |
| environment | a set of executions that count, named by its user |
| the what-if machine | a machine that does nothing and exits 0; its executions count only when a query counts them |
| ingest | an interface that takes plain language and writes claims |

There is one kind of claim. "A claim with premises" and "NOT" say which of a claim's parts are filled, and no part of a claim says which it is. A machine's trace is its stderr (Machines), and provenance is the word for the path from a claim to what it rests on. Truth maintenance systems hold the same structure under other names: [lecture notes on the field](https://cis.temple.edu/~giorgio/cis587/readings/tms.html), read 2026-11-18 by a web-fetch agent, say "A justification node has inputs from sentence nodes, its premises or justifiers, and has output to a sentence node, its conclusion or justificand." Praxis keeps its own words, and "a claim with premises" stands where that field says "justification" (PD76).

#### A claim's parts

A claim is an entry of three parts (PD72):

| Part | Holds | Read by |
|---|---|---|
| statement | bytes | machines only |
| premises | a set of claims, possibly empty | the graph |
| conclusion | one claim, or none | the graph |

The graph reads no statement: a language exists only once a machine reads a claim. A claim's id is the SHA-256 of its entry's encoding, which is, as a git object's is, a word that says the entry is a claim, its length, and its content: `claim <length>\0`, then a line `premise <id>` for each premise in the order of the ids, a line `conclusion <id>` when the claim has one, a blank line, and the statement (PD90). So one entry is one claim in every store, and two claims with one statement and different premises are two claims. A store also numbers its claims `px-N`, to find one by; only the hash crosses stores. A claim carries no time: time belongs to the executions.

| Premises | Conclusion | The claim states |
|---|---|---|
| none | none | its statement |
| one or more | one | that its premises give its conclusion |
| one or more | none | that its premises are not all true |
| none | one | nothing: it is refused, since it would mean only that its conclusion is accepted |

A claim with no premises has a statement, and an empty one is refused. A claim with premises has an empty statement (PD73): its premises and its conclusion, or the lack of one, are all it states, so words beside them would make one claim two. One set of premises with one conclusion, or with none, is one claim in every store.

#### Premises and a conclusion

A claim with premises states that its premises give its conclusion. What it states is itself true or false, so it is a claim, and it does three things a binary edge cannot (PD73):

| It | Example |
|---|---|
| groups its premises, so AND differs from OR: "c needs a and b" and "c needs a or b" are the same two edges (PD66) | AND is one claim, {a, b} ⇒ c; OR is two, {x = 2} ⇒ x² = 4 and {x = −2} ⇒ x² = 4 |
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

Prolog takes a rule as given; Praxis takes a claim with premises as a claim a machine accepts. A claim with premises is no proof: a proof is a machine's work, which shows that the premises give the conclusion.

The move from an accepted claim and its accepted premises to its conclusion, modus ponens, is the graph's, and modus ponens is no claim: a claim for it would need another claim to apply it, without end.

| Connective | In Praxis | Example (`home-p55`) |
|---|---|---|
| AND | the premises of one claim | {px-136, px-137, px-138} ⇒ px-135 |
| OR | two claims with one conclusion | {px-124 … px-128} ⇒ px-123, by parity; px-129, {px-120, px-124} ⇒ px-123, by factorization |
| NOT | a claim with premises and no conclusion | {px-130, px-133} |

A claim has at most one conclusion: "the premises give c₁ and c₂" is two claims, so each meaning keeps one form, and "the premises give c₁ or c₂" would make neither accepted and leave two least answers in place of one. A conclusion has no premises of its own: {a} ⇒ ({b} ⇒ c) is {a, b} ⇒ c.

Two properties hold by construction, and nothing checks or refuses a cycle (PD72):

| Property | Holds by |
|---|---|
| Shape: each claim with premises is a Horn clause, with one conclusion or none | the entry's three parts, and a conclusion's own premises, which must be none |
| Well-foundedness: every accepted claim has a finite derivation that ends at accepts | accepted being the least fixpoint of the accepts under the rule above |

A loop of claims, (1) ⇒ (2) ⇒ (3) ⇒ (1), states an equivalence: nothing on it is accepted unless a claim on it is accepted another way, and then each carries it to the next.

`premise (claim, premise)` and `conclusion (claim, conclusion)` are read from each claim's entry, a row per premise and per conclusion: each is a view over the log's detail tables, as `revision` is, so no table is rebuilt from the log (PD90). A claim that is some claim's conclusion may also be accepted by an execution on it.

Each arc of a system design is a claim of its own (PD69), such as writes(runner, token) in px-135's lease, so each arc is accepted, revised, and a premise as any claim is, and a machine checks it apart from the design's other arcs. The words of a statement are read by machines only, so one set of bytes is one claim whichever interface writes it: a precise statement is its author's work, checked by machines, not reconciled after the fact (PD72). A system design rests on a library of claims made before it, about servers, hardware limits, distributed messaging, and the speed of light, which its claims reach as premises.

#### A NOT and a contradiction

A NOT is a claim with premises and no conclusion, and it states that its premises are not all true. Nothing else sets it apart: its statement is empty, as every claim with premises has it, and a machine accepts it as it accepts any claim. One invariant is asked of the graph: its accepted claims can all be true together, so no NOT is accepted with every one of its premises. A contradiction is that invariant broken (PD75). It comes from accepts and from nothing else: it arrives with the execution whose accept leaves a NOT and every premise of that NOT accepted, and until that accept is made the graph holds no contradiction to be found. The graph reports it; it is never an entry and has no structure of its own. One NOT stands in both graphs below, and only what is accepted differs.

```mermaid
flowchart LR
  A["The mutex is a file lock on one kernel"]:::off
  B["Praxis may manage a fleet of machines"]:::acc
  N(["{A, B}, no conclusion"]):::acc
  A --> N
  B --> N
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
```

Green is accepted and gray is not accepted. The NOT is accepted, one premise is not, and the graph reports nothing: the NOT records why the file lock was not taken up (`home-p55`, px-130 and px-133).

```mermaid
flowchart LR
  A["The mutex is a file lock on one kernel"]:::acc
  B["Praxis may manage a fleet of machines"]:::acc
  N(["{A, B}, no conclusion"]):::acc
  R["contradiction: reported, not stored"]:::bad
  A --> N
  B --> N
  N -.-> R
  classDef acc fill:#d4edda
  classDef bad fill:#f8d7da
```

Green is accepted and red is the report; the dashed arrow marks that the report is no entry. An accept of the file lock has arrived, every premise is now accepted, and the invariant is broken.

A contradiction takes nothing from what is accepted, and no state is false. No entry withdraws, voids, or discounts an accept: every entry is a best attempt at truth, and Praxis reads each as it stands (PD74). A machine that finds a claim c untrue accepts the NOT of c, the claim with the one premise c and no conclusion, so `reject` goes (PD73). A person answers a contradiction by adding entries: a revision of a premise, or an execution on the NOT that does not accept it.

#### Executions and accepted

An execution is one run of a machine on one claim: the claim's context on stdin, the machine's answer on stdout, its trace on stderr, and its exit code (Machines). An execution that exits 0 is an accept, and there is no other act (PD73). A machine is any oracle: a person, an LLM, a compiler, a proof checker. No judge stands apart from the machine, and each accept carries its machine. A person is a machine (PD32), and an accept by hand is the person's execution, exiting 0.

A claim is accepted when an execution that counts accepted it, or when it is the conclusion of an accepted claim whose premises are all accepted. Which executions count is the query's choice: accepted is derived from the executions the query gives, so a claim is accepted relative to those executions, never absolutely. Praxis ranks no machine above another by its kind, since a machine's kind is its user's meaning (PD74). How a claim is accepted, by which machines or from which premises, is data that an interface shows. Followed down through premises, a conclusion ends at the accepts it rests on, such as a person's for a hypothesis (P ≠ NP), a proof checker's, or an LLM's.

A claim is accepted for one of two reasons, and only the second can stop:

| Reason | Stops when |
|---|---|
| a machine ran on the claim and exited 0 | never: no entry withdraws an accept |
| the claim follows | one of the premises is replaced by a revision, so the claim that concludes it no longer has all its premises accepted |

No machine inspects a claim that only follows, and no machine withdraws anything when it stops following: the accept of the claim with premises stands, and the premise under it is replaced. Not accepted means that no machine accepted the claim and that it does not follow; it never means false. Premise and conclusion are what a claim is to another claim, and one claim is both: the conclusion of one claim and a premise of the next, or of a NOT. A claim that names another changes nothing in it.

An execution is an entry, and its id the SHA-256 of its encoding, as a claim's is: `execution <length>\0`, then the lines `machine`, `claim`, `exit`, `answer`, and `time`, each with its value, the machine and the answer by their hashes (PD90). The log holds three events, each named in the imperative present (PD81, PD82): `claim` records a claim's entry, `revise` records a claim and the claim it is a revision of, and `execute` records an execution (The log). The log refuses UPDATE and DELETE, and every reading of the graph is a replay of it. Events are ordered by the log, never by the clock, whose time is data. The queue and the lease are live state outside the log. Two stores sync by the union of their events; for that, each event names the event before it, as a commit in git names its parent, and `seq` is one store's reading of that order. Sync is not built.

A machine's context holds statements only (PD70): those of the claim, its premises, and its conclusion, never a proof, since a claim is used through its statement, as a theorem in Lean is. A machine works on a claim before its premises are accepted, since work is built on premises that may never be, such as P ≠ NP; a conclusion is accepted only once they are. Reconciliation starts every queued entry whose claim and machine have no live lease. It does this even when the claim is already accepted, because every machine queued on a claim should run (PD90). Reconciliation accepts nothing of its own: each execution that exits 0 is an accept (PD73). A context never holds a proof, and an entry never changes. "Run" is a word the interfaces use for a machine's work on a claim; the core does not use it (PD71).

#### Contested

A claim is contested when the executions on it disagree: one exits 0 and another does not (PD75). Contested is read from the executions alone, and no claim records it. Executions on a claim and on its revision are executions on two claims. A contradiction is a separate reading, from an accepted NOT and its premises: a claim may be contested with no NOT that names it, and a contradiction may stand among claims on which every execution exited 0. An execution that does not exit 0 states only that its machine did not accept the claim, which is less than a NOT. Every execution stands forever, on the exact claim it names, and no reading picks a latest one (PD83). What a truth depends on is a premise: "the tests pass" is the conclusion of a claim whose premise is "the code is at commit A", and the test machine exits 0 on that claim. When the code changes, the premise is replaced by a revision and the conclusion no longer follows, while the execution stays true of commit A. A claim with no premises that a machine accepts stays accepted, so a statement that does not pin itself is its author's work to make precise. No reading compares machines, so a machine's name is data on the event, for the queue and for a query that chooses which executions count.

A claim reads one of three ways: not accepted; accepted; or accepted and resting on a contested claim, when it would not be accepted if the contested claims were not. Resting on a contradiction is read the same way from the premises of each contradiction, and is a second reading beside the first. An interface shows, from any claim, the contested claims and the contradictions it rests on, with the machine of each execution, so that a person judges at the exact place. Praxis makes no such judgment.

#### Truth over time

A claim's statement, premises, and conclusion are part of its hash, so they are fixed when it is made (PD68), and a change is a new claim. `revision (claim, of)` reads "claim is a revision of `of`", after W3C PROV's `wasRevisionOf`: every edit is a `claim` event and a `revise` event, which the `revision` view reads, and the earlier claim keeps its accepts. A premise is pinned: a claim whose premise is revised still names the premise it was made with. A revert is allowed: restating an earlier claim's entry gives that earlier claim, and the revision back to it is ordered after the one away from it (PD72). `revision` stays outside premises and conclusions. Knowledge grows by new claims and by revisions, and nothing is changed in place.

A point in time is one event of the log with every event before it, as a commit in git is a point in a repository's history (PD77, PD81). The graph at a point is the replay of the log through that event, `at (events, seq)`, a fold over the log: the current claims as of that event. A claim that is not accepted is replaced as soon as it has a revision. An accepted claim is not replaced until a revision of it is accepted (PD80). A revert makes the earlier claim current again (PD90). A claim that is not accepted is current too, a new revision included, so the graph holds candidate claims beside accepted ones. Accepted, contested, and contradiction are read on that graph from that point's executions, so a claim with premises concludes nothing once one of its premises is replaced, and the graph at an earlier point reads as it did. The diff of two points is the claims whose standing differs between their graphs: no longer accepted, newly accepted, or newly in a contradiction.

A revision starts work, and a change is one revision with the work it starts. Each claim that names the revised claim as a premise, and has no later revision of its own, is built again: a new claim with the revision in that premise's place and the same conclusion (PD90). The claim so built is a revision of the one it was built from, and the graph puts it on the queue; reconciliation, which a person starts, hands it to a machine, as it hands any queued claim (Reconciliation). A machine that runs on it accepts it or does not, and a machine writes no claim (PD78). A claim that its answer calls for, such as a revision of the conclusion or a NOT, comes through an interface: a person writes it, or the ingest does from that answer. A revision of a conclusion starts the same work one claim further on, and the change has ended when the queue holds none of its claims.

#### Reconciliation and a what-if

The graph starts nothing. Reconciliation is the run of the queue (PD79): each queue entry names a claim and a machine, and reconciliation starts that machine on that claim, entry after entry, until the queue is empty. A person puts an entry on the queue, and a claim built again is queued for the machines that accepted the claim it revises. So the machines on each claim are read from the queue and the executions, and nothing else stores them; several machines on one claim are several entries, and their executions may leave the claim contested. Realizing and a what-if are one reconciliation, and they differ in the machine an entry names: a machine that acts on the world, so that a claim not yet accepted becomes accepted, or the what-if machine. An environment, such as staging or production, is a set of executions that count, named by its user, and Praxis holds none of its own; two environments differ by the accepts one counts and the other does not. `at` takes the choice of the executions that count as an argument, and every interface built counts them all.

The what-if machine is a machine that does nothing and exits 0 (PD80). Its script is `praxis/machines/what-if`, which reads its context and exits 0 (PD93). An environment is not built and every interface counts every execution, so until one is, an execution of this script accepts its claim in every read, as any machine's does. In a what-if, reconciliation starts it on the claim to be supposed, where realizing would start a machine that acts, and machines that only judge run as they always do. An execution of the what-if machine counts only when a query counts it, as with any machine, so the graph is read twice: as it stands, and with the what-if machine's executions counted. The diff of the two reads is the what-if's result. A contradiction in the second read is found by the one rule, and its provenance ends at the claim the what-if machine accepted. Every accept a what-if gains from a machine that judges is of a claim with premises or of a NOT, and it stands when the supposed claim is later realized, which is then one act.

Where the world can be copied, as code can, a what-if may also be done in fact: in a copy of the world that holds a store of its own, such as a git worktree with its own `.praxis/`. A binary opens the store nearest the directory it starts in (PD53), and a machine runs in the directory it was started in (PD50), so the same machines act on the copy and accept in its store.

An act that cannot be repeated, such as a sent message or a deploy, is kept to once by the queue and by the machine (PD85). The queue's part is Praxis's: the graph queues only a claim built again, which is a new claim, so no accepted claim comes back to the queue on its own, and a claim whose run was killed stays off the queue until a person queues it (Reconciliation). The machine's part is its author's: a claim states what is so and never an instruction, so a machine that acts looks first and acts only when the claim is not yet true. Praxis cannot hold a machine to that, since the graph reads no statement and types no machine. A claim built again is queued for a machine that acts only when that machine accepted the claim it revises, and there the machine's part is the only guard.

The ingest is an interface, as the TUI is (PD78): plain language goes in, from a chat window or a stream, and it writes claims. It reads nothing out of the graph on its own, and no change runs it; reconciliation may hand it a machine's answer.

#### A change, point by point

The example is a fleet whose size a person revises from 100 nodes to 10. In its graphs a rounded box is a claim with premises, and the calculator is the machine. Reconciliation, which the person started, hands each queued claim to the calculator, and each point is the execution its sentence names.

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

At t1, the person revises "the fleet has 100 nodes" to "the fleet has 10 nodes" and accepts the revision. The claim that named the earlier claim is built again with the revision and queued. The claim it was built from is still current, since no revision of it is accepted yet (PD80), and concludes nothing, since its premise "the fleet has 100 nodes" is replaced. No claim beyond it is accepted any longer.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator, its premise '100 nodes' replaced"]):::acc
  K1b(["built again with '10 nodes': queued"]):::que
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

Green is accepted, gray is not accepted, and yellow is on the queue. A dashed arrow is the conclusion of a claim that is not accepted.

At t2, the calculator runs on the queued claim and does not accept it, since 10 × 1,000 is not 100,000. From its answer, an interface writes "capacity is 10,000" as a revision of the conclusion, with the claim with premises that concludes it, a revision of the queued claim, and the calculator accepts that claim. The claim accepted at t0 now has an accepted revision, which replaces it. The next claim named the earlier capacity, so it is built again and queued.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision, from the calculator's answer"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again with 'capacity is 10,000': queued"]):::que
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

Green is accepted, gray is not accepted, and yellow is on the queue.

At t3, the calculator runs on that claim. 10,000 is below 60,000, so it does not accept the claim. From its answer, an interface writes the NOT of the capacity, the peak load, and "the fleet serves peak load", since the three are not all true, and the calculator accepts it. The queue is empty, and the change has ended. When "the fleet serves peak load" was only ever a conclusion, it is no longer accepted, so one premise of the NOT is not accepted and the graph reports nothing.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision, from the calculator's answer"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again: the calculator did not accept it"]):::off
  H["The fleet serves peak load"]:::off
  X(["the NOT of the three: accepted by the calculator"]):::acc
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

When the person has also accepted "the fleet serves peak load" by an execution of their own, it stays accepted from t0 to t3. An interface writes the same NOT at t3, every premise of it is accepted, and the graph reports a contradiction.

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

The graph before a change is taken as it reads, so every accepted claim is watched. A violation is a claim whose standing the change made worse: it was accepted, and now neither it nor a revision of it is accepted, or it is newly in a contradiction (PD77, PD79). A claim replaced by an accepted revision has changed and is no violation. One comparison of each claim's standing at the two points finds both. An interface prints a violation plainly, as `violation: The fleet serves peak load`, with a line of reason, that the claim no longer follows or that it cannot stand with the claims named, and shows its provenance. A person may narrow what is shown to chosen claims, as the TUI's focus does.

Provenance follows premises downward: from a contradiction to its NOT's premises, and from a claim to the accepted claim that concludes it and on to that claim's premises, until every branch ends at a claim an execution accepted. For a claim newly in a contradiction, the provenance is the contradiction's, read at the later point. For a claim no longer accepted, it is the claim's own, read at the earlier point, where the claim was accepted. The cause of a violation is the revision that started the change, as against the revisions its work brings; at the earlier point it shows as the claim that revision replaced. The core finds the cause at the ends of the provenance. If a `revise` event between the two points made one of those claims, that claim is the cause. If such an event replaced one of those claims, its revision is the cause (PD90). The provenance also lists each claim with each machine that accepted it, so a person can follow a violation down to a claim and a machine. For the fleet, with the claim also accepted by the person, the provenance ends at four claims, and "the fleet has 10 nodes" is the revision the person made at t1.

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

Red is the violation, green is accepted, and yellow is the cause; each arrow runs from a claim to what it rests on. A contradiction does not single out any premise of its NOT. So the core returns one violation for each premise that was accepted at the earlier point (PD90). An interface prints the contradiction once, under one of those premises, and lists the others on its line of reason. The interface chooses which premise to print it under, and a person's narrowing can set that. `praxis diff` prints it under the premise made last. When that claim was only ever a conclusion, its provenance at t0 runs through the capacity to "the fleet has 100 nodes", the claim the person's revision replaced, so the cause is the same.

#### What a person sees

The graph before a change is taken as it reads, so an interface shows nothing that is accepted and unchanged. A person speaks in plain language through the ingest and sees what a change disturbs, and never a premise, a conclusion, or a NOT. The three screens below are illustrations, and none is built (PD79).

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

### The log

`log (seq, claim, type, ts)` holds every event, with one typed detail table for each (PD37, PD81):

| Event | Detail tables | Effect | Refused when |
|---|---|---|---|
| `claim` | `log_claim (statement)`, `log_claim_premise (premise)`, `log_claim_conclusion (conclusion)` | the claim's entry, once: an entry already in the log gives its id and writes nothing | no statement and no premises; a conclusion and no premises; a statement beside premises; a premise or a conclusion that is no claim; a conclusion that has premises |
| `revise` | `log_revise (of)` | the claim is a revision of `of`; each claim built again is a `claim` event and a `revise` event of its own, in the same transaction, and is queued for the machines that accepted the claim it revises | `of` is no claim; the claim is `of` itself |
| `execute` | `log_execute (id, machine, code, answer, time, context, trace)`; `log_fence (machine, epoch)` when written under a lease | the execution | the claim is no claim; under a lease, the epoch is not the live one of the claim and machine |

Every log table refuses UPDATE and DELETE by trigger. `premise`, `conclusion`, and `revision` are views over the detail tables. One command writes its events and their detail in one transaction. An execution's machine, context, trace, and answer are CAS hashes held as text: the graph stores them and never reads the CAS. `at` reads the events back in order, each with its detail, and the core reads everything else from that sequence (Truth over time). Timestamps are UTC, ISO 8601, millisecond precision, from the database's clock.

### The lease

A lease is a mutex on one claim and one machine. It has one holder, and there are no roles or tiers (PD10, PD90). Two different machines can run on the same claim at the same time, each under its own lease. Reconciliation alone takes, renews, and releases a lease, as three steps of each entry it starts (Reconciliation, below), and no function of `core` offers them apart (PD96).

| Step | Effect | Refused |
|---|---|---|
| take | a lease at the next epoch, ending `limit + GRACE` from now, its row holding the last queue entry by then | a live lease holds the claim and machine (`Held`) |
| renew, before the `execute` event | the live lease ends `limit + GRACE` from now | the lease lapsed or was superseded (`Lapsed`) |
| release | the live lease ends now | as renew |

A machine that ignores SIGTERM is killed at `limit + GRACE`, the moment its lease ends, so its release races the lease's end: when the release comes first, the machine ends timed out with no execution, and when the lease's end comes first, the release is refused and reconciliation stops with `Lapsed`. The renewing lease of PD89 removes the race.

A `token` row, keyed by claim and machine, is never deleted and its epoch only grows, both by trigger, so a holder whose lease lapsed can never write as its successor. The database's clock is the one clock every holder shares. An event written under a lease records its machine and epoch, and the log refuses it unless that epoch is the live one of its claim and machine.

Decided, not built (PD89): a run takes a short lease and renews it while its machine runs, where the code takes one lease for the run's whole limit. A runner that dies stops renewing, so its lease lapses within one renewal period, on the database's clock and on any host. A run that is killed is no execution, since it has no exit code: nothing records it, no state names it, and its claim reads as a claim nobody ran. The lease serves planning and not truth. Executions only accumulate, so any number of workers may run on one claim with no lease: every execution stands (PD83), a disagreement reads as contested (PD75), and a reader chooses which executions count (PD79). A lease, or an authority that assigns claims (Many stores), keeps the cost of the same work from being paid twice, and whoever runs reconciliation chooses to hold one or not. Without one, an act may be done twice, and that is accepted.

## The CAS

The CAS is built, and it stays as it is.

`blobs (hash, content)`: bytes named by their SHA-256, written as 64 lowercase hex digits. Blobs refuse UPDATE and DELETE by trigger. `put` of bytes already stored changes nothing. `trace` reads an execution's trace from the CAS by the execution's id, and an id with no execution is an error. The CAS knows no claim and no machine. A blob is bytes: there is no manifest and no tree format.

## Machines

A machine is one command (PD40, PD41). Praxis runs every machine the same way: the executable, with no arguments, as a delegate.

| Channel | Carries |
|---|---|
| stdin | the claim's context |
| stdout | the answer |
| stderr | the trace |
| exit code | 0 accepts the claim; any other code does not |

A machine is a judge (PD73). An LLM wrapped in a script, a compiler, a proof checker: each is a machine, and what it calls and how is the script's (PD35). A person is one more machine (PD32). The first script is `praxis/machines/claude-vanilla`: its prompt (PD35) and the context to `claude -p --output-format stream-json --verbose` under a session id it picks (PD45). The script is declared (PD88, PD91): it names every setting of its run as a flag, so each setting is part of the script's hash.

| Flag | Sets |
|---|---|
| `--model 'opus[1m]'` | the model |
| `--permission-mode auto` | the permission mode |
| `--safe-mode` | no CLAUDE.md, hooks, skills, or installed plugins |
| `--setting-sources ''` | no settings file of the user or of the directory the run starts in |
| `--strict-mcp-config` | no MCP server, so the machine has no Praxis access |

The `claude` it runs is the first that `PATH` finds, since the script names no path of any one deployment. The prompt asks for reasons and then a last line that is exactly `accepted` or `not accepted`. Each event, one JSON object a line, goes to stderr as it arrives, rendered as text a person reads (A trace a person reads, below), and what `claude` wrote on its own stderr follows it (PD54); the stream's last line is a `result`, and its `result` text, read by `jq`, is the answer on stdout. Its exit is `claude`'s when that is not 0; else 0 when the answer's last line is `accepted`, and 1 on any other last line.

### Delegates

A delegate leads its own process group, reads its whole input on stdin, and prints its answer on stdout and its trace on stderr. Reconciliation starts it, and each piece of the trace goes into the store as it arrives, and the whole comes back at the end (PD55); a piece the store refuses ends the group, and that refusal ends reconciliation.

| Outcome | End |
|---|---|
| exit 0 | an execution that accepts |
| any other exit | an execution that does not accept |
| a signal | no execution (PD89) |
| the time limit | SIGTERM to the group, then SIGKILL after `GRACE`; no execution |

When the leader exits, whatever it left in its group is killed: a delegate has no side channels. A delegate has no Praxis access and makes no graph write.

### An execution's record

An execution is an `execute` event (PD39, PD73, PD81), and it holds:

| Part | Holds |
|---|---|
| `id` | the hash of the execution's encoding (Executions and accepted) |
| `machine` | the hash of the script's bytes (PD42), or of an interface's records (below) |
| `context`, `trace`, `answer` | the hashes of what it read on stdin, wrote on stderr, and wrote on stdout |
| `code` | its exit code |
| `time` | UTC, ISO 8601, millisecond precision |

A run that ends by a signal or by the time limit has no exit code. It is not an execution, and the log does not record it (PD89, PD90).

While a machine runs, each piece of its stderr is a row of `trace (id, claim, machine, epoch, bytes)` as it arrives, under the epoch of the lease the run holds (PD55): live state, which no event writes, and unfenced, so the last pieces of a run that outlasted its lease are kept. `trace` writes a trace to a writer, and it takes one of two things (PD96). Given an execution, by its id, it writes that execution's trace, whole, from the CAS. Given a claim, it reads the claim's last lease from its start, in one statement: its machine, its epoch, whether it is live, and its pieces joined in order. It writes what has arrived and then each tick what arrives, until the lease ends, another lease takes the claim, or the writer closes, so a viewer that comes late reads from the start and then follows (P47). Reconciliation writes the pieces before it releases the lease, so a read that finds the lease no longer live finds every piece. Joined, the pieces are the execution's trace; they stay beside the whole in the CAS, and nothing prunes either.

A person's execution is an execution too (PD32, PD44). Its machine is the interface, PD14 records `interface <name> <abbrev>`, the name `tui` or `mcp`, and, for the MCP, `client <name> <version>` from `initialize`'s `clientInfo`; an interface's abbrev is the first six hex digits of the SHA-256 of its executable, read once at its boundary (PD47), the rule a script's identity follows; its context is the claim's; its trace and its answer are the text it gives, which may be empty; it takes no lease.

### A trace a person reads

A trace's format is its machine's, and Praxis reads none (PD17, PD95). A machine whose command writes a format renders it in its own script, so its trace is text a person reads, and an interface pages a trace's bytes as the machine wrote them. `claude-vanilla` renders Claude Code's events, which stream-json writes one to a line, with a `jq` program in the script, each line as it arrives, and keeps the raw events only to read the answer:

| Line | Text |
|---|---|
| `system` | dim: `system`, then its subtype, session, model, and directory |
| `assistant` | `⏺ ` before its text; `⏺ ` and the tool's name in bold before what it acts on (`command`, `file_path`, `description`, `skill`, `query`, `url`, `pattern`, the first its input holds), else its whole input; `✻ ` and dim before thinking |
| `user` | `> ` before a prompt; `  ⎿  ` before a tool's result, red when it failed |
| `result` | dim, red on an error: `──`, its subtype, `turns`, cost, seconds |
| any other line | as it came |

Each line opens and closes its own color, since `less -R` keeps one within a line only. The look is a candidate, judged on screen.

### Context

```text
context = record("statement", the claim's statement)
          for each premise, in the order of the ids:  record("premise", its statement)
          with a conclusion:  record("conclusion", its statement)
record(key, value) = key " " byte-length(value) "\n" value "\n"
```

A length, not a delimiter, ends each value, so the form is total over any bytes. The records do not include any id, because a delegate cannot reach Praxis and could do nothing with one (PD90). The context contains statements only, and a machine runs whether or not the premises are accepted (PD70).

## Reconciliation

### The queue

The queue is live state, like a lease (PD58): `queue (id, claim, machine, ts)`, a row for each entry, insert only by trigger, which no event writes. Each entry names a claim and a machine (PD79). A person adds entries. A `revise` also adds an entry for each claim it builds again, one for each machine that accepted the claim being revised. Taking a lease uses up the entries for that claim and machine that were made before it: the lease's `token` row records `entry`, the id of the last queue entry at that moment (PD63, PD90). A claim and machine are queued when they have an entry later than that one, or an entry and no lease yet. Queued entries are read in the order they were first added. If a run does not accept, or its process is killed, its entries stay used up and do not come back (user, 2026-11-14: "a killed run's claim does not go back on the queue."). An entry added during a run queues the claim and machine again after the run ends. A person's execution takes no lease, so it uses up no entry.

### Its steps

`reconcile (store, holder, limit, now)` (PD60, PD79, PD96) is the only path that starts a machine:

1. Read the queue and the leases in one transaction. Take the first queued entry whose machine is a script in the store's machines folder and whose claim and machine have no live lease. If there is none, stop.
2. Read the claim's context, and store the script's bytes and the context in the CAS.
3. Take the lease of the claim and the machine, the script's hash, for `limit + GRACE`.
4. Start the machine on the context, each piece of its trace into `trace` as it arrives (PD55).
5. On an exit code: store the trace and the answer in the CAS, renew the lease, and write the `execute` event under it. On a signal or the time limit: write nothing.
6. Release the lease, and go to 1.

The event precedes the release: the fence refuses an event without the live lease.

Reconciliation starts an entry even when its claim is already accepted (PD90). After a run that does not accept, it continues with the next entry. A refused run stops it. Each pass reads the store again, so an entry added during reconciliation also runs. Reconciliation returns each claim and machine it ran, with how the machine ended. Reconciliation never starts by itself (user, 2026-11-13: "we won't have 'automatic processing' just yet").

## Many stores

Praxis is many stores that sync, not one store with many workers (PD65). The build holds one store. Decided, not built.

| Decided | The user's words, 2026-11-16 |
|---|---|
| One store is a case of many stores, and one source of truth remains possible under many stores | "\"many stores\" is, possibly, just a more generalized version of 'one store', right? you could still have *one source of truth*, under the 'many stores' implementation." |
| Under an authority, a worker is kept off a claim by never holding it | "we could design the 'log' such that, in a distributed case with an authority, \"leasing\" is achieved by *physically removing the node* from a worker's stored graph. a worker can't work on something it doesn't know about." |
| Trust resolution is open, and assumed to work | "\"merging\" or maybe more formally \"Trust resolution\" \"consensus\" might be an open topic we could revisit; that's a crux that, for now, we might \"assume works\"" |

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

Printing a term and parsing the text give back the term. A parse error names what the grammar expected, what it found, and the character offset. `parts` cuts any text, a partial or malformed one included, into pieces by the parser's own lexer: a paren, a keyword (a word the grammar quotes), a name, `*`, a literal (one left open runs to the end), or space. The pieces rejoin the text, so an interface can color a query as it is typed.

### Semantics

| Term | Value |
|---|---|
| `*` | every claim |
| `"px-17"` | the claim with that number in this store, or with that id; ∅ if none has it |
| a name | the set the structure names |
| `(union A B)`, `(minus A B)` | A ∪ B, A ∖ B |
| `(intersect A B …)` | A ∩ B ∩ …, any number of terms (PD29); `*` is its identity, so `(intersect)` is every claim |
| `(image R S)` | everything one step of R reaches from S: `{y : x ∈ S, (x, y) ∈ R}` |
| `(converse R)` | R reversed: `{(y, x) : (x, y) ∈ R}` |
| `(closure R)` | R followed one or more times: the least transitive relation containing R |
| `(match "text")` | the claims whose id, `px-N`, or statement contains the text, ignoring case; a statement is read as UTF-8, with invalid bytes replaced |

A query's value is a sequence (PD31). A set's is its claims in creation order. A sort is outermost and takes one set:

| Query | Sequence |
|---|---|
| a set, `(sort created S)` | S in creation order |
| `(sort (topo R) S)` | S with each claim before every claim of S that `(closure R)` reaches from it, so a claim S leaves out still carries the order; ties in creation order; on a cycle, the oldest claim left first |

The graph that `at` returns interprets the names: the claims, and each named set and relation. They are read at one point, with every execution counted: the claims are the current claims, so `*` and every query leave out a replaced claim, which is read in time mode, in a claim's history, or by its id; the sets are `accepted`, `contested`, `contradiction` (each premise of an accepted NOT whose premises are all accepted), `leased`, and `queued`; the relations are `premise`, `conclusion`, and `revision`, each read claim to other. An interface or a plugin adds named sets of its own to the graph before it queries it; the graph's named sets are data, and that is the plugin seam. A name the graph lacks is an error.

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
| queued and not in flight | `(minus queued leased)` |

Aliases come after the primitives, as ergonomics.

## Interfaces

Each interface translates its protocol into `core` functions and reaches nothing past `core`: the TUI its keys, the MCP its two objects, and the CLI its arguments. Every write is one of the three events, so the log's refusals hold for every interface. A claim is named by its `px-N` or by its id in each of them.

The three interfaces and reconciliation's process are modules of one binary, `praxis`, whose first argument names the command, `praxis tui`, `praxis mcp`, `praxis work`, `praxis enqueue`, or `praxis diff`, from one table in `main` (PD95, PD96). No interface names another, `work` names no interface, and none imports more than `core`; a test reads both from each module's `crate::` paths.

`core` shows ten functions, in this file's words, and every module of it is private (PD94, PD96). Each can be called alone: `query` and `diff` take the graph that `at` returns, and nothing else depends on another's call. Every function that takes a claim takes its `px-N` or its id, so no interface resolves a name before a write. A test fails when `core` exports a function the list lacks (`praxis/tests/layout.rs`). One error, `Error`, carries every failure of the store, the graph, the CAS, and reconciliation.

| Function | Takes | Gives |
|---|---|---|
| `open` | where the store is: nearest a directory, else the home's, or exactly at one | the store |
| `claim` | a statement, or premises and a conclusion | the claim |
| `revise` | a claim's parts and the claim it revises | the claim |
| `execute` | a claim, the interface, an exit code, and an answer: a person's execution | the execution |
| `enqueue` | entries, each a claim and a machine | — |
| `reconcile` | the store, the lease's holder, the limit, and a clock | each entry it started, with how the machine ended |
| `at` | the store, a point, and which executions count | the graph at that point: each claim's parts, `px-N`, and standing, the revisions and executions, the queue, the leases, the machines, and the named sets and relations a query reads, all read in one transaction, beside the whole log |
| `query` | a graph and a term | a sequence of claims |
| `diff` | two graphs | the violations, each with its provenance and its cause |
| `trace` | an execution, or a claim, and a writer | the trace's bytes, followed while the claim's lease is live |

One function more, `parts`, cuts a query's text into its pieces by the query's own lexer, so the TUI can color a query as it is typed; it reads no store, and it waits on the user's ruling (PD96).

An interface adds a named set of its own to a graph before it queries it, as the TUI adds `focus`; the graph's named sets are data, and that is the plugin seam.

A store is a `.praxis/` folder: `praxis.db`, the graph and the CAS in one file, opened through `open`; `focus`; `machines/`; and `drain`, the file `praxis work` holds locked (PD60). A command opens the store nearest the directory it starts in, as git finds `.git`: that directory or the first ancestor whose `.praxis/` holds `praxis.db`; with none, `~/.praxis/`, the default (PD53). The `--store DIR` of `praxis tui`, `work`, `enqueue`, and `diff` opens `DIR/.praxis/` instead, created if absent; the MCP finds its store from the directory Claude Code starts it in, a session's own. The TUI's bar names the open store. `execute` adds a person's execution: its bytes into the CAS, their hashes into the graph (An execution's record). The TUI's focus set is the store's `focus`, one claim id per line, and the machines are the executables in the open store's `.praxis/machines/`, each named in a queue entry by the hash of its bytes (PD42, PD92). A store carries its machines as a folder carries its `.git`, and a person puts a script there as a file. Each command reads `HOME`, its directory, and its arguments once, at its boundary, creates the store's folder if it is absent, and hands the paths down; every function below the boundary takes its paths as arguments (PD4, PD25). No one names a path. The TUI and the MCP serve a person who is present and driving: they take no lease, and their `execute` is unfenced.

### TUI

| Element | Design |
|---|---|
| Files | the store found from the starting directory, or `--store DIR`'s (PD53), with its `focus`; and its own executable, links resolved, which `W` starts as `praxis work` (PD95); resolved at startup; `praxis tui [--store DIR]` |
| Model | a Mealy machine. `update: (State, Input) → (State, [Effect])` is pure; an input is a key's press, repeat, or release (PD62), the tick, a read of the store, a write's new claim, or a failure. Drawing a `State` is pure. The state holds the last read (the graph at its point, which holds the queue, the leases, and the log, and focus), the query, the bases Esc returns to, the active relation, the cursor's claim, the pane the cursor keys move in and the detail cursor's row, the help pane, the time, an open prompt, and the last message. The shell (`src/tui/shell.rs`) runs the effects: a read, one of the three writes (Writes), the focus file, claims onto the queue, reconciliation's start, and a page, an execution's trace or a claim's to follow, which it hands to `main`, which hands the terminal to `less` and takes it back. While `less` holds it, raw mode is off and ^C reaches the TUI's process group; the TUI handles SIGINT, so ^C stops `less` and leaves the TUI running |
| Views | every view is a query; the screen is its value drawn in the active relation |
| Query | a base term, the terms that narrow it, and a sort; its set is one intersection of the base and the narrowing, reduced: each term once, `*` dropped, a lone term bare (PD29). The sort is outermost (PD31): it comes with a typed query and stays through Enter, Esc, the toggles, and search |
| Query bar | prints the current term after every key; `:` takes a typed term as the base, with no narrowing, and keeps the prompt open on a parse error or an unknown name. In the term, and in `:`'s text as it is typed (cut by `parts`), a word of meaning takes its color (Colors, below), a name the world lacks is red, and the rest is plain |
| Relations | Tab cycles the active relation through `conclusion` and `premise`; Shift-Tab reverses. `revision` is not a view: a replaced claim is history, read in time mode and in a claim's history (PD90). The order and each relation's layout are candidates |
| Shift | reverses every navigation: it is `converse`; on a letter, it makes the key a write (Keys); held, it turns the help pane to the keys typed with it (Panes, PD62) |
| Keyboard | the kitty keyboard protocol, pushed on the alternate screen and popped before it is left, for `less` and at the end: all keys as escape codes, so Shift alone is reported; event types, so its release is; alternate keys, so a shifted key arrives as the character it types, `A` and `(` as typed. A release acts on nothing but Shift; a repeat acts as its press. A terminal without the protocol ignores the push, and its keys arrive as before (PD62) |
| In, back | Enter moves the cursor into the detail pane, onto its first row; Esc moves it back to the list (PD56). `>` sets the base to the cursor's claim and everything below it in the active relation, `(union "x" (image (closure D) "x"))`, where x is the claim's `px-N` and D runs down the screen: `(converse conclusion)` or `premise`; in the list, Esc is its inverse only: it returns to the base before the last `>` and keeps the narrowing (PD29). No key undoes |
| Detail cursor | in the detail pane, `j` and `k` move a cursor to the next and previous row, passing gaps (a blank, a heading, a dash for nothing); `g` and `G` to the first and last; the cursor's row is reversed, and the pane is a window that holds it at its middle, by each row's height once wrapped, and leaves no blank under the last row. `w` on an execution's row pages that execution's trace (PD56) |
| Modifiers | a toggle takes its term off when the printed term holds it, from the narrowing or a typed base, and else narrows by it: `i` `leased`, in flight; `t` `(minus * accepted)`, not accepted (PD61); `f` `focus` |
| Drawing | in the query's sequence: `conclusion` as a tree, each claim and under it the claims that conclude it, in that order, with no folds (PD59); `premise` in layers (PD33, `src/tui/layer.rs`), a claim above its premises: levels by longest path, a dummy per level a long edge skips, barycenter sweeps kept while they remove crossings, blocks on the median upper neighbor compacted left (one of Brandes-Köpf's four passes), each weakly connected component apart, packed into shelves as wide as a square of their area on screen. A box shows the claim's `px-N`, colored by its standing; the statement is in the detail pane. A tree's row is the claim's words (Words, below), its `px-N`, and its statement's first line, or for a claim with premises `{px-1, px-2} ⇒ px-3` or `{px-1, px-2}, no conclusion`. Lines leave and enter a box at its middle; under each level, each claim whose lines bend takes a track row unless the runs leave a column between them. A join takes `├ ┤ ┬ ┴ ┼`; where lines that share no claim cross, the vertical passes through, `─│─`. The pane is a window on the layers with the cursor's box at its middle. Motion: `j`/`k` a level down or up to the nearest claim in the component, `h`/`l` the next slot in the level, else the nearest claim that way |
| Panes | the list; the detail pane on the cursor's claim, inbox style (its `px-N` and words, its statement, its id, both ends of each relation in creation order, its history, then its executions); under both, the help pane, toggled by `?`, listing every key until the terminal reports Shift or a release; then, while Shift is held, the keys typed with it (a capital, Shift-Tab), and while it is not, the rest, in the rows and columns the whole table takes, so Shift moves nothing (PD62). The executions are newest first, since the pane clips its foot: each one's event, its machine's abbrev (PD47), how long ago it ended, and `accepted` or its exit code, `#2 a31cdf   2m  accepted`. The detail pane's text sits a cell inside its rule on every side, always; a claim in flight draws a rounded frame in that margin, titled with the spinner and `in flight`, its color alternating cyan and dark gray with the tick, so the signal moves no text (a candidate, judged on screen) |
| Tick | one, 1 s (PD20): re-reads the store, which other processes write; advances the spinner; ages |
| Time mode | the graph at event N (`at`), read-only, stepped one event at a time: `[` earlier, to the empty store at 0; `]` later; the last event is live. No lease and no queue entry is read there. The query bar prints event N and what it wrote; history and the executions show the events through N. What an event wrote: for `claim`, the statement's first line or the premises and conclusion; for `revise`, the claim it is a revision of; for `execute`, its machine's abbrev and `accepted` or its exit code |
| Search | `/` opens on the term's search, and its text replaces it: the query narrows by `(match "text")`, or with no text loses its search |
| Focus | a set of claim ids in its own file, outside the database (PD21), named `focus` in the structure; Space puts the cursor's claim in it or takes it out, the selector of many claims that `M` reads (PD59) |
| Home | `*` in `conclusion` |
| Writes | The TUI has three writes, and time mode refuses all of them. `C` writes a claim with the typed statement. `E` writes a revision of the cursor's claim with the typed statement; it is refused on a claim with premises. `A` writes the person's execution on the cursor's claim, with exit 0, an empty answer, and the TUI as its machine. The TUI cannot write a claim with premises, a NOT, or an execution that does not accept (PD90). `M` queues the focus set in creation order, or the cursor's claim when the focus set is empty, with one entry for each script in the machines folder; the focus stays (PD59). When the folder has no script, `M` queues nothing and says so. `W` starts its own executable as `praxis work --store DIR` (PD60, PD95), `DIR` the folder whose `.praxis/` is open and `HOME` the TUI's, in the directory the TUI started in (PD50), its stdin empty. It leads a process group of its own (PD51), so the signals a terminal and its shell send the TUI's group, a hangup or a job's end, pass it by, and it outlives the TUI. Its stdout and stderr go nowhere: the TUI reads nothing back from reconciliation and sees its work through the store, as it sees everything else, each lease as its row's spinner and each execution in the log (PD96) |
| Keys | one table in `src/tui.rs` (`KEYS`): `update` dispatches on it, and `?` lists it. A key that writes to the log is a capital, so Shift is the command mode and a lowercase key never writes (PD30): `C` a claim, `E` revise, `M` queue, `W` reconcile, `A` accept. Space writes the focus file, not the log, in `m`'s place (PD59); `w` pages a trace in `less -R`, its bytes as the machine wrote them (PD95): the detail cursor's execution's; else, for a claim in flight, its run's trace, followed as it arrives (`less +F --exit-follow-on-close`, fed each tick by `trace` from a thread with a store of its own), until the run's end closes the pipe; `less` 668, macOS's, does not notice the close and keeps "Waiting for data... (^X or interrupt to abort)", so ^X or ^C ends its wait; else the claim's last execution's, in time mode the last through N, where no lease is live; `G` is a capital that moves. Beyond these, Tab, Shift-Tab, `?`, `:`, `/`, Enter, `>`, Esc, its keys are candidates judged on screen |

The TUI prints words where it used to print glyphs. The spinner and the help pane's arrows are the only glyphs left (user, 2026-11-13: "can we stick with words for now, until I figure out which things I want to be glyphs? I *do* want to keep colors though"). Each tree row and the detail pane's first row print these words for a claim. They are candidates until judged on screen (PD90):

| Dimension | Words |
|---|---|
| standing | `accepted` or `not accepted`, printed first in a column twelve characters wide |
| contested | `contested` |
| contradiction | `in a contradiction` |
| queue, lease | `queued`. While a lease is live, a row shows the spinner `◐ ◓ ◑ ◒`, one frame per tick, and the detail pane shows `in flight`; neither shows `queued` |
| focus | `focus` |

Only reconciliation takes a lease, so a live lease is a machine at work.

Colors mark meaning, not syntax (P52). A word that names a state is printed in that state's color everywhere on screen: the query, a row, the detail pane, history, executions, and time mode's bar. Every other word is plain. A box in the layers view is colored by its claim's standing: red for a contradiction, yellow for contested, green for accepted, and plain for not accepted. The colors are the terminal's sixteen, so a theme sets them. They are candidates until judged on screen:

| Color | Meaning | Words |
|---|---|---|
| green | accepted | `accepted` |
| yellow | contested; a revision | `contested`, `revise` |
| blue | queued | `queued` |
| cyan | in flight | `leased`, `in flight` |
| magenta | focus | `focus` |
| red | a contradiction; an execution that does not accept | `contradiction`, `in a contradiction`, `exit` |

### MCP

JSON-RPC 2.0 over stdio, one message per line; the command is `praxis mcp`. It answers `initialize` (protocol `2025-03-26`, server `praxis`, version its abbrev), `ping`, `tools/list`, and `tools/call`, and nothing to a notification. Two tools, after `on-llm-tool-ergonomics.md:13` ("The structural pattern is two tools per domain: `query` for all reads, `mutate` for all writes."): `query` takes a `Query` and `mutate` a `Mutation`, as they arrive.

`Query` and `Mutation` are the MCP's protocol, the form an LLM writes, and the MCP holds them (PD27, PD94). `Query` is a read; `Mutation` is a write of exactly one act, picked by the fields it carries. The MCP translates each into `core`'s functions, as the TUI translates a key.

| Object | Fields | Effect | Reply |
|---|---|---|---|
| `Query` | `q` | the query's value | its claims in its sequence, with the graph, the queue, and the leases |
| `Query` | `id` | — | the claim, with the graph, the queue, the leases, and the events that name it |
| `Mutation` | `statement` | `claim`: a claim that states those words | the claim the act names and every claim it made, in creation order, with the graph, the queue, and the leases |
| `Mutation` | `premises`, and at most one `conclusion` | `claim`: a claim with premises, a NOT when it has no conclusion | as above |
| `Mutation` | either of those, with `of` | `revise`: a revision of the claim `of` | as above |
| `Mutation` | `id`, `exit`, and at most an `answer` | `execute`: the caller's execution on the claim, the caller as its machine (PD44); exit 0 accepts | as above |

Any other set of fields is refused, as is a read with both or neither of `q` and `id`, or a field neither object has. A reference to a claim is its `px-N` or its id. A reply is text for an LLM to read:

| Reply | Text |
|---|---|
| A list | one line per claim: `px-N`, `[its standing]` (accepted or not accepted, then any of contested, in a contradiction, queued, leased; `replaced by px-N` for a replaced claim, which only a mutation's reply or a read by `id` lists), and the statement's first line, or for a claim with premises `{px-1, px-2} ⇒ px-3` or `{px-3}, no conclusion`; `no claims` for ∅ |
| One claim | its standing, its id, its premises and conclusion, the claims that name it, the claims it is a revision of and its revisions, its statement, and its history (`#seq ts on claim: event`), each execution with its machine's abbrev and its exit |
| A refusal | `isError`, and the refusal's text |

A session keeps what `initialize`'s `clientInfo` names, so an execution through it records the server and its client as its machine (PD44).

### CLI

The commands `enqueue` and `diff` of the binary `praxis`, each one function of `core`. Arguments in, stdout and an exit code out. The store is the nearest, or `--store DIR`'s (PD53).

| Command | Effect | Stdout | Exit |
|---|---|---|---|
| `praxis enqueue [--store DIR] <claim>` (PD96) | `enqueue`: the claim, by its `px-N` or its id, for each script in the store's `.praxis/machines/`; refused when the folder has none | nothing | 0 when the entries are written; 1 otherwise, a refusal with `praxis: <why>` on stderr |
| `praxis diff [--store DIR] <earlier seq> <later seq>` (PD77) | the violations between the graphs at the two events | for each violation: `violation: <its statement>`, a line of reason, `no longer follows` or `cannot stand with: <the other premises' statements>`, and `cause: <the cause's statement>`; a contradiction once, under the premise made last; `no violations` with none | 0 with no violation; 1 otherwise |

### Reconciliation's process

`praxis work [--store DIR]` (PD60, PD96) is reconciliation in a process of its own, and it is no interface: it calls `reconcile` over the executables in the store's `.praxis/machines/`, under the 90-minute limit (PD46), its leases' holder `work`, holding the store's `drain` file locked (`flock`), so a second one on the store is refused; the lock is the kernel's, and ends with the process however it ends. It prints a line for each entry it started, in that order, `px-N <the machine's file name>: ` and how the machine ended (`accepted`, `exit N, not accepted`, `signal N, no execution`, `timed out, no execution`), or `nothing queued` when it started none, and exits 0 when every machine accepted and 1 otherwise, a refusal with `praxis: <why>` on stderr.

It outlives whatever started it. A person in a shell starts it, or the TUI's `W` does, and the TUI reads nothing back from it. The TUI starts its own executable, its links resolved, so the reconciliation it starts is the same build as the TUI, and Praxis names no install of its own (PD17, PD95). A machine runs only under reconciliation: `praxis run`, a second path that started one machine on one claim beside the queue, is gone (PD96).

## Constants

| Constant | Value | Derivation |
|---|---|---|
| `GRACE` | 2 s | the SIGTERM grace of the original design |
| A machine's limit, in `praxis work` | 90 min | the user's choice (PD46) |
| A machine's lease | `limit + GRACE` | a delegate returns within `limit + GRACE` unless it ignores SIGTERM (The lease); the fence, not the length, keeps an execution correct |
| Tick | 1 s | the user's choice (PD20) |
| Claim id | the SHA-256 of the entry; `px-N` a store's number for it, N its place in the order the store's claims were made | the user's choice (PD72) |
| The store | the nearest `.praxis/` up from the starting directory, else `~/.praxis/`; machines in the store's `.praxis/machines/` | the user's choice (PD25, PD53, PD92): a dotfolder, found as git finds `.git`, with a default in the home directory |

## Not in Praxis

| Absent | Decision |
|---|---|
| Human approval gates | PD2 |
| Counterparts to linters, typesetting, toolchains: Praxis calls them as functions | PD3 |
| s-expressions outside the query | PD4, PD19 |
| Context files, folders, a workspace lifecycle, `publish` | PD12, PD17 |
| Git or any version control inside Praxis | PD17 |
| CAS manifests and file trees | PD17 |
| Capability tokens and roles | PD10 |
| A state machine over steps: the automaton, its notation, bindings of two kinds | PD40, PD41 |
| Reconciliation that starts on its own | PD60 |
| `part`, `dependency`, `supersede`, a claim's request and proof, the `compose`, `prove`, `accept`, and `reject` events, `stale`, and the `work` table | PD90 |
| A claim's material, or its projections: a rendering of claims is no part of the graph | PD86 |
| A trace's format read by Praxis, or a program of Praxis that renders one: a machine's script renders its own trace | PD17, PD95 |
| A second door into `core` beside its functions, such as `core::api` | PD94 |
| A function of `core` that is a step of another, such as taking a lease, or reading the log apart from the graph at a point | PD96 |
| A second path that starts a machine beside the queue, such as `praxis run` | PD96 |
| An interface that reaches another, such as the TUI reading what `praxis work` prints | PD96 |

## Open

This file holds what is decided and built. The open questions and the work are kept in one list outside this file; a question settled lands here as a decision.

## Decisions

| Id | Ruling | Date |
|---|---|---|
| PD1 | `prove` is a graph primitive; a tactic ends by calling it. | 2026-11-05 |
| PD2 | No human approval gates. | 2026-11-05 |
| PD3 | Linters, `djs-vis`, typesetting, and toolchains have no Praxis counterpart; Praxis calls them as functions. | 2026-11-05 |
| PD4 | No s-expressions; each object takes the form it already has: proof detail as typed tables, configuration as arguments. Revisit for a tree of terms (done by PD19). | 2026-11-06 |
| PD5 | Praxis owns the LLM call: a function is a prompt run through one `claude` wrapper, or an executable. A rule of djs's deployment since PD17. Since PD41 every machine is an executable, and one that calls `claude` runs the wrapper itself. | 2026-11-06 |
| PD6 | Who accepts stays open; `auto-accept` on a final is the only accept path until a machine needs an acceptor. Since PD34 and PD40 there is no `auto-accept`: the person accepts. Since PD60, a drain the person starts accepts each run that answered. Since PD73, every machine is a judge, and an execution that exits 0 accepts. | deferred |
| PD7 | The March benchmarks, `praxis-bench-analysis.md` and `praxis-adversarial-bench.md`, are not evidence: no design choice cites them. | 2026-11-06 |
| PD8 | Praxis lives in djs as `praxis/`, extractable: no path leaves it. | 2026-11-06 |
| PD9 | Leaves `cas`, `graph`, `machine` import nothing; `core` composes them; `cli`, `mcp`, `tui` import `core` only. Since PD40 the leaves are `cas` and `graph`. Since PD94, `cas` and `graph` are private modules of `core` that name nothing of it but its error, and since PD95 `cli`, `mcp`, and `tui` are modules of one binary that name no other interface. | 2026-11-06 |
| PD10 | Tokens are the claim mutex and nothing more: one universal role, not a crate. Since PD90, the mutex is of a claim and a machine, one holder for each pair, so two machines run on one claim at once. | 2026-11-06 |
| PD11 | `claude` runs from `~/workspace`. A rule of djs's deployment since PD17. Since PD50, for a machine, when the TUI starts there. | 2026-11-06 |
| PD12 | A delegate's context is on its stdin; its result is its stdout. No files, no folder. | 2026-11-06 |
| PD13 | An LLM is never an oracle: a prompt's event is always `done`; `fail` comes only from a check's exit code. Since PD41 the exit code says whether the machine answered, and the judge is the person (PD34). Since PD73, an LLM is an oracle as any machine is, and its machine says how strong its accepts are. | 2026-11-06 |
| PD14 | The context is records of a header line `<key…> <byte length>`, the bytes, `\n`. Revisit if ASN.1 with COER is adopted. | 2026-11-06 |
| PD15 | The proof is the last step's output. Static analyses, algebra, and canonical form are deferred; implement-verify is a test fixture; red/blue adversarial stays a bet. Since PD40 a machine is one step, its answer is the proof, and the rest is moot. | 2026-11-08 |
| PD16 | `bind` does not refuse an `auto-accept` final reachable without a check. Moot since PD40. | 2026-11-08 |
| PD17 | Praxis is bytes only and publishable without djs; files, repositories, and version control belong to the bindings. Since PD41, to the machines. | 2026-11-08 |
| PD18 | Interfaces before more machines: the TUI first, then the MCP. | 2026-11-08 |
| PD19 | The query is an s-expression over eight primitives: `*`, a claim id, a named set; a named relation; union, intersection, difference; converse; closure (one or more steps); image. | 2026-11-09 |
| PD20 | The TUI has one tick for everything periodic: 1 s. | 2026-11-09 |
| PD21 | `focus` is a set of claim ids in its own file, outside the database, named by argument. | 2026-11-09 |
| PD22 | This file is the design. It overrides the `praxis-*` documents; a decision lands as an edit to it. | 2026-11-09 |
| PD23 | Editing a claim is a sixth event, `revise`: a new request on the same id; truth clears as `reject` clears it; the proof stays and is stale. | 2026-11-10 |
| PD24 | The query gains a ninth form, `(match "text")`: the claims whose id, request, or proof contains the text, ignoring case. | 2026-11-10 |
| PD25 | The store lives in `~/.praxis/`: `praxis.db` and `focus`. Each binary resolves the paths once, at its boundary; amends PD21's "named by argument". Since PD53, `~/.praxis/` is the default, and the nearest store wins. | 2026-11-10 |
| PD26 | djs installs the TUI as `djs-praxis-tui`, run by the alias `pxt`. A rule of djs's deployment. Since PD95, the TUI is the command `tui` of one binary. | 2026-11-10 |
| PD27 | The MCP is two tools, `query` and `mutate`, over `core::api`'s `Query` and `Mutation`, which a published API would share. A mutation is exactly one event, picked by its fields, so `revise` is no verb of its own. The MCP may `accept`, for now; edges join claims that exist. Since PD94, `Query` and `Mutation` are the MCP's own, and no published API shares them until one exists. | 2026-11-11 |
| PD28 | djs installs the MCP as `djs-praxis-mcp`, the server `praxis` in `claude/mcp.json`. A rule of djs's deployment. Since PD95, the MCP is the command `mcp` of one binary. | 2026-11-11 |
| PD29 | Esc is Enter's inverse only: it returns to the base before the last Enter and keeps the narrowing; a filter comes off by its toggle; no key undoes. The printed term is reduced: `intersect` takes any number of terms, and `*`, its identity, drops. Since PD56, going in is `>`. | 2026-11-11 |
| PD30 | A key that writes to the log is a capital: `C`, `N`, `U`, `E`, `P`, `A`, `R`. A lowercase key never writes to the log; `m`, which writes the focus file, stays lowercase. Since PD59, Space writes the focus file in `m`'s place, and `M` and `W` are capitals. | 2026-11-11 |
| PD31 | A sort is one outer form over a query, `(sort KEY Q)`, whose value is a sequence; the keys are `created` and `(topo R)`. | 2026-11-11 |
| PD32 | The hand-typed prove stays: a person writing the proof is one more machine. | 2026-11-11 |
| PD33 | Praxis writes its own layered view for `dep` and `supersede`, from the published algorithms, with no project as a dependency and no code copied; `part` stays a tree. | 2026-11-11 |
| PD34 | The one-shot LLM machine proves; the person accepts. Since PD60, also through a drain they start, which accepts each run that answered. Since PD73, a machine that proves accepts. | 2026-11-11 |
| PD35 | The one-shot machine wraps the request in its own prompt, an implementation detail of the machine. | 2026-11-11 |
| PD36 | A proof records the machine that produced it. | 2026-11-11 |
| PD37 | A claim's proof replaces its material: the projection `proof`, `proof_dep`, the set `proved`. The log, once the `proof` table, is `log`, its detail `log_<type>`; "event" keeps its senses. The proof's fields (its machine, context, trace, output, verdict) come next. | 2026-11-11 |
| PD38 | The real store started fresh at PD37's rename: the old file moved aside to `~/.praxis/praxis.db.2026-11-11`, kept, not migrated. Work goes on in a scratch store until a prototype is ready for use. | 2026-11-11 |
| PD39 | Every execution of a machine is recorded, a failed one too, outside the log: live state that no event writes, prunable without touching truth. The execution that answered is the claim's proof. Since PD73, an execution is the one act, an entry hashed as a claim is. | 2026-11-11 |
| PD40 | The state-machine layer goes: the `machine` crate (the tuple, the notation, `bind`'s fail-edge rule) and the runner's walk over states; git keeps them. A machine is one step. | 2026-11-11 |
| PD41 | One binding, no kinds: a machine is one command, run the same way every time: stdin the context, stdout the answer, stderr the trace, the exit code whether it answered. Since PD73, exit 0 accepts the claim. | 2026-11-11 |
| PD42 | A machine lives as a named script whose bytes Praxis stores by hash; its identity is that hash. The first is `claude-once`: `claude -p` with the wrapper prompt (PD35) and a session id Praxis picks, the reply on stdout, the transcript on stderr. | 2026-11-11 |
| PD43 | The words of an execution. **Work** is one execution of a machine on a claim, recorded whether or not it answered: its machine, context, trace, answer, exit code, and when (PD39's record). The **context** is what it read on stdin, the **answer** what it wrote on stdout, the **trace** what it wrote on stderr. The **proof** is the claim's pointer to the work that answered. "Output" stays where a process's stdout is meant before it is an answer. | 2026-11-11 |
| PD44 | Work records how its machine ended as `end` (`answered`, `exit`, `signal`, `timeout`) and `code`. An interface's machine is PD14 records stored like a script: `interface <name> <version>`, and the MCP's `client <name> <version>`; the version is an abbrev since PD47. A person's proof's context holds each dependency that has a proof; it starts when the TUI's prompt opens, or at the MCP's call. The empty real store moves aside to `praxis.db.2026-11-11-P38`. | 2026-11-11 |
| PD45 | `claude-once` picks its own session id and names it in its trace. Its wrapper prompt is the agent's draft, to revisit. A rule of djs's deployment. | 2026-11-11 |
| PD46 | A run is capped at 90 minutes. | 2026-11-11 |
| PD47 | No semantic versions: an interface names itself by its executable's abbrev, the first six hex digits of its SHA-256, the rule a script follows (PD42); Praxis's manifests carry no `version`, so Cargo reports 0.0.0. | 2026-11-11 |
| PD48 | A run whose prove the fence refuses keeps its work: the record and its prove are two writes, the record first. | 2026-11-11 |
| PD49 | Machines live in git, in `praxis/machines/`, one executable each, its file name its name, and name nothing of djs; Praxis reads them from `~/.praxis/machines/`. | 2026-11-11 |
| PD50 | No `cd`: a machine runs in the directory the TUI was started in. | 2026-11-11 |
| PD51 | A run lives in a process of its own, `praxis run <id>`, which the TUI's `M` starts detached. Since PD60, `W` starts `praxis work`, the drain, detached the same way, and `M` queues (PD59). Since PD96, `praxis run` is gone, and reconciliation alone starts a machine. | 2026-11-12 |
| PD52 | Reject drops the claim's own proof, as well as truth; the log and the work keep it. Since PD73, `reject` goes: a machine accepts the NOT of the claim. | 2026-11-12 |
| PD53 | A binary opens the store nearest the directory it starts in, as git finds `.git`, else `~/.praxis/`; `pxt --store DIR` opens `DIR/.praxis/`; the TUI's bar names the open store. | 2026-11-12 |
| PD54 | `claude-once`'s trace is `claude -p --output-format stream-json`'s events, as they arrive, and its answer the stream's final text. | 2026-11-12 |
| PD55 | A run's stderr goes into the store as it arrives, live state beside `work`, so a viewer reads it from the start and then follows it. | 2026-11-12 |
| PD56 | Enter moves the cursor into the detail pane, a cursor over its rows; Esc moves it back. Going in to a claim and what lies below it is `>`. | 2026-11-12 |
| PD57 | A trace's view belongs to its format, not to the machine and not to pxt: one filter, `~/.praxis/view`, a trace on stdin and text on stdout, rendering the formats it knows and passing other bytes through; `w` pipes a trace through it, when present, into `less -R`. It lives in git as `praxis/view`, linked by `make activate` as machines are (PD49); its first format, stream-json, is rendered by our own code. Since PD95, a machine's script renders its own trace, and the view goes. | 2026-11-12 |
| PD58 | The queue is live state, like the lease: `queue (claim, ts)`, insert only. A claim is queued while its latest entry is later than its latest work's start, or it has no work; a claim is runnable when it is queued, ready ("open leaves whose dependencies are all true"), and not leased. A run that starts uses the entry up, a failed run too. User, 2026-11-13: "the queue is state, yes." Since PD63, a run uses it up as it takes its lease. | 2026-11-13 |
| PD59 | `M` puts the focus set on the queue when it is not empty, else the cursor's claim, and the focus stays. Space toggles focus, the selector of many claims, in `m`'s place; folding goes: Space's fold, the fold glyphs, the folds in the state. User, 2026-11-13: "'focus' is basically the 'multi select'. (in which case, we should probably use 'space' as the selector key?)"; "let's just remove 'folding' entirely for now."; "focus should not clear, no. it should stay." | 2026-11-13 |
| PD60 | `W` starts `praxis work [--store DIR]`, the drain, detached in its own process group as PD51's run is: it runs the runnable claims one at a time, in the order enqueued, accepts each run that answered, and exits when none is runnable. A second drain on a store is refused, by a lock on the store's `drain` file. Nothing starts a drain on its own. Amends PD34, and drops auto-accept from Not in Praxis (PD40). User, 2026-11-13: "W as the drain key is good."; "we won't have 'automatic processing' just yet"; "W auto-accepts"; a second W: "Refused". Since PD73, a drain accepts nothing of its own: each execution that exits 0 accepts. | 2026-11-13 |
| PD61 | `t` narrows to the claims not yet accepted, `(minus * true)`, in place of `true`. User, 2026-11-13: "it would probably be useful to see claims that are *not* accepted yet, rather than claims that are true." | 2026-11-13 |
| PD62 | The help pane follows Shift, under the kitty keyboard protocol: held, the keys typed with it; released, the rest; until the terminal reports Shift or a release, every key. User, 2026-11-13: "is it possible to have the hint panel be 'reactive' to whether or not I hold the shift key? i.e., when I hold the shift key, the panel changes to reflect my actions 'while holding shift', rather than a static pane of 'all possible keys'." | 2026-11-13 |
| PD63 | A run uses its queue entry up as it takes its lease, not at its end: `taken`, a row per lease taken, written by trigger. A person's prove, which takes no lease, at its work's start as before. Amends PD58. User, 2026-11-13: "a run consumes a queue entry *when it starts*, not when it ends." Since PD64, the start is the lease's column, and a claim in flight reads queued; `taken` goes. | 2026-11-13 |
| PD64 | A claim in flight is queued: `queued` holds every leased claim, first, by its run's start. A run uses up the entries before its start, the lease's start, `token.started`, so a killed run's claim does not come back once its lease lapses. No table of starts: the latest start covers every earlier one. Amends PD63. User, 2026-11-14: "wait - a claim in flight should still be displayed as 'qeueud', because that can be derived from whether or not a lease exists, no?"; "I don't like the table \"taken\", at the very least for its name. again, do we need a new table ...?"; "a killed run's claim does not go back on the queue." Since PD90, a lease's row holds the last queue entry it took, in place of a comparison of times, and a claim in flight reads leased, and queued only by a later entry. | 2026-11-14 |
| PD65 | Praxis is many stores that sync, not one store with many workers (Many stores). One store is its case of one, and one source of truth remains possible. Under an authority, a worker is kept off a claim by never holding it. Trust resolution is open, and assumed to work. User, 2026-11-15: "I'm leaning toward the 'many stores' column." User, 2026-11-16: "\"many stores\" is, possibly, just a more generalized version of 'one store', right? you could still have *one source of truth*, under the 'many stores' implementation."; "we could design the 'log' such that, in a distributed case with an authority, \"leasing\" is achieved by *physically removing the node* from a worker's stored graph. a worker can't work on something it doesn't know about."; "this also seems to align with one of Praxis' major goals: scaling context beyond GPU capabilities."; "\"merging\" or maybe more formally \"Trust resolution\" \"consensus\" might be an open topic we could revisit; that's a crux that, for now, we might \"assume works\""; "yes. great stuff." | 2026-11-16 |
| PD66 | Truth's structure is Horn clauses, and a rule is a claim (Rules): a rule claim's premises are its AND, two rules with one conclusion are an OR, and a rule with no conclusion is a NOT, the premises that cannot all hold. A claim is true when accepted, or when a true rule concludes it and its premises are true; the evaluator applies modus ponens. A rule has at least one premise, at most one conclusion, and a conclusion that is not a rule. `supersede` stays outside rules. Decided, not built. Asked whether a rule is a node of its own kind (a) or a claim (b), the user, 2026-11-16: "OK. this feels more like the right path."; "yes. b is the answer. we did it, good job." Since PD67, a rule is an argument, and true is holds. Since PD72, a rule is a claim with premises, and the one state is accepted (Claims). | 2026-11-16 |
| PD67 | PD66's words. A rule is an argument, with premises and at most one conclusion; a claim is accepted, stored, and holds, derived: accepted, or the conclusion of an accepted argument whose premises all hold. `premise (claim, argument)` and `conclusion (argument, claim)` replace `part` and `dependency`; `revision (claim, of)` replaces `supersede` and the `revise` event, so every edit is a new claim. Decided, not built. User, 2026-11-16, on `revise` and `supersede`: "yes, aren't they one and the same?"; on the argument's words: "yeah. let's go for it."; "1. accepted and holds is good. 2. revision is good." Since PD72, "argument" and "holds" go: a claim has premises and a conclusion, `accept` is the act and accepted the derived state, and the links are `premise (claim, premise)` and `conclusion (claim, conclusion)`. | 2026-11-16 |
| PD68 | An argument's premises and conclusion are fixed when it is created; a change is a new argument that revises the old one. A claim that is some argument's conclusion may also be accepted on its own. Decided, not built. User, 2026-11-16: "things change, and our understanding of the world changes. that suggests that premises and conclusions may be drawn up 'over time', and are not perfectly computable "at ingestion" (though we should try our best)."; on a conclusion accepted on its own: "yes"; "yes, record the other things." Since PD72, a claim's premises and conclusion are part of its hash. | 2026-11-16 |
| PD69 | A claim's statement may be a relation over things, each with an id; a system design's arcs are such claims (Things). Decided, not built; the ids and the set of relations are open. User, 2026-11-16: "as a case study, those arcs are indeed something that Praxis must model. we are trying to break apart as much as possible from a single claim; otherwise, this goes back to a one-shot LLM prompt with no guarantees of anything."; on claims as relations over things: "yes. exactly. and all system designs work off of some 'initial seed/library' of claims, like "servers" and "hardware limitations" and "distributed messaging" and "speed of light" and so on ..." Since PD72, things go: an arc is a claim, and its words are its statement's, read by machines only. | 2026-11-16 |
| PD70 | A run reads statements only, the claim's and each premise's, never a proof, and does not wait for its premises to hold. A claim is runnable when queued, not holding, and not leased; stale goes. Decided, not built. User, 2026-11-16: "I say it's possible; because, for example, we don't know if P!= NP yet. we have no way to make that premise hold as of yet. right? but we still do a lot of work on top of it."; "just the statement. that's the crucial context management, at scale. I don't care about the proof; I just care about the statement. Just like Lean." Since PD71, in the core's words: a machine's context holds statements only, and a drain takes a claim that is queued, does not hold, and is not leased. Since PD72, "does not hold" is "is not accepted". Since PD90, reconciliation takes every queued entry whose claim and machine hold no live lease, an accepted claim's too. | 2026-11-16 |
| PD71 | "Run" and "runnable" are an interface's words, for a machine's work (PD43) and for the claims a drain may take; no type, keyword, or name in code carries them. Decided, not built. User, 2026-11-16: "I want to be clear, "run" and "runnable" are not types or keywords here; this is a more human-readable word once we incorporate *machines*. "run" should only appear on a UI, but not in code." | 2026-11-16 |
| PD72 | A claim is an entry of three parts: a statement, its premises, and at most one conclusion. The graph reads no statement; a language exists only once a machine reads a claim. A claim's id is the SHA-256 of its entry, encoded as a git object is, so one entry is one claim in every store; `px-N` is a store's own number for a claim, to find one by. A claim carries no time; time belongs to the acts. "Argument" and "thing" go: a claim with premises is a claim, and the words of a statement are a machine's. One state, accepted, derived from the act `accept`, and "holds" goes; how a claim is accepted is data an interface shows. Nothing checks a cycle: each claim with premises is a Horn clause and accepted is the least fixpoint, so a loop states an equivalence, and a revert is allowed. One set of bytes is one claim, and a precise statement is its author's work. `premise (claim, premise)` and `conclusion (claim, conclusion)`, read from each entry. Decided, not built (Claims). User, 2026-11-16: "the core records no lanugage at all. ... without machines, there's no concept of a language, really. the graph itself does not "run" any kind of proof. it's structure."; "px-N is still a useful 'finder' though, no? ... maybe it's not 'canonical', but it's still useful, on a single machine? for indexing and searching and reference?"; "byte layout like git is fine."; "being able to revert seems like an important functionality. Interesting that a strict DAG actually makes this kind of functionality *worse*."; on structural acyclicity dropped for shape and well-foundedness: "I accept, yes."; "things with the same bytes should get one ID ... where do we want the reconciliation work to happen? in having a high bar for control of the language? or in semantic resolution? I argue the former"; on the entry's three parts: "yes. this is right."; "stop saying "arguments". you're using intermediate variables, but in concepts instead of code."; "fold both sections into Claims"; on accept and accepted: "the interface would have to show 'how' a claim was accepted anyway ... I say the second row."; "finally. this is clean. this is good." Since PD73, the act is an execution, and a judge is a machine. | 2026-11-16 |
| PD73 | A machine is a judge: any oracle, a person, an LLM, a compiler, a proof checker. The one act is an execution of a machine on a claim, and exit 0 accepts the claim; each accept carries its machine. `prove`, `accept`, and `reject` go as events, a drain accepts nothing of its own, and PD41's exit code says whether the machine accepts. No worker stands apart from an acceptor. Which machines count is a query's choice. A machine that finds c false accepts the NOT of c; an accept is never withdrawn, and a mistaken one shows as a contradiction. An execution is an entry hashed as a claim is, ordered by the executions it names. A claim with premises has an empty statement, and one without has a statement that is not empty. A claim with premises groups them, is accepted apart from them, and holds a NOT (Claims). Decided, not built. User, 2026-11-17: "a machine is a judge, now. a machine could be a person, an LLM, a compiler, or any kind of oracle."; "I think a machine that "successfully runs" on a claim successfully accepts it. we already disambiguated this with UNIX exits, no?"; "previously, I tried to differentiate between the "acceptor" and the "worker". I think this is, definitionally, wrong now. ... it feels like a false or muddy differentiation, and clearly it doesn't work. a machine either works or it doesn't. what matters is statement fidelity."; "each 'accept' carries a machine. plain and simple."; "an 'act' is really just an execution of a machine on a claim. not a specific 'reject' or 'accept'. I wonder if 'reject' can be turned into something more fundamental, then ...?"; on a mistaken accept: "that makes sense. seems like a clean way to do it."; on a NOT's statement: "empty statement seems fine."; on an execution's id and order: "there's no question there."; on a step as a claim: "is this just logic gating, basically?"; "great. this was great."; on an empty statement for a claim with a conclusion: "I think so, yes. that's what it's for, right? otherwise, what would we put in it?"; on of-code's separation of proof and authority: "yes, that's a deprecated ideology. that's more of an LLM issue, and now that we understand 'logic' and 'oracles' better, I think we can change it or get rid of it. the more formal model says otherwise." Since PD74, no accept is called mistaken. Since PD76, "step", this decision's word for a claim with premises, goes. | 2026-11-17 |
| PD74 | No entry marks a mistake, and Praxis ranks no machine by its kind. Every entry is a best attempt at truth, read as it stands: no entry withdraws, voids, or discounts an accept. Which executions count is the query's choice, and a rule that makes that choice for many queries is a separate axis, to come. Decided, not built (Claims). User, 2026-11-17: "encoding "mistakes" is a mistake."; "every commit to some kind of log should be a good faith "best attempt" at truth. we build our mechanics and semantics around the assumption that *this is true*."; "mistakes will occur, but we don't encode that into our Language."; "what we don't want is hard-coded semantics of ranking between different types of machines. a machine type is an end-user concern; *entirely semantic*. I think we have to be strict on this."; "we don't mechanize the choice: we expose the "machines"." | 2026-11-17 |
| PD75 | Contested and contradiction are two readings. A claim is contested when the executions on it disagree, read from the executions alone. A contradiction is a report, made while a NOT is accepted and every premise of that NOT is accepted, and never an entry. A NOT is a claim as any other: premises, no conclusion, and an empty statement. A claim reads not accepted, accepted, or accepted and resting on a contested claim; resting on a contradiction is a second reading beside it. Decided, not built (Claims). User, 2026-11-17: "yes. that three way reading is what I was feeling."; "A contradiction is of a different plane or a different dimension."; "A contested claim and its acceptance has to do with the machines more so."; "The graph itself does not encode this." User, 2026-11-18: "a *NOT* is normal"; on one NOT drawn with a premise not accepted and again with every premise accepted: "*ah*. it clicks. it clicks. because it depends on whether all the premises are accepted or not. I finally get it." A contradiction is not derived: it arrives from accepts, and it is the graph's invariant broken, that its accepted claims can all be true together. User, 2026-11-18: "A contradiction is not derived. It is a contradiction arriving from two firm acceptances. Derived seems to suggest that without touching the graph, we're able to derive the contradiction. That's not true."; "having two claims get accepted will cause the graph and its invariance to break. It's not a derivation." | 2026-11-18 |
| PD76 | One kind of claim, in Praxis's own words. A claim with premises takes no noun: "a claim with premises" describes it. The Claims section's table fixes each word; a thing with no word there is described in those words, and another field's word for it is a reference, never a replacement. User, 2026-11-18: "WHY DOES THIS CLAIM HAVE A SPECIAL NOUN FOR IT? WHY IS IT DIFFERENT FROM OTHER CLAIMS?"; "I prefer our words so far. fewer vocabulary, derived or explicit description preferred over a new word (e.g. "a claim with premises" > justification)." | 2026-11-18 |
| PD77 | Truth over time. A point in time is an execution with every execution it names. The graph at a point is every claim written by then, each at its latest revision. The diff of two points is the claims whose standing differs. A revision starts work: each claim that names the revised claim is built again with the revision in its place and queued, and a machine that runs on it may revise its conclusion, which starts the same work one claim further on. A what-if is that work in a store of its own. A violation is a claim that the diff shows no longer accepted or newly in a contradiction, and its cause is the revision that started the change, found in the violation's provenance: the claims it rests on, where "trace" stays a machine's stderr. Decided, not built; the fleet is its example (Claims). User, 2026-11-18: "before and after graphs are like git commits, which will have a diff. no?", an analogy the user called "not an exact analogy"; on the work a revision starts: "we can literally just code that in"; "they should see a plain and simple: "violation: The fleet serves peak load" in red, and they should be able to "trace" the provenance of this violation, in this candidate truth graph, to which 'claim' caused it."; "OK. if this works, then this works. this is exactly what I want."; on "provenance" for that path: "your recommendation works." Since PD78, a machine writes no claim, and a revision of a conclusion is written through an interface. Since PD80, a what-if is the what-if machine's, or a copy of the world with a store of its own. | 2026-11-18 |
| PD78 | A machine writes no claim and has no notion of the graph. Claims are written through interfaces only. The ingest is an interface: plain language goes in, from a chat window or a stream, and claims are written; it reads nothing out of the graph on its own, and no change runs it. A person also writes and alters claims directly, through the TUI. Decided, not built (Claims). User, 2026-11-18: "I don't think a machine should have any concept of "proposing new claims". we stick to the concept: machines do not understand graphs."; "the same system that ingests 'generic inputs' and transforms them into 'valid claims with statement fidelity', we can reuse the "singular ingest" for emergent claims as well"; ""ingest" is purely ingest. it is a 'messy' interface into the purity of Praxis."; "I could attempt to add or alter claims on the graph *directly* from the TUI. that means altering the graph directly, bypassing ingest. I could *also* chat into a simple "chat window" for ingest." | 2026-11-18 |
| PD79 | Reconciliation is the run of the queue, the build's drain under its new name, and no layer stands beside it; the graph starts nothing. A queue entry names a claim and a machine. A claim built again is queued for the machines that accepted the claim it revises. Realizing and a what-if are one reconciliation, and differ in the machine an entry names. An environment is a set of executions that count, named by its user. A violation is a claim whose standing a change made worse, with every accepted claim watched, since the graph before a change is taken as it reads. The entry's two names, the rule for a claim built again, the environment, and the violation's wording are the agent's, which the user confirmed, 2026-11-20: "yes, all four is what I had in mind too." Decided, not built (Claims). User, 2026-11-18: "reconciliation, like k8s, seems right."; "is "reconciliation" still a real layer? at this point, it feels like the "reconciliation" strategy is mostly just "the adjacent mirroring graph of machines per claim""; "let's rename the drain 'reconciliation'."; "like an implicit math function, a graph is "assumed true""; "an environment is *defined* by its variables"; on a claim that stops following and a claim in a contradiction read as one violation: "if they read the same to the end-user, I don't see how or why we differentiate their 'implementation' under the hood."; on the two reasons a claim is accepted: "OK, that helped. I suspect I will ask about this again, but for now, I think it actually does stay consistent."; "there are two: one is "realize to truth" which means send the message and deploy, like a build system. the other is "what-if""; "auto resolve the graph, in a loop, until it's green, or there's a contradiction. this is the 'hands-free' attitude of AI usage, and in theory, is my "golden happy case scenario"."; on the three screens under What a person sees: "the three illustrations of what the end user sees is great, actually. I did like that." | 2026-11-18 |
| PD80 | The what-if machine is a machine that does nothing and exits 0. In a what-if, reconciliation starts it on the claim to be supposed. Its executions count only when a query counts them, so no claim is typed and no read is new, and a contradiction under it shows the what-if machine at the foot of its provenance. So that the read as it stands is untouched, an accepted claim is not replaced until a revision of it is accepted: the agent's rule, which the walk-through of the two reads needs and the user confirmed. Where the world can be copied, a what-if may be done in fact, in a copy that holds a store of its own. Decided, not built (Claims). User, 2026-11-18: "the secret here is that there is a "what-if" machine that *accepts* a supposed node with the guarantee that there are no side-effects. from the graph's perspective, there is no typed nodes."; "the user can see at the very bottom, the leaf node that was accepted under the "what-if" machine, not a "real" machine."; on a command that does nothing and exits 0, whose accepts count only when a query asks: "yes, the what-if machine is that. I think that's great."; on a what-if as a worktree with its own store: "yes it does; but that's for code and git."; on the rule that an accepted claim is not replaced until a revision of it is accepted, 2026-11-20: "OK, yes I confirm the rule." | 2026-11-18 |
| PD81 | The log records every event, and it is the build's log, kept. It holds three events: `claim`, a claim's entry; `revise`, a claim and the claim it is a revision of; `execute`, an execution. A point in time is an event of the log, and the graph at a point is the replay of the log through it, as `at (seq)` is. The queue and the lease stay live state outside the log. For sync, each event names the event before it, and `seq` is one store's reading of that order; sync is not built. Amends PD73 and PD77, where a point in time was an execution with the executions it names. Decided, not built (Claims). User, 2026-11-18: "isn't there a 'log' table that acts as the 'universal log'? is it not just basically a WAL or a 'git log' essentially?"; "this is good clean design." | 2026-11-18 |
| PD82 | Every event and every act is named in the imperative present: `claim`, `revise`, `execute`. Past forms name only states read from the log, such as accepted and contested. User, 2026-11-18: "I really don't like this proliferation of 'past tense' markers: "x was done" or "written"."; "*imperative present tense.*" | 2026-11-18 |
| PD83 | Every execution stands forever, on the exact claim it names; no reading picks a latest execution. What a truth depends on is a premise, and a change to that thing is a revision of that premise, so the conclusion no longer follows while the execution stays. Contested stays as PD75 has it. A naming rule for statements (P71's candidate) and a definition of "the same machine" are not needed: the premise names the thing, and no reading compares machines. This closes the questions of how the executions on one claim are read together and what makes two executions one machine's. User, 2026-11-18: "a claim has a hash ID, no? the execution is tied to that version of the claim. the latest execution can, and should, stay valid forever, no?"; "if and when the code changes, the 'tests pass' does not stay accepted because it passes on the premise that the code was at commit A, not B." | 2026-11-18 |
| PD84 | The promise: Praxis represents what machines judged, never the world itself. A claim is accepted only because an execution accepted that exact claim, or because it follows from accepted claims; every execution is kept forever, and the graph says nothing beyond that. So every accept has a recorded execution with its machine, its exact claim, and its time, and accepted follows by one rule at every point. Praxis does not promise that an accepted claim is true of the world today, that a machine judged correctly, or that a loose statement means what its author intended. A claim that is not accepted is what should be so, an accepted claim is what a machine judged so, and the graph induces nothing: reconciliation starts machines on claims that are not accepted. Whether a claim is still true is a premise's work (PD83), so a graph whose premises nobody revises reads accepted while the world has moved; keeping premises current is the ingest's work and a person's. User, 2026-11-18: "what is it supposed to represent? and I want to be *strict* and uncompromising here, because whatever invariant we "promise our best attempt at", that's what gives praxis its power."; 2026-11-20, asked "Do you accept the reworded promise, or do you want Praxis to promise something stronger about the world?": "yes", read as the first. | 2026-11-20 |
| PD85 | An act that cannot be repeated is kept to once by the queue and by the machine, and by nothing in the graph. The queue: no accepted claim comes back to the queue on its own, since the graph queues only a claim built again, and a claim whose run was killed stays off the queue until a person queues it (PD64). The machine: a claim states what is so and never an instruction, so a machine that acts looks first and acts only when the claim is not yet true; that is its author's contract, which Praxis cannot enforce. No mark types a machine as one that acts, and no ledger of acts is kept. User, 2026-11-18: "what if a previously accepted node has a non-reversible effect? how do we ensure idempotency "generically"?"; 2026-11-20: "yes. I think the "idempotency" has to be encoded into the machine itself, not the graph. but the queueing rules are as you stated them." | 2026-11-20 |
| PD86 | A claim has no material and no projections, for now. Rendering is its own dimension, outside the graph: any set of claims may be rendered in any form, as a document, a diagram, a sound, or text in a chat. No render is designed or built, and the graph holds nothing for one. "Projection" keeps its one sense, a table that is a function of the log. User, 2026-11-11: ""material" was supposed to be "the materialized form of a claim" which could be a diagram, the code itself, or a markdown document; all projections of the same 'truth.'"; 2026-11-20: "I think the whole concept of "material" needs to go, for now -- that's more of a "render" dimension -- given any sub graph, I should be able to "render" it in different forms. whether that's a document, a diagram, or even some sound wave, or a simple text output in an AI chat app." | 2026-11-20 |
| PD87 | The design is SPEC's prose and the code is Rust. No formal model, in Lean or another prover, is written: Praxis is a product first, and its design restates known literature. User, 2026-11-15: "I'm still not entirely clear on why Praxis needs to be in a Lean spec now, and why we can't write it in Rust."; 2026-11-21: "I think rust now is the way to go. this needs to be an app/product first, not a mathematical proof. the "proof" is in the design, which is just a copy of old literature; not unsolved theorems." | 2026-11-21 |
| PD88 | A `claude` machine is declared: its script names every setting its run takes, as flags, so a setting is part of the script's hash and a change to one makes another machine (PD42). A machine has no Praxis access and no MCP server its script does not name; Praxis builds the claim's context and the machine reads it on stdin (PD78). Two scripts: a vanilla one in `praxis/machines/`, which names nothing of djs (PD49), and djs's own, in djs's deployment, which names the djs harness, its CLAUDE.md, hooks, and settings, by path. So a machine's session is declared and is no copy of the main session's environment, which amends D33. Decided, not built: `claude-once` still takes PATH's `claude` and the settings of the directory it starts in. A run on an unknown model, 2026-11-21, with `--strict-mcp-config --permission-mode default --model no-such-model`, read back `"mcp_servers":[]`, `"permissionMode":"default"`, `"model":"no-such-model"`, and `"total_cost_usd":0`. Since PD91, built. User, 2026-11-13: "let's make the claude machine declarative and "not based on implicit settings from my environment". we should be able to explicitly set the harness path as well as the model settings"; "we need to *restrict* the MCP access on an individual machine."; 2026-11-16: "for others, they might use a vanilla claude."; 2026-11-21, to no Praxis access, settings as flags in the script, and two scripts: "1. yes 2. yes 3. yes". | 2026-11-21 |
| PD89 | A live run is told from a dead one by the lease: a run takes a short lease and renews it, and a dead runner's lease lapses within one renewal period. No OS file lock tells it, since a lock holds on one host. A killed run is no execution and nothing records or names it. The lease serves planning, the avoiding of work done twice, and truth needs none: under competition any number of workers run on one claim, their executions all stand, and an act done twice is accepted. Praxis supports both central planning and decentralized competition under the same rules of the graph. The renewal period is not chosen, and the rules of the competition are not designed. Decided, not built (The lease). User, 2026-11-21: "an OS file lock won't work"; "didn't we already work on/solve this in the past, with leasing? why do we keep reaching for the OS file lock? this feels like leaky implementation."; "a "killed" run is exceptional, and I'm not sure we want to "control and show it" ... this feels like defensive coding."; "I don't like "special cases"."; "the point of praxis coordination and orchestration is that it supports *both* "central planning" *and* "decentralized competition""; "under competition, a duplicated is acceptable. I think that's the free market working as intended. we'd have to encode "the game" later, right? but I think it "works"."; "1 and 2, as stated, feels right." | 2026-11-21 |
| PD90 | P77 built the claims. PD66 to PD85 say "decided, not built" in their rows, and they are now built. The code they replaced is deleted: `part`, `dependency`, `supersede`, a claim's request and proof, the `compose`, `prove`, `accept`, and `reject` events, `stale`, and the `work` table. Still not built: the what-if machine's script, an environment, the reading "rests on a contested claim", the ingest, sync, PD88, and PD89. The user ruled on six choices. (1) The graph at a point is a fold over the log. A claim that is not accepted is replaced as soon as it has a revision, and an accepted claim is replaced when a revision of it is accepted, so the graph holds candidate claims beside accepted ones. (2) The lease is keyed by claim and machine, and its row records the last queue entry it took. This removes the table of starts and the comparison of times, and amends PD10 and PD64. (3) Reconciliation runs every queued entry whose machine is a script and whose claim and machine have no live lease, even when the claim is already accepted. This amends PD70. A violation's provenance lists each claim with each machine that accepted it. (4) When a premise is revised, each claim that names it and has no later revision of its own is built again. (5) The word for a claim that a revision took over from is "replaced", and a claim that is not replaced is "current". (6) Queries and lists show current claims only. `revision` is not a view in the TUI; replaced claims are read in time mode, in a claim's history, or by id. The agent made six more choices in the build, and the user has not ruled on them: `premise`, `conclusion`, and `revision` are views over the log's detail tables; a run ended by a signal or the time limit records no execution (from PD89); the byte encodings of a claim and of an execution; the context's records are `statement`, one `premise` per premise in id order, and `conclusion`, and none of them holds an id; the cause is read at the ends of the provenance; a new contradiction gives one violation for each of its premises that was accepted at the earlier point. The agent also ported the TUI, with the user's permission, and all of it is a candidate: `conclusion` drawn as a tree and shown first, `premise` drawn in layers, words where the glyphs were, and three writes (a claim, a revision, an accept). User, 2026-11-21, on "gave its place": "can we phrase that better?", and to "replaced" and "current": "yes, that's what I want."; on revisions on screen: "revisions are specifically time-travel surfacing, not something we always look at. why would it be useful to see every revision? e.g. that's like showing a git history for every \"code\" claim."; on candidates in the graph: "otherwise, I think this seems principled and \"correct\"."; on a table of starts: "comparing timesstamps does not seem right. wait. why is there a new table? I thought we have a 'log' table?"; on the lease keyed by claim and machine: "your recommendation sounds great. continue."; on reconciliation: "we want both machines to run. a claim can have multiple machines assigned to it, and the full gamut of machine runs is important for \"reconciling\" a candidate graph and seeing if there are any contradictions or violations, which can be traced to the associated claim x machine tuple."; on a claim built again: "this seems fine."; on the TUI: "I think you can make your own calls on P60 and P61 for now, then just raise it with me afterward and we can always change it." | 2026-11-21 |
| PD91 | P62 built PD88's two scripts. `praxis/machines/claude-once` is the vanilla one: `--model 'opus[1m]' --permission-mode auto --safe-mode --setting-sources '' --strict-mcp-config`. djs's is `claude/machines/claude-djs`, outside `praxis/`: it runs djs's wrapper by path with `--model 'opus[1m]' --tools default --permission-mode auto --setting-sources '' --settings <the harness's settings.json> --strict-mcp-config --system-prompt-file /dev/null --append-system-prompt-file <CLAUDE.md joined with the files it imports>`. No flag of `claude` loads a CLAUDE.md by path with its imports: under `--append-system-prompt-file` a run on `haiku` read the line `@~/workspace/share/of-code.md` and not the document, so the script joins the text itself. In the same run, under `--settings <path>` with `--setting-sources ''`, the harness's `PreToolUse:Bash` hook answered `allow`. `make activate` links `~/.praxis/machines` to `claude/machines/`, which amends PD49's link, so djs's deployment has one machine. A run of each script on "Two is an even number." read back `"mcp_servers":[]`, `"model":"claude-opus-5-5"`, and `"permissionMode":"auto"` from its init event, no tool of either run names `praxis`, and each answer ends in `accepted`. The agent's choices, which the user has not ruled on: the model and the permission mode, which are the values run 13 took before the scripts were declared; `--safe-mode` for the vanilla script; the name `claude-djs`; and the link. The two scripts repeat the prompt and the channel handling, since djs's lives outside `praxis/`. User, 2026-11-21, on joining CLAUDE.md's text: "we can't cat and inject the text directly?"; on where djs's script lives: "praxis is not and should not coupled with djs. eventually we want to distribute this, and eventually it should probably be in its own git repo." | 2026-11-21 |
| PD92 | A store's machines are the executables in that store's `.praxis/machines/`, and in no other folder: no folder in the home directory is read beside it, unless `~/.praxis/` is the open store. A store carries its machines as a folder carries its `.git` or its `.claude`. This amends PD49, where every store's machines were read from `~/.praxis/machines/`. Praxis and djs are separate: djs is the user's monorepo and one user of Praxis, so the section "Deployment in djs" leaves this file for a file of djs's own, and this file names no path of djs's outside its decisions' history. djs's Makefile no longer links `~/.praxis/machines`. Not designed: how a store gets `claude-once`, since nothing installs a machine. User, 2026-11-23: "the \"machines\" registry for a person should be akin to their 'skills' folder for claude. I don't understand why this is so convoluted, and where there's \"linking\". it's associated with the 'praxis workspace', like git or .claude of a folder. no?"; "djs and praxis should be considered completely decoupled and orthogonal 'domains'."; to machines read from the open store, and from the store alone: "1. yes, I think so."; to the section leaving SPEC: "2. yes. a different spec/tracker probably, in .tmp." | 2026-11-23 |
| PD93 | The view is the `praxis-view` beside the TUI's executable, found as the TUI finds `praxis`, and no file in the home directory names it. This amends PD57's `~/.praxis/view`, which was one path for every store and a link that an install had to make. The what-if machine's script is `praxis/machines/what-if`: it reads its context and exits 0. No environment is built, so its executions count in every read until one is. Where the view is found is the agent's choice, from the rule the TUI already follows for `praxis`. The vanilla script, `claude-once` in every decision before this one, is `praxis/machines/claude-vanilla`, beside the user's own `claude-djs`. Decided, not built: Praxis is one binary, `praxis`, whose commands are its interfaces, `praxis tui`, `praxis mcp`, and `praxis cli`, and the view is a part of the TUI and no program of its own; until then the four binaries stand. Since PD95, built with flat commands, and the view is no part of Praxis. User, 2026-11-24, on the link `~/.praxis/view`: "let's clean this up too."; on the script: "let's also make the \"what-if\" machine? or an \"auto-accept\" machine basically ... ?"; on the names: "can we say \"claude-vanilla\" and \"claude-djs\"?"; on the view: "this feels like an inner program, specific to praxis-tui. praxis (the cli) should be praxis-cli."; on one binary: "one praxis binary with the sub-commands works as well. but with the same symmetry. a mono binary is good." | 2026-11-24 |
| PD94 | `core` is one crate with one flat list of functions in this file's words, and every module of it is private; `cas` and `graph` are modules of it, which name nothing of `core` but its error, so "The CAS knows no claim and no machine" stays a fact a test checks. Its errors are one `Error`, since one crate needs no error that wraps another. `Query` and `Mutation` are the MCP's protocol, the form an LLM writes, and move from `core::api` to the MCP, so `core` has one door, its functions; when the ingest (PD78) is built, the two objects gain a second user and move where both reach them. The read's chain, the log, then the graph at a point, then a query on it, is ordered by its types, since each step takes the output of the one before. Amends PD9 and PD27. Since PD96, the list is ten functions, the read's chain is `at` and then `query`, and the graph names the store and never the CAS. User, 2026-11-24: "why are the three crates 'core' 'graph' and 'cas'? feels like this might not be right either."; "'cas and graph' seem like modules of core, yes."; "'mutation' and 'query' are still useful as "pure interfacing abstractions" especially to support "dynamic LLM generated functions". the problem with exposing the primitive APIs, sometimes, is that the 'problem' that arises when trying to use the APIs becomes a semantic one, rather than a structural one."; "I just know I don't want "multiple layers". perhaps 'mutate' and 'query' are mcp specific, and that's good enough ..."; to the agent's restatement: "your orgnization and restatement works great for me. I'm satisfied. go ahead." | 2026-11-24 |
| PD95 | Praxis is one binary, `praxis`, one crate above `core` whose modules are its interfaces, and its `main` is one table of five flat commands: `tui`, `mcp`, `run`, `work`, `diff`. No interface names another, which a test reads from each module's `crate::` paths. `W` starts the TUI's own executable as `praxis work`. An interface records itself as `tui`, `mcp`, or `cli`. A trace's format is its machine's, so `claude-vanilla` renders Claude Code's events in its script, the TUI pages a trace's bytes in `less -R`, and the view and `praxis-view` go; this amends PD57 and PD93. The crate sits at `praxis/` itself, with `core/` in it, and the TUI's loop is the module `main` of `tui`: the agent's choices, from the folder having no other word. User, 2026-11-24: "'run' and 'diff' should also be flattened ... I don't like this idea of nested execs"; on the composing crate: "what is the flattest "composing" organization of things, here?", then "yes. the flattest."; on the view: "I still have no idea what "view" is, or why it was created. why is TUI using a 'view'?"; "any chance 'trace' is off, and we have the 'concept' off?"; to the machine printing its own readable trace: "your 3rd option, feels the most correct. I think this is what I wanted in my mind as well. let's do it."; on `W`: "your recommendation seems the most correct"; on the labels: "tui mcp and cli seem fine". Since PD96, the commands are `tui`, `mcp`, `work`, `enqueue`, and `diff`; `work` is no interface, and the TUI reads nothing back from it. | 2026-11-24 |
| PD96 | `core` shows ten functions, each callable alone: `open`, `claim`, `revise`, `execute`, `enqueue`, `reconcile`, `at`, `query`, `diff`, `trace`. `query` and `diff` take the graph that `at` returns. A function that takes a claim takes its `px-N` or its id. The lease, the CAS, the context, and a machine's process are steps inside `execute` and `reconcile`, and `at` reads the log and the live state in one transaction. A test fails when `core` exports another function, when a name in `core` carries "run" (PD71), or when an interface reaches another. Reconciliation is the only path that starts a machine, so `praxis run` goes, and the CLI gains `enqueue`. Reconciliation is a process of Praxis that belongs to no interface: `praxis work` starts it, the TUI's `W` starts the same process and reads nothing back from it, and the TUI sees its work through the store. Amends PD51, PD94, and PD95. The agent's choices, which the user has not ruled on: `parts`, the query's lexer, kept beside the ten so the TUI can color a typed query; the leases' holder `work`; `enqueue` in the CLI writing one entry for each machine in the store, as `M` does; the module `execution`, which holds `execute`, `reconcile`, and `trace` in place of `run` and `delegate`; and the module name `standing`, raised with the user and kept. User, 2026-11-25: "27 "functions" is bizarre and diarrhea. what happened to orthogonal composable primitives?"; to the list of ten: "yes. I don't know why it wasn't."; on `praxis run`: "we want correctness first before ergonomic conveniences. "ergonomic conveniences" is how we get a shitty CLI that relies on semantics and man pages instead of structure and math."; on the TUI and reconciliation: "I don't like that 'tui' interfaces with cli. that's wrong."; "praxis is "working under the hood", and the TUI should just be a convenient viewer/controller into it, for a human. no?"; to both answers: "yes." | 2026-11-25 |
