# Praxis

Praxis is the language of knowledge and work. Its graph is made of claims. A claim is a proposition and a task at once: an entry of a statement, premises, and at most one conclusion, named by the hash of that entry. The graph reads no statement, so a statement's language is its machine's, and the language that is Praxis's own is the structure of claims and what is read from the verdicts signed on them. A machine is one executable, named by the hash of its bytes: fed a claim, it gives a verdict, accept or reject, or neither. It reaches its verdict by computing, by asking a model, by asking a person, or by acting on the world. Getting the verdict is work, which is done once, outside the log, and writes nothing. A key signs: every action of the log is signed by a key, and Praxis checks the signature. A `sign` action records a verdict, naming the claim, the machine, and the verdict, and every signed verdict is kept. The log is a set of actions, and every reading is a function of a set of actions and of the machines and the keys a reader trusts: `reconcile` takes them and gives the reading, a reconciliation. In a reconciliation, a signed verdict counts when the reader trusts both its machine and its key; a claim is accepted when a signed verdict that counts accepts it, or when it is the conclusion of an accepted claim whose premises are all accepted; a claim is contested when it has an accept and a reject; and a contradiction is a claim with premises and no conclusion that is accepted together with every one of its premises. An assignment says that a machine is to judge a claim, and every signed verdict is under one. No entry changes: a change is a revision, which names what it supersedes, and no reading depends on the order in which actions arrived. The diff of two reconciliations shows what one reads worse than the other: across a change, across another store's actions, or across another set of machines. An author writes claims and accepts nothing, and a claim about a source states a question the source answers, the answer, and the source's own number for the version that gave the answer. Every read is a query, an s-expression whose value is a sequence of claims and machines. Interfaces translate their protocols into the same core functions.

This file is the design, and the code follows it. Every implementation detail is derived again from this file against the technology at hand. The formats that something outside one implementation depends on are part of the design: the encodings of a claim and an action, which give every store the same ids; a machine's context, which machines are written against; and the query's grammar, in which people and LLMs write. The open questions and the work are kept outside this file.

```mermaid
flowchart TB
  ifc["interfaces: a person, an LLM session, a script, a worker"]
  log[("the log: claim, revise, assign, withdraw, sign")]
  m["machine: one executable; a claim in, a verdict out"]
  rec["reconcile: a set of actions, and the machines and keys trusted"]
  rd["a reconciliation: the relations, and accepted"]
  live[("live state: the leases")]
  cas[("the CAS: bytes by hash")]
  ifc -- "an action, signed by a key" --> log
  ifc -- "work: a claim on stdin; the exit code is the verdict" --> m
  log --> cas
  log --> rec
  rec --> rd
  rd -- "a query" --> ifc
  ifc -- "a worker's lease" --> live
```

The interfaces write actions to the log, and the log checks an action's signature before it writes the action. A reconciliation is a function of actions and of the machines and keys a reader trusts, and a worker, which is an interface, reads it, takes a lease, does the work, and signs the verdict.

## The design in nine statements

Every section of this file is derived from these statements, and where a section disagrees with them, they hold. A change to the design is a change to these statements first.

1. The log holds five actions: `claim`, `revise`, `assign`, `withdraw`, and `sign`.
2. Every action is signed by a key, and Praxis checks the signature.
3. A machine is an executable. Fed a claim, it gives a verdict: accept, reject, or neither.
4. A machine reaches its verdict by computing, by asking a model, by asking a person, or by acting on the world.
5. Work is getting the verdict. It happens once, outside the log, and writes nothing.
6. A `sign` records a verdict: it names a claim, a machine, and the verdict.
7. An `assign` is a standing order that a machine judge a claim, and a `withdraw` ends it. Every `sign` is under one.
8. To reconcile is to read the log with the machines and the keys a reader trusts. A signed verdict counts when the reader trusts both its machine and its key.
9. Two signed verdicts that differ make a claim contested, and nothing resolves it.

## Principles

| Principle | Rule |
|---|---|
| Bytes only | Praxis stores, hashes, and hands on bytes: a claim's statement and a machine. Files, repositories, and version control belong to the workers. |
| No approval gates | No human gate stands between a machine's verdict and the `sign` that records it. |
| A machine judges and a key signs | A machine is an executable that, fed a claim, gives a verdict, by computing, by asking a model, by asking a person, or by acting on the world. A key signs actions. Neither does the other's work: no machine holds a key or checks a signature, and nothing is assigned to a key. No machine is special and none has a mode: what a machine does is its bytes, and which claims it judges are its assignments. |
| Signed testimony | Every action carries its key's signature, and Praxis checks the signature, so a record is what its key's holder says and answers for. A signed verdict says that a machine gave a verdict on a claim, and whether to believe it is the reader's: the reader trusts its machine and its key, or does not. A reader who doubts a verdict runs the machine and signs a verdict of its own. |
| Work outside the log | Work is getting a verdict: one run of a machine on a claim. The core runs no machine and starts nothing: whoever does the work runs the machine and signs the verdict, and the log records the `sign` and nothing of the run. |
| One verdict from each key | One key signs one verdict of one machine on one claim, and the log refuses a second. No retry exists, since a machine asked again until it accepts would accept anything: a machine that judges wrongly is revised. Another key's verdict of the same machine on the same claim is another signed verdict, and where the two differ the claim is contested. |
| The promise | Praxis represents the verdicts its keys signed for its machines, never the world itself. A claim is accepted only because a signed verdict accepts that exact claim, or because it follows from accepted claims. Every signed verdict is kept forever, and the graph says nothing beyond that. |
| The reader's machines and keys | The log is shared testimony, and which machines and which keys to believe is the reader's: accepted has no absolute form, the machines and the keys are arguments of `reconcile`, and no action writes them. |
| The logic is the graph's | How accepted flows through premises (AND) and through several claims with one conclusion (OR), modus ponens, and the reading of a contradiction are fixed. Each claim written in that logic, a claim with premises or a NOT, is a claim a machine accepts. |
| No order beside what actions name | Every reading is a function of a set of actions. An order comes only from what an action names: the actions it was written after, the claims a revision supersedes, the `assign` actions a `withdraw` removes. No reading depends on the order in which actions arrived. |
| Closed actions, open readings | The log's actions are a closed set of five. Every reading is a function of them, and no reading adds an action. Truth is monotone: among every claim, accepted reads no revision and no assignment, and it never shrinks as actions, machines, or keys are added. |
| Each change at its own rate | An assignment changes as intent changes; which worker works on what, and when, changes as fast as work does and lives in the lease and in the query a worker reads, never in the log. |
| No names | Every reference is a hash, or a store's own number for a claim. A machine is the hash of its bytes, so an edit makes another machine, which a revision relates to the first. A key is the hash of its public key, and that hash is the one name of a person, a worker, or a deployer. Nothing is found by a file's name. |
| Nothing kept by hand | No file, folder, or configuration of a store is edited by a person or an LLM. Everything a store holds enters through an act of an interface. |
| Each object in its own shape | A machine's context is length-prefixed records, a machine is a command, a query is an s-expression, and configuration is arguments. |
| Structure in words and arguments | A distinction is a word or an argument, never a turn of English: accepted is one word that takes a set of claims, and no second word or tense stands for a second scope. |
| Extractable and flat | No path leaves Praxis. An interface reaches `core` only and names no other interface. `core` shows its acts and reads, each whole and callable alone, and each of the log, the live state, and the CAS is reached by one module of `core` alone. |
| Fix forward | The log only grows. A correction is a new action beside the old one. |
| Structure, not checks | A structural property is held by the code's structure, such as a module's privacy or a type, and nothing reads the source's text to check a rule. A test runs the real program against a real boundary: a process, a signal, the clock. |
| Derived or asked | A choice is derived from a source or a need, or asked. No constant without a derivation; no code without a caller. A run checks a property already derived and never finds the design. |
| Prose, not a formal model | The design is this file's prose, and it restates known literature. No formal model is written. |

## The graph

### Claims

#### The words

Each word below names one thing, in this file and in every interface. A thing with no word here is described in these words and takes no noun of its own. The words lie in four layers: entries, which are nouns; actions, which are imperatives; readings; and what is outside the core.

| Layer | Word | Meaning |
|---|---|---|
| entry | entry | a claim or an action, named by the hash of its bytes |
| entry | claim | an entry of a statement, premises, and a conclusion: a thing that is true or false |
| entry | statement | a claim's bytes, which machines read and the graph does not |
| entry | premise | a claim that another claim names as an input |
| entry | conclusion | the claim that a claim with premises names as its output |
| entry | NOT | a claim with premises and no conclusion: its premises are not all true |
| entry | machine | an executable that, fed a claim, gives a verdict, named by the hash of its bytes (Machines) |
| entry | verdict | what a machine gives on a claim: accept or reject. A run that gives neither gives no verdict |
| action | action | one entry of the log, done by being written. It names the actions it was written after, its type in the imperative present, `claim`, `revise`, `assign`, `withdraw`, or `sign`, and its key, and it carries the key's signature |
| action | key | what signs an action, named by the hash of its public key (The log) |
| action | signature | a key's signature over an action's lines, which Praxis checks |
| action | log | a store's set of actions, in which nothing changes |
| reading | signed verdict | what a `sign` action records: a claim, a machine, and the machine's verdict, under the action's key |
| reading | counts | an action counts in a reconciliation that trusts its key, and a `sign` counts when the reconciliation also trusts its machine |
| reading | accept | a signed verdict of accept that counts |
| reading | reject | a signed verdict of reject that counts |
| reading | assignment | a claim and a machine that an `assign` action names and no `withdraw` action removes: the machine is to judge the claim |
| reading | unsigned | an assignment whose machine has neither an accept nor a reject on its claim |
| reading | revision | a claim or a machine that a `revise` action names as superseding another |
| reading | replaced | a claim that a revision supersedes and that does not supersede that revision in turn: at once when the claim is not accepted, and otherwise once the revision is accepted |
| reading | current | a claim that is not replaced |
| reading | accepted | among a set of claims: a claim of the set that has an accept, or that follows |
| reading | follows | a claim follows when it is the conclusion of an accepted claim whose premises are all accepted |
| reading | contested | a claim that has an accept and a reject |
| reading | contradiction | accepts that cannot all stand: a NOT is accepted, and so is every one of its premises. It is read and never an entry; each of those premises is in the contradiction |
| reading | reconciliation | the reading of a set of actions with the machines and the keys a reader trusts, which `reconcile` gives |
| reading | diff | the claims that one reconciliation reads worse than another: claims no longer accepted, and claims newly in a contradiction |
| reading | provenance | the accepted claims that conclude a claim, with their premises, followed down to the claims a signed verdict accepted |
| reading | change | one revision and the work it starts |
| outside | work | getting a verdict: one run of a machine on a claim |
| outside | worker | a process that reads the unsigned assignments, does their work, signs the verdicts, and holds its leases |
| outside | author | an interface that writes claims and assignments and accepts nothing: a person, a model's session, or a script (An author's loop) |
| outside | the what-if machine | a machine that reads nothing and accepts |

There is one kind of claim. "A claim with premises" and "NOT" say whether a claim has premises and whether it has a conclusion, and nothing else in a claim says which it is. The machines and the keys a reader trusts take no noun: they are what a reconciliation trusts, and `prod` or a what-if is a tag an interface keeps for them. A machine's trace is its stderr (Machines), and provenance is the word for the path from a claim down to the accepts under it. Truth maintenance systems hold the same structure under other names: lecture notes on the field say "A justification node has inputs from sentence nodes, its premises or justifiers, and has output to a sentence node, its conclusion or justificand." [2] Praxis keeps its own words, and "a claim with premises" stands where that field says "justification".

#### A claim's entry

A claim is an entry of a statement, premises, and a conclusion:

| A claim's | Holds | Read by |
|---|---|---|
| statement | bytes | machines only |
| premises | a set of claims, possibly empty | the graph |
| conclusion | one claim, or none | the graph |

The graph reads no statement: a language exists only once a machine reads a claim. Every entry, a claim or an action, takes one form, as every git object does: `<kind> <length>\0`, then its lines, in an order its kind fixes, and, for a claim alone, a blank line and the statement. An entry's id is the SHA-256 of that form. A claim's lines are `premise <id>` for each premise in the order of the ids and `conclusion <id>` when the claim has one. So one entry is one claim in every store, and two claims with one statement and different premises are two claims. A store also numbers its claims `px-N`, in the order it took them in, to find one by; only the hash crosses stores. A claim carries no time and no machine, since assignments and signed verdicts name it from outside: "commit A runs" is one claim, and prod's machines and beta's machines each judge it.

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

Prolog takes a rule as given; Praxis takes a claim with premises as a claim a machine accepts, since a claim with premises can be untrue, and one accepted by no machine would let any writer make any conclusion follow. A claim with premises is no proof: it states that its premises give its conclusion, and a machine judges whether they do.

The move from an accepted claim and its accepted premises to its conclusion, modus ponens, is the graph's, and modus ponens is no claim: a claim for it would need another claim to apply it, without end.

A claim has at most one conclusion: "the premises give c₁ and c₂" is two claims, so each meaning keeps one form, and "the premises give c₁ or c₂" would make neither accepted and leave two least answers in place of one. A conclusion has no premises of its own: {a} ⇒ ({b} ⇒ c) is {a, b} ⇒ c.

Two properties hold by construction, and nothing checks or refuses a cycle:

| Property | Holds by |
|---|---|
| Shape: each claim with premises is a Horn clause, with one conclusion or none | the entry, which holds premises and at most one conclusion, and a conclusion's own premises, which must be none |
| Well-foundedness: every accepted claim has a finite derivation that ends at accepts | accepted being the least fixpoint of the accepts under the rule above |

A loop of claims, (1) ⇒ (2) ⇒ (3) ⇒ (1), states an equivalence: nothing on it is accepted unless a claim on it is accepted another way, and then each carries it to the next.

`premise (claim, premise)` and `conclusion (claim, conclusion)` are relations read from each claim's entry. A claim that is some claim's conclusion may also be accepted by a signed verdict on it.

Each arc of a system design is a claim of its own, such as writes(runner, token) in a lease's design, so each arc is accepted, revised, and a premise as any claim is, and a machine checks it apart from the design's other arcs. The words of a statement are read by machines only, so one set of bytes is one claim whichever interface writes it: a precise statement is its author's work, checked by machines, not reconciled after the fact. A system design names, as premises, a library of claims made before it, about servers, hardware limits, distributed messaging, and the speed of light.

#### A NOT and a contradiction

A NOT is a claim with premises and no conclusion, and it states that its premises are not all true. Nothing else sets it apart: its statement is empty, as every claim with premises has it, and a machine accepts it as it accepts any claim. A NOT carries nothing forward and turns nothing off: it is a constraint, as `:- a, b.` is in Datalog, and AND and OR alone can never make accepted claims conflict, so a NOT is the one form in which the graph says that claims cannot all hold. A machine accepts a NOT when its premises' statements are incompatible, which it can tell from their content alone, as a calendar tells that one person is not in two cities at 3pm.

One invariant is asked of the current claims: those accepted among them can all be true together, so no NOT is accepted with every one of its premises. A contradiction is that invariant broken. It comes from accepts and from nothing else: a reconciliation gives the accepted claims and, among them, every accepted NOT whose premises are all accepted; that second set is the contradictions, read as accepted is read, and nothing schedules, checks, or writes it. Contradiction takes a set of claims as accepted does (Signed verdicts and accepted). Among every claim a contradiction is ordinary, since a claim and the revision that replaced it are both accepted there, and the reading a person sees is the one among the current claims.

A worker takes up a NOT's assignment once the NOT's premises are all accepted (Work), which is the moment a contradiction could arrive. One NOT stands in both graphs below.

```mermaid
flowchart LR
  A["The mutex is a file lock on one kernel"]:::off
  B["Praxis may manage a fleet of machines"]:::acc
  N(["{A, B}, no conclusion: no verdict"]):::off
  A --> N
  B --> N
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
```

Green is accepted and gray is not accepted. One premise is not accepted, so no worker has taken up the NOT, and the reconciliation has no contradiction: the NOT stands written, to be judged if the file lock is ever accepted.

```mermaid
flowchart LR
  A["The mutex is a file lock on one kernel"]:::acc
  B["Praxis may manage a fleet of machines"]:::acc
  N(["{A, B}, no conclusion: accepted"]):::acc
  R["contradiction: read, not stored"]:::bad
  A --> N
  B --> N
  N -.-> R
  classDef acc fill:#d4edda
  classDef bad fill:#f8d7da
```

Green is accepted and red is the contradiction; the dashed arrow marks that the contradiction is no entry. An accept of the file lock has arrived, the NOT's machine accepted the NOT, and the invariant is broken.

A library of NOTs is the graph's guard against conflicts that no revision shows: a drug interaction, a conflict of interest, a separation of duties, a physical limit. A machine that finds a claim c untrue accepts the NOT of c, the claim with the one premise c and no conclusion, so a refutation stands beside the accept it refutes: a machine that rejects c leaves c contested once another accepts it, and a machine that accepts the NOT of c leaves a contradiction once c is accepted. A contradiction takes nothing from what is accepted, and no state is false. No entry withdraws, voids, or discounts an accept: every entry is a best attempt at truth, and Praxis reads each as it stands. A person answers a contradiction by adding entries: a revision of a premise, or a reject of the NOT by another machine.

#### Signed verdicts and accepted

A signed verdict is what a `sign` action records: a claim, a machine, and the verdict the machine gave on the claim, accept or reject, under the key that signed the action. The work that got the verdict happened once, before the `sign` and outside the log (Work), and the log holds nothing of it. A signed verdict counts in a reconciliation when the reader trusts both its machine and its key: an accept is a signed verdict of accept that counts, a reject is one of reject that counts, and no other act accepts. Nothing stands apart from the machine to accept for it, and each accept carries its machine and its key. A person's accept is the accept of a machine that asks that person, signed by the person's key.

Accepted is one word, and it takes a set of claims. In a reconciliation, `(accepted S)` is the least set such that a claim of S is in it when the claim has an accept, or when it is the conclusion of a claim in `(accepted S)` whose premises are all in `(accepted S)`. Two sets matter, and each is an argument, never a second word:

| Set | Reading |
|---|---|
| every claim, `(accepted *)` | truth, which never shrinks: adding an action, a machine, or a key never takes a claim out of it, and it reads no revision and no assignment |
| the current claims | the reading a person sees: it is computed again over the current claims, so a claim with a replaced premise concludes nothing; it is no intersection of `(accepted *)` with the current claims |

Each reading looks only at the one before it: the accepts give `(accepted *)`, the revisions and `(accepted *)` give the current claims (Truth over time), and the current claims give the accepted among them. Where this file says a claim is accepted and names no set, the set is the current claims.

A signed verdict counts where the reader trusts that exact machine and that exact key, so a claim is accepted relative to what a reader trusts, never absolutely: a faulty machine's accepts stop counting for whoever stops trusting the machine, and so does every verdict under a key for whoever stops trusting the key. Praxis ranks no machine above another by its kind, since a machine's kind is its user's meaning. How a claim is accepted, by which machines or from which premises, is data that an interface shows beside the claim: the machines and the keys of the accepts in its provenance, the length of its longest chain of premises, and the contested claims in it. Followed down through premises, a conclusion ends at the accepts under it, such as a person's for a hypothesis or a proof checker's.

A claim is accepted for one of two reasons, and only the second can stop among the current claims:

| Reason | Stops when |
|---|---|
| a machine accepted the claim | never: no entry withdraws an accept |
| the claim follows | one of the premises is replaced by a revision, so the claim that concludes it no longer has all its premises accepted |

No machine inspects a claim that only follows, and no machine withdraws anything when it stops following: the accept of the claim with premises stands, and the premise under it is replaced. A new accept never makes another claim not accepted; only a revision takes a claim's support away, and only among the current claims. Not accepted means that no machine accepted the claim and that it does not follow; it never means false, and a premise that no machine accepts stays not accepted. Premise and conclusion are what a claim is to another claim, and one claim is both: the conclusion of one claim and a premise of the next, or of a NOT. A claim that names another changes nothing in it.

The readings do not depend on the order in which machines ran or in which actions arrived: accepted is built of AND and OR alone, adding an accept never removes one, and every other reading is a function of the set of actions. The CALM theorem states the general form: "the programs that have consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic" [3]. The order of the signed verdicts changes when a reading arrives and what work is spent, and never what it is.

A machine's context holds statements only: those of the claim, its premises, and its conclusion, never a proof of a premise, since a claim is used through its statement, as a theorem in Lean is. Work built on a premise that may never be accepted, such as P ≠ NP, is read in a set of machines in which the what-if machine accepts that premise, and every accept such work gains stands, on its exact claim, for any reconciliation that trusts the same machine and key. An assignment is unsigned even when its claim is already accepted by another machine, because every machine assigned to a claim is to judge it.

#### Contested

A claim is contested when it has an accept and a reject. The two are by two machines, or by one machine under two keys, since a machine that asks a model or a person can give two verdicts on one claim; nothing resolves the two. Contested is read from the signed verdicts alone, and no claim records it. Signed verdicts on a claim and on its revision are signed verdicts on two claims. A contradiction is a separate reading, from an accepted NOT and its premises: a claim may be contested with no NOT that names it, and a contradiction may stand among claims that no machine rejected. A reject states only that its machine did not accept the claim, which is less than a NOT. Two machines on one claim that disagree show a disagreement in the world: the deployer's machine accepts "commit A runs", and a health check's machine that rejects it leaves it contested. A claim that another party rejected reads contested in the reconciliation that trusts both parties' machines and keys and in neither party's alone. Every signed verdict stands forever, on the exact claim it names, and no reading picks a latest one. What a truth depends on is a premise: "the tests pass" is the conclusion of a claim whose premise is "master has reached commit A", and the test machine accepts that claim. When the code changes, the premise is replaced by a revision and the conclusion no longer follows, while the signed verdict stays true of commit A. A claim with no premises that a machine accepts stays accepted, so a statement that does not pin itself is its author's work to make precise, with what its source names for the thing, such as a commit's hash or a release's number.

A claim reads one of three ways: not accepted; accepted; or accepted and not accepted without the contested claims. What a claim is not accepted without is read by taking a thing away and reading again: without a claim x, it is the claims of `(minus (accepted S) (accepted (minus S "x")))`; without a machine or a key, it is the claims no longer accepted in the diff of the reconciliation that trusts it and the one that does not. A claim that is not accepted without the premises of a contradiction is read the same way, and is a second reading beside the first. An interface raises a contested claim as it sees fit, and in the simplest interface it is a line of text an LLM shows a person. An interface shows, from any claim, the contested claims and the contradictions it is not accepted without, with the machine and the key of each signed verdict, so that a person decides at the exact place. Praxis decides nothing there.

#### Truth over time

A claim's id is the hash of its statement, premises, and conclusion, so they are fixed when it is made, and a change is a new claim. A `revise` action names a revision and each claim it supersedes, as a `withdraw` names its `assign` actions, after W3C PROV's `wasRevisionOf`. The earlier claim keeps what it had, its accepts among them. A premise is pinned: a claim whose premise is revised still names the premise it was made with. Knowledge grows by new claims and by revisions, and nothing is changed in place.

No reading of a revision reads an order. Two revisions of one claim, made unseen by each other, both stand, and a later claim that supersedes both joins them. A revision is a view for planning and display: `(accepted *)` reads none.

A revision counts in a reconciliation in two steps. A claim x is a revision of a claim y when `revise` actions that count lead from x to y, in one step or several. That revision counts once x is in `(accepted *)` or y is outside it. `revision (claim, superseded)` is the relation of the revisions that count. A claim is replaced when a revision of it counts and it is no revision of that revision in turn; a claim that is not replaced is current. So a claim that is not accepted is replaced as soon as it has a revision, and an accepted claim is not replaced until a revision of it is accepted, so the graph holds candidate claims beside accepted ones.

| Case | Actions | Reading |
|---|---|---|
| A candidate | A is accepted; B supersedes A | B is not accepted: A and B are current. Once B is accepted, A is replaced |
| Two revisions unseen by each other | A is accepted; B supersedes A and C supersedes A, both accepted | A is replaced, and B and C are current. D supersedes B and C: once D is accepted, D alone is current |
| A candidate of a candidate | A is accepted; B supersedes A and is not accepted; C supersedes B and is accepted | C is a revision of A through B, so A and B are replaced |
| A restatement | A and B are accepted; B supersedes A; A supersedes B | each is a revision of the other, so neither is replaced and both are current. Had B not been accepted, B is replaced and A is current |
| A revision under a key the reader does not trust | A is accepted; B supersedes A in a `revise` signed by a key outside the reconciliation | A is current. In a reconciliation that trusts that key, A is replaced once B is accepted, and the diff of the two shows what believing that key changes |

Restating an earlier claim gives that earlier claim, so a way back that leaves the later claim replaced is a new claim that pins itself, such as "the fleet has 100 nodes under scaling order 12", and never a restatement.

A machine is revised the same way. An edit to a machine's bytes makes another machine with another hash, and a `revise` action names the new machine and the one it supersedes. A `sign` names the exact machine that judged, so a revision of a machine leaves every signed verdict as it stands. A machine's revision carries its assignments forward and does nothing else (Assignments and what a reader trusts). An assignment is no entry and has no revision: an `assign` puts it in force and a `withdraw` removes it.

A revision starts work, and a change is one revision with the work it starts. In the act that writes a revision of a claim, each claim that names the superseded claim as a premise, and that no claim supersedes, is built again: a new claim with the revision in that premise's place and the same conclusion, and a `revise` action in which it supersedes the claim it was built from. Every assignment of the claim it was built from applies to it, and it has no signed verdict yet, so each of those assignments is unsigned. A machine accepts it or rejects it, and a machine writes no claim. A claim that the work calls for, such as a revision of the conclusion or a NOT, comes through an interface: a person or a worker writes it. A revision of a conclusion starts the same work one claim further on, and the change has ended when no unsigned assignment among the current claims has every premise of its claim accepted.

A claim about a source states a question the source answers, the answer, and the source's own number for the version that gave it, such as a commit's hash or a release's number: "At commit A, the function `run` of `src/work.rs` reads …". The question's form is the language of the machine that asks the source. That machine accepts the claim when the source, at that number, gives that answer, so every runner gets one verdict, and the claim stays true.

What can become untrue is that the answer is the source's answer now, and an interface to the source keeps that current. The interface reads the claims assigned to the source's machine and asks the source each claim's question again. Where the answer is the same, it writes nothing, so the source's next number alone moves no claim. Where the answer differs, it writes the claim with the answer and the number that are so now, as a revision. Every assignment of the earlier claim applies to the revision, so the machine that judged the one judges the other. An answer that returns to an earlier one is a new claim, since its number is new. Such an interface writes revisions only, so a source moves only what the graph already holds.

A claim may state the source's number alone, such as "master of praxis has reached commit B", which holds while B is in master's history, so it stays true as master moves to later commits. The interface revises that claim last in each pass, so a store states, for each source, the number through which its claims were asked, and a reader who knows a later number sees that the store is behind. A claim that is to be judged again at every number, such as "the tests pass", is the conclusion of a claim with premises that names that claim as a premise, and a claim about one function is not. A question asks for the smallest thing the source's machine can ask for, such as a function and not the file that holds it, and a machine that asks for a smaller thing is a revision of the machine before it. An event in the source starts the interface, or whoever runs it does.

#### Assignments and what a reader trusts

The assignments say which machines are to judge which claims, and the machines and the keys a reader trusts say which actions count.

| Thing | Holds | Written by |
|---|---|---|
| The assignments | a claim and a machine: the machine is to judge the claim | `assign`, one at a time; `withdraw` removes the assignments whose `assign` actions it names |
| What a reader trusts | the machines and the keys the reader believes | no action: they are arguments of `reconcile`, and an interface keeps a person's tags for the ones the person uses |

Every action carries the key that signed it (The log). An action counts in a reconciliation when the reconciliation trusts that key, and a `sign` counts when the reconciliation also trusts the machine it names. A `revise`, an `assign`, and a `withdraw` each count only by that rule, so another party's actions steer a reader's current claims and assignments only when the reader trusts that party's key. A claim exists for every reader once written, and the key of its `claim` action filters nothing. An `assign` names a machine and never a key: a standing order is for a machine, and whoever trusts the machine works it.

`assignment (claim, machine)` is read in a reconciliation from the `assign` actions that count and that no counting `withdraw` names:

| An assignment of machine m to claim c applies to | Rule |
|---|---|
| claims | c, and each claim that `revise` actions that count lead to c, whether or not the revision is accepted yet, so a candidate has the machines that could accept it |
| machines | of m and the machines that such `revise` actions lead to m, each one the reconciliation trusts that no other one it trusts replaces, by the rule that replaces a claim without its condition on accepted |

So no assignment needs a new `assign` when a claim or a machine is revised, and a change of judge is tested against the earlier judge's whole record:

| The reconciliation trusts | Counts | Unsigned |
|---|---|---|
| v1 alone | v1's signed verdicts | v1 on the claims it has not judged |
| v1 and its revision v2 | v1's signed verdicts and v2's | v2 on every claim assigned to v1, a debt read as unsigned and paid at the rate a worker's query sets |
| v2 alone | v2's signed verdicts; none of v1's | v2 on every claim assigned to v1 |

Nothing is grandfathered. A machine that is to start with no history is assigned as a new machine and is no revision. The core takes an exact set of machines and never picks a latest one; an interface moves a person's tag along a machine's revisions.

Two sets of machines differ only in their machines, and all read the one set of claims: "commit A runs" is one claim, assigned to the machine of prod's deployer and to the machine of beta's, and no set of machines holds claims of its own. Sets compose by union in the interface that keeps them. No set stands before another: an accept counted in one forces nothing in another, and which one a person works first is that person's.

The assignments are the one reading that shrinks, and only planning reads them. They form an observed-remove set: the `assign` actions and the `withdraw` actions only grow, each `withdraw` removes the `assign` actions it names and no other, and an `assign` written in another store at the same time survives the merge. So stores converge by the union of their actions, the log only grows, and truth stays monotone, since `(accepted *)` reads no assignment.

A person's accept counts in every reconciliation that trusts the person's machine and the person's key, so one accept serves every reader that trusts both. A person judges through their machine: a claim that a person is to judge is assigned to that person's machine, and the person sees it among their unsigned assignments.

#### Work and a what-if

The graph starts nothing, and the core starts no work. A worker reads a reconciliation, takes an unsigned assignment whose claim has every premise accepted, runs the machine on the claim, and signs the verdict (Work). Realizing and a what-if are the same work read in two sets of machines: one that has the machines of those who act on the world, so that a claim not yet accepted becomes accepted, and one that also has the what-if machine, assigned to each claim to be supposed. No set a person acts on has the what-if machine; that is the protocol of the people who keep the sets, as the what-if machine is no special machine but one that reads nothing and accepts.

In a what-if, the what-if machine accepts each supposed claim, the claims that name it as a premise become work for the machines that judge them, and the reconciliation that trusts the what-if machine shows what the supposition leads to. A revision or an assignment made for the what-if is signed by a key kept for the what-if and trusted only where the what-if machine is trusted, so a reconciliation without that key reads none of it. The diff of the reconciliation without the what-if machine and the one with it is the what-if's result. A contradiction under the what-if is found by the one rule, and its provenance ends at the claim the what-if machine accepted. Every accept the what-if gains from another machine stands, on its exact claim, and counts in any reconciliation that trusts that machine, so realizing the supposition later takes only the work that acts.

A hospital asks what would follow if it prescribed aspirin to a patient on warfarin, with the NOT {the patient takes warfarin, the patient takes high-dose aspirin} in the graph and the pharmacy's interaction table assigned to it:

| Step | In the set that has the what-if machine | Accepted there | Reading |
|---|---|---|---|
| 0 | the pharmacist's accept of "the patient takes warfarin" counts | warfarin | nothing |
| 1 | the what-if machine accepts "the patient takes high-dose aspirin" | warfarin, aspirin | nothing: the NOT has no verdict |
| 2 | every premise of the NOT is accepted, so a worker takes up its assignment, and the interaction table accepts it | warfarin, aspirin, the NOT | a contradiction |

The set the hospital acts on never has the what-if machine, so in it the aspirin is not accepted, and nothing is prescribed.

Where the world can be copied, as code can, a what-if may also be done in fact: in a copy of the world that holds a store of its own, such as a git worktree with its own store. A command opens the store nearest the directory it starts in, so a worker started in the copy acts on the copy and signs its verdicts in the copy's store.

An act that cannot be repeated, such as a sent message or a deploy, is kept to once by three things. The first is Praxis's: one key signs one verdict of a machine on a claim, so an assignment with a signed verdict is never unsigned again for a reader who trusts its key, and a new claim, such as a claim built again, is the only new work. The second is the lease, under which one worker at a time works on one claim for one machine (The lease). The third is the worker's: a claim states what is so and never an instruction, so a worker that acts looks first and acts only when the claim is not yet true. Praxis cannot hold a worker to that, since the graph reads no statement. Work that ends with no verdict leaves no `sign`, so its assignment is unsigned still.

#### A change in the fleet

The example is a fleet whose size a person revises from 100 nodes to 10. In its graphs a rounded box is a claim with premises. The calculator is a machine that computes and is assigned to each claim with premises; the person's machine is assigned to the fleet's size; and the reader trusts both machines, the person's key, and the worker's key. A worker runs the calculator on each of its unsigned assignments whose premises are accepted, and signs each verdict. Each of t0 to t3 is the store after the actions its sentence names, and each reading is among the current claims.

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

At t1, the person writes "the fleet has 10 nodes" as a revision that supersedes "the fleet has 100 nodes", and accepts it. The revision is accepted, so it counts, and the earlier claim is replaced. In the same act the claim that named the earlier claim is built again with the revision; the calculator's assignment applies to it, and it has no signed verdict, so the assignment is unsigned. The claim it was built from is still current, since its revision is not accepted, and concludes nothing, since its premise "the fleet has 100 nodes" is replaced. No claim beyond it is accepted among the current claims any longer; among every claim, each is accepted as before.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator, its premise '100 nodes' replaced"]):::acc
  K1b(["built again with '10 nodes': unsigned"]):::que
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

Green is accepted, gray is not accepted, and yellow has an unsigned assignment. A dashed arrow is the conclusion of a claim that is not accepted.

At t2, the calculator judges the claim built again and rejects it, since 10 × 1,000 is not 100,000. A person or a worker writes "capacity is 10,000" as a revision of the conclusion, with the claim with premises that concludes it, a revision of the rejected claim, and the calculator accepts that claim. The claim accepted at t0 now has an accepted revision, through the rejected one, and is replaced. The next claim named the earlier capacity, so it is built again, and its assignment is unsigned.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again with 'capacity is 10,000': unsigned"]):::que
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

Green is accepted, gray is not accepted, and yellow has an unsigned assignment.

At t3, the calculator judges that claim. 10,000 is below 60,000, so it rejects the claim. A person or a worker writes the NOT of the capacity, the peak load, and "the fleet serves peak load", since the three are not all true, and assigns the calculator to it. When "the fleet serves peak load" was only ever a conclusion, it is no longer accepted, so no worker takes up the NOT: the NOT has no verdict, and the reconciliation has no contradiction. No unsigned assignment has every premise accepted, and the change has ended.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again: rejected by the calculator"]):::off
  H["The fleet serves peak load"]:::off
  X(["the NOT of the three: no verdict"]):::off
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

When the person has also accepted "the fleet serves peak load" through their own machine, it stays accepted from t0 to t3. Every premise of the NOT is then accepted, so a worker takes up its assignment, the calculator accepts it, and the reconciliation has a contradiction.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: accepted by the calculator"]):::acc
  C["Capacity is 10,000: a revision"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again: rejected by the calculator"]):::off
  H["The fleet serves peak load: accepted by the person"]:::acc
  X(["the NOT of the three: accepted by the calculator"]):::acc
  Z["contradiction: read, not stored"]:::bad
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

Green is accepted, gray is not accepted, and red is the contradiction.

| Claim | t0 | t3, a conclusion only | t3, also accepted by the person |
|---|---|---|---|
| The fleet has 100 nodes | accepted | replaced by its revision | replaced by its revision |
| Capacity is 100,000 | accepted | replaced by its revision | replaced by its revision |
| The fleet serves peak load | accepted | not accepted | accepted, in a contradiction |

#### The diff and its provenance

A reconciliation is a set of actions read with the machines and the keys a reader trusts, and `diff` compares any two:

| The two reconciliations | The diff shows |
|---|---|
| one reader's machines and keys, over a store's actions up to an earlier action and over all of them | what a change broke |
| one reader's machines and keys, over a store's actions before and after it took in another store's | what another's testimony changes |
| one set of actions, with a reader's machines and keys and with the reader's and another party's | what believing that party costs |

The diff is the one reading of something made worse, and it names two kinds of claim, each read among the current claims: a claim that was accepted in the first reconciliation, while neither it nor a revision of it is accepted in the second; and a claim that is in a contradiction in the second and was not in the first. A claim replaced by an accepted revision has changed and is in no diff. The contradictions of one reconciliation are its diff from the reconciliation of no actions. An interface prints each claim of a diff plainly, with a line of reason, that the claim no longer follows or that it cannot stand with the claims named, and shows its provenance. A person may narrow what is shown to chosen claims.

Provenance follows premises downward: from a contradiction to its NOT's premises, and from a claim to the accepted claim that concludes it and on to that claim's premises, until every branch ends at a claim a signed verdict accepted. For a claim newly in a contradiction, the provenance is the contradiction's, read in the second reconciliation. For a claim no longer accepted, it is the claim's own, read in the first, where the claim was accepted. The cause is the part of that provenance that the two reconciliations do not share: a revision that counts in one and not in the other, a signed verdict that one has and the other lacks, or a machine or a key that one trusts and the other does not. Across a change, the cause is the revision that started the change, as against the revisions its work brings. The provenance also lists each claim with each machine that accepted it, so a person can follow a diff down to a claim and a machine. For the fleet, with the claim also accepted by the person, the provenance ends at four claims, and "the fleet has 10 nodes" is the revision the person made at t1.

```mermaid
flowchart TB
  Z["in the diff: The fleet serves peak load"]:::bad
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

Red is the claim of the diff, green is accepted, and yellow is the cause; each arrow runs from a claim down its provenance. A contradiction does not single out any premise of its NOT, so the diff holds each premise that was accepted in the first reconciliation. An interface prints the contradiction once, under one of those premises, and lists the others on its line of reason; the interface chooses which premise, and a person's narrowing can set it. When that claim was only ever a conclusion, its provenance at t0 runs through the capacity to "the fleet has 100 nodes", the claim the person's revision replaced, so the cause is the same.

#### What a person sees

The reading before a change is taken as it stands, so an interface shows nothing that is accepted and unchanged. A person speaks in plain language to an interface and sees what a change disturbs, and never a premise, a conclusion, or a NOT. The three screens below are illustrations.

A what-if:

```text
> what if we cut the fleet to 10 nodes?

1 contradiction
  The fleet serves peak load
    cannot stand with: Capacity is 10,000 · Peak load is 60,000
    cause: The fleet has 10 nodes   (your what-if)

1 claim would change
  Capacity is 100,000  ->  Capacity is 10,000
```

The what-if, changed until the diff is empty:

```text
> and if each node also served 8,000?

nothing made worse

2 claims would change
  Capacity is 100,000  ->  Capacity is 80,000
  Each node serves 1,000  ->  Each node serves 8,000

1 claim not yet accepted in the world
  Each node serves 8,000   (your what-if)
```

The what-if made real:

```text
> do it

The fleet has 10 nodes        accepted by: the scaling crew
Each node serves 8,000        rejected by: the load test
```

| Shown | Meaning |
|---|---|
| the diff | what a change makes worse: claims no longer accepted and claims newly in a contradiction, each with its cause |
| claims that would change | what a change replaces by a revision |
| claims not yet accepted | the work still to do |
| contested claims | where signed verdicts differ, each machine and key named |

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

Approvals are claims and people judge through machines, so the controls that matter need no gate, and the one that does not has no place:

| Practice | In Praxis |
|---|---|
| Separation of duties: the person who requests is not the one who approves | the NOT {Bob requested P, Bob approved P} |
| Dual control: two people both accept | two people's machines assigned to one claim, both trusted with their keys, both accepting |
| The same approval again in each environment | none: a person's accept counts in every reconciliation that trusts the person's machine and key |

Shipping code is the same act everywhere. "Commit A runs" is one claim, assigned to the machine of beta's deployer, to the machine of prod's, and to the machine of a health check, and a reader trusts the three with their keys. Prod's deployer makes the claim so, its machine accepts, and the deployer's key signs the verdict; the health check's machine finds the claim so or not and accepts or rejects, and its worker's key signs. When the two disagree, the claim is contested, and that is a broken release read directly, with no state of its own. The way back is a new claim that pins the release, such as "release 8 runs commit Z", and not a restatement of the earlier claim: restating "commit Z runs" gives that earlier claim, on which the machine of prod's deployer already has a signed verdict, so its assignment is not unsigned and there is no work. A claim about the world that can become untrue again pins itself, as a premise pins the code at a commit.

A claim about a source carries the source's own number for the thing, and the source's machine asks the source:

| Field | The claim the graph holds | Its machine asks | The source's own number |
|---|---|---|---|
| Code | At commit A, the function `run` of `src/work.rs` reads `…` | git | the commit |
| A wiki | At revision 7, the section "On call" of page 12 reads `…` | the wiki | the revision |
| A conversation | In session S, the person wrote in message 14 `…` | the transcript | the message |
| Metrology | The gauge read within tolerance at calibration 13 | the calibration record | the calibration |
| Nautical charts | The chart is corrected through notice 23 | the notices | the notice |
| Land title | Parcel 12 is held under instrument 8841 | the recorder's index | the recording |
| Manufacturing | Lot 7 meets its specification | the lot's test record | the lot |
| Service health | 99.99% of release 8's requests are OK and under 100ms | the metrics | the release |

A difference between two sets of machines is always a difference in their machines:

| Wanted | In Praxis |
|---|---|
| A load test in staging and not in prod | prod's set does not have the load tester's machine |
| A deploy to us-west and to us-east | two deployers, each with a machine and a key |
| A deploy in two waves | a worker that works a query for the first wave, and later a query for the second |
| A scanner that judges a claim in beta and not in prod, while prod trusts the scanner for other claims | a second scanner, whose bytes skip that check, in prod's set |

Work across a company is the same graph, with people among its machines:

| A tracker's notion | In Praxis |
|---|---|
| A ticket | a claim |
| Blocked by | a premise |
| Assignee | an assignment of the claim to the person's machine |
| To do, in progress, done | unsigned, leased, accepted: read, never set |
| Assigned to me | the claims assigned to my machine |
| A board | a query on a reconciliation |

Dispatch by hand and dispatch without end are one loop. A person reads a reconciliation, the unsigned assignments and a what-if's diff, as a plan is read before it is applied, and then works a query of one claim or a selection. A worker that works without end works the query `*` each time actions arrive, as a controller reconciles in a loop. Neither puts a schedule in the log.

### The log

The log is a store's set of actions, and nothing in it changes. Its actions are a closed set of five, each done by being written and named in the imperative present; an action marks an intention and reports nothing that occurred:

| Action | Records |
|---|---|
| `claim` | a claim's entry, once: a claim already in the store gives its id and writes nothing |
| `revise` | a revision and each entry it supersedes: claims, or machines. For a claim, each claim built again is a `claim` action and a `revise` action of its own, in the same act |
| `assign` | an assignment: a claim and a machine |
| `withdraw` | the `assign` actions whose assignments it removes |
| `sign` | a signed verdict: a claim, a machine, and the verdict the machine gave on the claim, accept or reject |

No action declares what a reader trusts: belief is the reader's and is no testimony.

An action is an entry, in the one form every entry takes (A claim's entry): `action <length>\0`, then these lines.

| Line | Holds |
|---|---|
| `after <action id>` | each action it was written after, in the order of the ids; a store's first action has none |
| `type <word>` | `claim`, `revise`, `assign`, `withdraw`, or `sign` |
| the type's lines | `claim`: `claim <id>`. `revise`: `revision <id>`, then `supersedes <id>` for each entry it supersedes, in the order of the ids. `assign`: `claim <id>`, then `machine <hash>`. `withdraw`: `assign <action id>` for each, in the order of the ids. `sign`: `claim <id>`, then `machine <hash>`, then `verdict <word>`, where the word is `accept` or `reject` |
| `key <key id>` | the key that signs the action |
| `signature <hex>` | the key's signature over every line before this one |

An action's id is the SHA-256 of that form, so one action is one action in every store. The key is the action's one writer, and no line names an owner or a time. A time that matters is part of a claim's statement.

A key is an SSH public key, and its id is the SHA-256 of the key's encoding in the SSH protocol, written as a hash is: the digest OpenSSH shows as the key's fingerprint. A signature is an SSH signature in the namespace `praxis`, the one `ssh-keygen -Y sign` makes, which the manual describes as "Cryptographically sign a file or some data using an SSH key" [5]. The signed data is the action's lines before its `signature` line, and the `signature` line holds the signature's bytes in hex. An SSH signature holds its public key, so an action is checked from the action alone:

| Check | Holds when |
|---|---|
| the key | the public key in the signature has the id on the `key` line |
| the signature | it is that key's signature, in the namespace `praxis`, over the lines before the `signature` line |

The log writes no action that fails either check, and a store that takes in another store's actions checks each the same way, so every action of every log is signed. The signed lines hold the actions the action was written after, so a signature fixes the action's place and cannot be used again elsewhere. A key's holder signs at an interface's boundary, as git signs a commit with an SSH key, and no private key enters the core. A person, a worker, a deployer, and a model's session are each a key, and the key's id is the one name Praxis has for any of them.

A `sign` is written after its work and holds none of it. The log runs no machine, so it takes the verdict as its signer gives it, and the signature makes the signer answerable for it. Two rules of the log bound a `sign`:

| Rule | The log refuses |
|---|---|
| Every `sign` is under an assignment | a `sign` whose machine no `assign` names on its claim. An `assign` names the machine on the claim when no `withdraw` names the `assign`, its machine is the machine or one the machine revises, and its claim is the claim or one the claim revises. The check reads every `assign`, `withdraw`, and `revise` of the log, whichever key signed each, since the log reads no reader's keys |
| One key signs one verdict of one machine on one claim | a second `sign` under the same key that names the same machine and the same claim |

One store's writes are in one order. A write is one transaction, and its action names, as `after`, each action of the store that no other action of the store names: one action, or several just after the store took in another store's. So two writers on one store never fork it, a partition is another store, and two stores' actions meet only when one store takes in the other's. An act that writes several actions chains them, each naming the one before. `after` serves no reading of truth and has four uses: two acts that name the same things stay two actions, so an assignment made again after a `withdraw` is in force; a store's past is read as an action and every action before it; an action's id holds the ids it names, so no action is backdated or dropped unseen; and two stores find what each lacks by walking back from their last actions. Where a sequence needs an order, the order of the actions is that each action comes after those it names, with ties in the order of the ids.

The log refuses a claim that breaks a claim's shape (A claim's entry), a premise or a conclusion that is no claim, an assignment whose claim is no claim, a `withdraw` that names an action that is no `assign`, a revision that supersedes itself, a revision across kinds, an action whose key or signature fails its check, a `sign` under no assignment, and a second `sign` of one machine on one claim under one key. A hash's kind is read from the actions: a claim is a hash that a `claim` action made, and a machine is one that an `assign`, a `sign`, or a revision of a machine names. A machine's bytes enter the CAS in the act that gives them.

### The lease

A lease is a mutex on one claim and one machine, with one holder and no roles, and its holder is a worker. Work is outside the core, so the worker takes the lease before it works. A lease ends when its holder is found dead, or when its assignment gains a signed verdict and is unsigned no longer, and nothing else releases it. Two machines can be worked on one claim at once, each under its own lease, and one signed verdict counts in every reconciliation that trusts its machine and its key, so an assignment is worked once however many readers trust both.

Every property of a system is the intersection of a safety property, that nothing bad happens, and a liveness property, that something good eventually happens [6]. The lease's safety is that one worker at a time works one claim for one machine, and it needs no clock: the fencing token gives it at the resource, and possession gives it across stores (Many stores). The lease's liveness is that the work of a worker that died is taken up again, and it needs a failure detector, a means of finding the holder dead [8]. On one kernel the detector is exact, since the kernel sees a process end and frees what the process held. Between hosts no detector is exact: with no bound on how long a step or a message takes, a host that crashed cannot be told from one that is slow, and every protocol for agreement can fail to end, even with only one faulty process [7]. Partial synchrony, a bound that holds from some unknown time on, "lies between the cases of a synchronous system and an asynchronous system" [9], and under it a period with no word from the holder stands for the holder's death. A lease in the literature is a lock granted for such a period [10], and between hosts a file lock is one too: "The purpose of a lease is to allow a server to remove stale locks that are held by a client that has crashed or is otherwise unreachable" [11].

A lease therefore takes one of two forms, by where its workers run, and the design holds both:

| Form | Its workers | The holder is found dead | Clock |
|---|---|---|---|
| A lock held by the worker's process and the run it starts | On the store's host | When both have ended, by the kernel | None |
| A lock held for a period | On hosts that share the store | When its period passes with no renewal | The store's one clock |

In the second form, the worker calls `lease` with the period within which it will call again, and each later call that shows the lease's fencing token renews it. The period is the worker's argument, since only the worker knows how long a step of its work takes.

Each taking of a lease on a claim and a machine carries a number that only grows, a fencing token: "a fencing token is simply a number that increases (e.g. incremented by the lock service)" [1]. `lease` gives the token to the worker, and the worker shows it to the resource it acts on, which checks it, since "this requires the storage server to take an active role in checking tokens, and rejecting any writes on which the token has gone backwards" [1]. The log never checks a lease: `sign` takes a verdict whatever became of its worker's lease. A person present takes no lease.

The lease serves planning, the avoiding of work done twice, and truth needs none. Signed verdicts only accumulate. Of two workers under one key that work one assignment, the first `sign` is written and the second is refused; two workers under two keys both sign, and where their verdicts differ the claim is contested. A lease, or an authority that assigns claims (Many stores), keeps the cost of the same work from being paid twice, and whoever works chooses to hold one or not. Without one, an act on the world may be done twice, and that is accepted. The leases are live state outside the log, and the log reads none.

## The CAS

The CAS holds bytes named by their SHA-256, written as 64 lowercase hex digits. Storing bytes already stored changes nothing, and nothing in the CAS changes. The CAS knows no claim and no machine. A blob is bytes: there is no manifest and no tree format. A machine's bytes are a blob.

## Machines

A machine is one executable: its bytes, named by their hash, which whoever does the work runs with no arguments.

| Channel | Carries |
|---|---|
| stdin | the context |
| stderr | the trace |
| exit code | 0 accepts; 1 rejects; any other code is no verdict |

The exit codes are those of `test`, which "exits with one of the following values": 0, "expression evaluated to true"; 1, "expression evaluated to false or expression was missing"; and more than 1, "An error occurred" [4].

A machine reaches its verdict by computing, by asking a model, by asking a person, or by acting on the world, and Praxis reads its exit code and nothing else of how. A machine names every setting in its own bytes, such as its model and its prompt, so a change to a setting makes another machine. A machine writes nothing to the graph: it is handed a claim's context and no store, and whoever ran it signs its verdict. A machine that acts on the world gives a verdict and nothing else, so what its work makes, such as a commit or a sent message, stays in the world. A claim states what is to be so and never names a thing its work has yet to make, and such a thing enters the graph only as a claim that an interface writes after it looks at the world.

A verdict covers what its machine read. A claim's premises are what a revision reaches, so when a machine reads a thing that no premise names and that thing changes, no revision reaches the verdict. `follows` therefore reads its context and nothing else, and a machine that asks a source judges a claim that carries the source's number (Truth over time). A machine that acts on the world looks afterward, and its exit code is what it finds.

| Machine | It reaches its verdict by | It exits |
|---|---|---|
| a calculator | computing | 0 when the claim's arithmetic holds, 1 when it does not |
| `follows` | asking a model whether a claim's premises give its conclusion | 0 on the model's yes, 1 on its no or when the model says neither, more than 1 when no model answers or the claim has no premises |
| a person's machine | showing the claim to a person and asking | 0 on the person's accept, 1 on the person's reject, more than 1 when no person answers |
| the what-if machine | nothing: it reads nothing | 0 |

| Outcome | End |
|---|---|
| exit 0 | a verdict of accept, which whoever ran the machine signs |
| exit 1 | a verdict of reject, which whoever ran the machine signs |
| any other exit, a signal, or the time limit | no verdict: nothing is signed, and the assignment is unsigned still |

An exit above 1 says that a machine gave no verdict, because its run failed or because the claim is not one the machine judges, and never that a machine was unsure. A machine that is unsure rejects, since a reject states only that its machine did not accept the claim, and a machine run again until it is sure would be a retry.

Whoever runs a machine bounds the run. The machine leads its own process group, and when it exits, whatever it left in its group is killed. A run has a time limit, which is the runner's, since whether a machine ever ends cannot be decided [12]: at the limit, SIGTERM goes to the group, then SIGKILL after a grace.

A person's machine shows the claim and asks the person, as `follows` asks a model. It holds no key and checks no signature: a verdict is a person's by the key that signs it. A machine meant for one person carries that person's name, the id of the person's key, in its bytes, so it is another machine than every other person's, and an assignment to it says who is to judge. Anyone can run it, and its verdict counts for a reader only under a key the reader trusts. A person who changes keys revises their machine, and the revision carries their assignments forward.

Work happens once, and nothing in Praxis runs a machine a second time to check a record. A reader who doubts a signed verdict trusts the machine without the key, runs the machine, and signs a verdict of its own. A machine that computes gives every runner the same verdict. A machine that asks a model or a person can give another, and a reader who trusts both keys then reads the claim as contested.

A machine's trace is its stderr, and its format is the machine's: Praxis reads none and keeps none, since work writes nothing. Whoever ran the machine has the trace of that run, and an interface shows its bytes as the machine wrote them.

### Context

```text
context = "statement" record(the claim's statement)
          for each premise, in the order of the ids:  "premise" record(its statement)
          with a conclusion:  "conclusion" record(its statement)
record(value) = " " byte-length(value) "\n" value "\n"
```

A length, not a delimiter, ends each value, so the form is total over any bytes. A claim's context is a machine's one input. It includes no id, because a machine cannot reach Praxis and could do nothing with one, and it holds statements only.

## Work

### Unsigned assignments

An assignment is unsigned in a reconciliation when it is in the reconciliation's assignments (Assignments and what a reader trusts) and its machine has neither an accept nor a reject on its claim. Unsigned is a reading of the log, as accepted is, and nothing writes it: no queue exists. A worker takes up an unsigned assignment whose claim is current and has every premise accepted, which is a query (Derived vocabulary), and the log refuses no `sign` for coming early: an accept of a claim whose premises are not yet accepted stands and waits, since no reading depends on the order of the signed verdicts. An unsigned assignment under a live lease is leased.

### Work and its `sign`

Work is getting a verdict: one run of a machine on a claim's context. Whoever trusts the machine does it, outside the core, and it writes nothing. `sign (claim, machine, verdict)` records the verdict and runs nothing, so the two are done in order by whoever works:

1. Build the context from the claim.
2. Run the machine's bytes on the context, under a time limit.
3. On exit 0 or 1, call `sign` with the verdict, under the runner's key. On any other end, sign nothing.

A runner runs only a machine it trusts: a reconciliation gives the bytes of each machine its reader trusts, where the store has them, and the bytes of no other.

Every `sign` is under an assignment (The log), so no verdict stands apart from a standing order, and a claim built again from a judged claim is unsigned for each machine that judged it, a person's among them. To judge a claim that no `assign` gives to a machine, an interface writes the `assign` and then does the work.

### A worker's loop

A worker is an interface, and its loop is its own:

1. Read a reconciliation of the store as it is, with the worker's machines and keys, the worker's own key among them. Take an unsigned assignment in the worker's query whose claim has every premise accepted. If there is none, stop.
2. Take the lease of the claim and the machine, waiting while another worker holds it, and go to 1 when the assignment is unsigned no longer.
3. Do the work, holding the lease, and `sign` the verdict with the worker's key.
4. Go to 1.

The readings do not depend on the order of the signed verdicts, so a worker takes assignments in any order. Each pass reads the store again, so an assignment that a signed verdict makes ready is also worked. In one pass a worker does not run again a machine that gave no verdict on a claim, since a pass has to end. A machine that asks a person asks whoever is at the worker's terminal, so a person works their own unsigned assignments by starting a worker. The core starts no worker; when to work, and how much, belongs to whoever starts one.

### An author's loop

An author is an interface, and its loop is its own. An author writes claims and assignments and accepts nothing: a claim it writes is accepted only by a machine assigned to it. So a person, a model's session, and a script author alike, and a wrong proposal is a claim that stays not accepted.

1. Take a claim that is not accepted. The first is a claim a person acts on, which the person writes.
2. Search the store for a claim that states it, and for claims that give it.
3. Propose premises that give the claim, write the claim with those premises and that conclusion, and assign a machine to it.
4. Take each premise in turn. A claim the store holds is named as it is. A question a source answers is written with its answer and assigned to the source's machine (Truth over time). A statement a person is to judge is assigned to that person's machine. Any other premise is not accepted, and step 1 takes it.
5. Where a claim just written cannot stand with claims the store holds, write the NOT of them and assign a machine to it.

The loop runs backward from what is to be shown, so a premise that is not accepted is work still to do: the claims a loop has not finished are its plan. A claim is divided until a machine judges each part from its context, and a claim has no smaller unit than that. A source's text enters as the answer to a question that a premise poses.

A source of prose, such as a wiki, is brought in by the same loop. For each section, the claim a person acts on is that what the section says is so: "What the section 'On call' of page 12 says is so". Its premises are the section's text, as the source's answer at a revision, and each proposition the text states. Whether those propositions are what the text states is a claim a machine judges, as any claim is, and the loop takes each proposition in turn, to a question another source answers or to a person. A source just brought in therefore reads not accepted, and each proposition is work still to do. When the section changes, the interface to the source writes its text as a revision, and the claim with premises is built again with the new text and the earlier propositions. What the section says is so no longer follows until a machine accepts that claim, or, where the new text states other propositions and a machine rejects it, until an author writes a revision of it with the new propositions and a machine accepts the revision.

The claim a person acts on is written whether or not it joins any claim the store holds. Every other claim with no premises that the loop writes joins the claims a store holds in one of three ways: as a premise of a claim with premises, which is AND; as the premise of a second claim with the same conclusion, which is OR; or under a NOT. A claim that joins in none of them is not written. Two statements of one meaning are two claims, and a claim with premises each way states that they are equivalent (Premises and a conclusion).

A statement stands alone. A machine is handed statements only, so a statement names each thing it speaks of and is read with no other text. It states one proposition, as a claim has one conclusion.

The search is the author's own, as a worker's query is a worker's, and so is how much of a store an author sets a claim against: every pair of claims in a small store, or the claims that share a premise in a large one. A search that misses leaves one meaning in two claims, or a NOT unwritten, and never an accept. Which machine an author assigns is the author's choice also: any machine may be assigned to any claim, and a second machine assigned to the claims a first one judged is compared with it where the two leave a claim contested.

## Many stores

Praxis is many stores that sync, not one store with many workers. One store is the case of one, and one source of truth remains possible under many stores. A store's log is a set of actions, and a merge of two stores is the union of the two sets, so a merge cannot fail and takes no judgment: every reference is a hash, and two writes never meet in one name.
`(accepted *)` only grows under a merge. A merge can make a claim follow that neither store held, from one store's premise and the other's claim with premises, and it can show a contradiction, a contested claim, or two current revisions of one claim; each is a reading of the merged set, and none is a failure. A merge of logs is no merge of beliefs: one set of actions reads three ways, with one party's machines and keys, with the other's, and with the union of the two, and the diff of those reconciliations is where the two parties disagree, each down to a claim and its machines. Praxis merges without judgment and never resolves: no neutral rule picks which belief to drop.

Praxis serves central planning and competition from the same core. Under central planning, everyone reads with one set of machines and keys, and an authority gives each unsigned assignment to a worker by a lease, which is scheduling and changes as fast as work does; a worker is kept off a claim by never holding it, the authority leaving the claim out of the worker's store. The lease's fencing token lets the resource a worker acts on refuse a worker whose lease another has since taken (The lease). Under competition, each party reads with its own machines and keys, workers work with no lease, every signed verdict stands, and an act done twice is accepted.
## The query

### Grammar

```text
query    = set | "(" "sort" order set ")"
order    = "created" | "(" "topo" relation ")"
set      = "*" | literal | name
         | "(" "union" set set ")" | "(" "intersect" set* ")"
         | "(" "minus" set set ")" | "(" "image" relation set ")"
         | "(" "accepted" set ")"
         | "(" "match" literal ")"
relation = name | "(" "converse" relation ")" | "(" "closure" relation ")"
         | "(" "union" relation relation ")" | "(" "intersect" relation relation* ")"
         | "(" "minus" relation relation ")"
literal  = '"' (any character but '"' or '\', or '\' then any character)* '"'
name     = [a-z] [a-z0-9-]*
```

A term's place says whether it is a set or a relation: the first term of `image`, the term of `converse`, `closure`, and `topo`, and the terms of an operator in such a place are relations. Printing a term and parsing the text give back the term. A parse error names what the grammar expected, what it found, and the character offset.

### Semantics

| Term | Value |
|---|---|
| `*` | every claim |
| `"px-17"` | the claim with that number in this store, or the claim or machine with that id; ∅ if none has it |
| a name, as a set | a set an interface added |
| `(union A B)`, `(minus A B)` | A ∪ B, A ∖ B, of sets or of relations |
| `(intersect A B …)` | A ∩ B ∩ …; of sets, any number of terms, and `*` is its identity, so `(intersect)` is every claim; of relations, one or more |
| `(image R S)` | everything one step of R reaches from S: `{y : x ∈ S, (x, y) ∈ R}` |
| `(converse R)` | R reversed: `{(y, x) : (x, y) ∈ R}` |
| `(closure R)` | R followed one or more times: the least transitive relation containing R |
| `(accepted S)` | the claims of S accepted among S (Signed verdicts and accepted) |
| `(match "text")` | the claims whose id, `px-N`, or statement contains the text, ignoring case; a statement is read as UTF-8, with invalid bytes replaced |

A query's value is a sequence of claims and machines. A set's is its members in creation order, the order of the actions (The log) applied to the action that first names each. A sort is outermost and takes one set:

| Query | Sequence |
|---|---|
| a set, `(sort created S)` | S in creation order |
| `(sort (topo R) S)` | S with each member before every member of S that `(closure R)` reaches from it, so a member S leaves out still carries the order; ties in creation order; on a cycle, the oldest member left first |

A reconciliation interprets the names. The core supplies one operator, `accepted`, and these relations, and no other reading keeps a name in the core:

| Relation | From, to | Holds |
|---|---|---|
| `premise` | a claim, a claim | each claim with each of its premises |
| `conclusion` | a claim, a claim | each claim with its conclusion |
| `revision` | a claim, a claim | each revision that counts, with the claim it supersedes (Truth over time) |
| `assignment` | a claim, a machine | the assignments (Assignments and what a reader trusts) |
| `accept` | a claim, a machine | each accept: a signed verdict of accept whose machine and key the reconciliation trusts |
| `reject` | a claim, a machine | each reject: a signed verdict of reject whose machine and key the reconciliation trusts |
| `lease` | a claim, a machine | the live leases, when the reconciliation is of the store as it is; empty otherwise. It is the one relation not read from actions |

An interface adds named sets of its own to a reconciliation before it queries it; the named sets are data, and that is the plugin seam. A name the reconciliation lacks is an error.

### Derived vocabulary

Each adjective of this file is a query. A capital letter stands for the query of an earlier row.

| Reading | Query |
|---|---|
| premises of x | `(image premise "x")` |
| the claims that name x as a premise | `(image (converse premise) "x")` |
| the conclusion of x | `(image conclusion "x")` |
| the claims that conclude x | `(image (converse conclusion) "x")` |
| claims with premises | `(image (converse premise) *)` |
| N, the NOTs | `(minus (image (converse premise) *) (image (converse conclusion) *))` |
| replaced | `(image (minus (closure revision) (converse (closure revision))) *)` |
| C, current | `(minus * replaced)` |
| A, accepted as a person sees it | `(accepted C)` |
| not accepted | `(minus C A)` |
| accepted, and not accepted without x | `(minus A (accepted (minus C "x")))` |
| contested | `(intersect (image (converse accept) (image accept *)) (image (converse reject) (image reject *)))` |
| in a contradiction | `(image premise (minus (intersect N A) (image (converse premise) (minus * A))))` |
| O, a relation: the unsigned assignments | `(minus assignment (union accept reject))` |
| U, with an unsigned assignment | `(image (converse O) (image O *))` |
| ready for a worker | `(minus (intersect U C) (image (converse premise) (minus * A)))` |
| leased | `(image (converse lease) (image lease *))` |
| assigned to me | `(image (converse assignment) "<my machine>")` |
| the machines that accepted x | `(image accept "x")` |
## Interfaces

Each interface translates its own protocol into `core`'s functions and reaches nothing past `core`: a person's keystrokes, an LLM session's tool calls, a script's arguments, a worker's loop, a source's event. Every write is one of the log's actions, so the log's refusals hold for every interface. A claim is named by its `px-N` or by its id in each of them, and every function of `core` that takes a claim takes either. An interface's own state, such as a person's selection of claims, its tags for the machines and the keys a person trusts, and the person's machine and key, belongs to the interface and enters no store. A reconciliation that trusts no machine and no key reads no claim as accepted and has no assignment: an interface offers a first tag that trusts the person's own machine and key.

`core`'s functions are the acts and reads this file names, each whole and callable alone. Each act that writes also takes the key that signs: the key's id, and a function that signs an action's lines. The lines hold the store's last action and are known only in the act, so the act asks for each signature, and the private key stays at the interface's boundary.

| Function | Takes | Gives |
|---|---|---|
| `open` | where the store is | the store |
| `claim` | a statement, or premises and a conclusion | the claim |
| `revise` | a claim and the claims it supersedes, or a machine's bytes and the machines it supersedes | the revision |
| `assign` | a claim, and a machine by its hash or its bytes | the assignment |
| `withdraw` | the `assign` actions to remove | — |
| `sign` | a claim, a machine, and a verdict | the signed verdict |
| `lease` | a claim and a machine; the second form adds the period | the lease, once held, with its fencing token |
| `reconcile` | a store and a set of its actions, for those actions and every action before them; the leases held now, or none for the store's past; and the machines and the keys a reader trusts | the reconciliation: each claim with its statement, its premises, its conclusion, and its `px-N`, each trusted machine with its bytes where the store has them, the relations a query reads, and `accepted` |
| `query` | a reconciliation and a term | a sequence of claims and machines |
| `diff` | two reconciliations | the claims no longer accepted and the claims newly in a contradiction, each with its provenance and its cause |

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
| Work that the core starts, or a worker that the core starts |
| A machine that the core runs, or that anything runs a second time to check a record |
| An input to a machine beside a claim's context |
| A machine's writer or owner |
| A special machine: one that holds a key, one that checks a signature, or a person apart from the machine that asks the person |
| A mode on a machine |
| A kind or a role of machine: one that checks a claim apart from one that makes it so |
| An assignment to a key, or a `sign` that names no machine |
| A retry: a second verdict of one machine on one claim under one key |
| A time in an entry |
| A reader's machines or keys written to the log, named in a claim, or named in an assignment |
| A condition on an assignment: an assignment is a claim and a machine and nothing more |
| A reading that depends on the order in which actions arrived |
| A reading of truth that reads a revision or an assignment |
| A second word, or a tense, for accepted in a second set of claims |
| A branch head, or any name for a line of the log, held by the store |
| A worker, or a schedule of who works on what, held in the log |
| An order of sets of machines, such as beta before prod, held by Praxis |
| An action added for one reading |
| A rule that resolves two parties' beliefs |
| A claim's material, or its projections: a rendering of claims is no part of the graph |
| A trace's format read by Praxis, or a trace kept in an entry |
| A file, folder, or configuration of a store kept by hand |
| A name that finds a machine or a claim, beside its hash and a store's `px-N` |
| The log reading the live state |
| A second door into `core` beside its functions |
| A second action that records a verdict beside `sign` |
| An interface that reaches another |

---

## Sources

[1] [Kleppmann, "How to do distributed locking"](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html)
[2] [Lecture notes on truth maintenance systems](https://cis.temple.edu/~giorgio/cis587/readings/tms.html)
[3] [Hellerstein and Alvaro, "Keeping CALM: When Distributed Consistency Is Easy"](https://arxiv.org/abs/1901.01930)
[4] `test(1)`, EXIT STATUS, in the macOS manual at `/usr/share/man/man1/test.1` (no URL)
[5] `ssh-keygen(1)`, `-Y sign`, in the macOS manual at `/usr/share/man/man1/ssh-keygen.1` (no URL)
[6] [Alpern and Schneider, "Defining Liveness"](https://doi.org/10.1016/0020-0190(85)90056-0)
[7] [Fischer, Lynch, and Paterson, "Impossibility of Distributed Consensus with One Faulty Process"](https://doi.org/10.1145/3149.214121)
[8] [Chandra and Toueg, "Unreliable Failure Detectors for Reliable Distributed Systems"](https://doi.org/10.1145/226643.226647)
[9] [Dwork, Lynch, and Stockmeyer, "Consensus in the Presence of Partial Synchrony"](https://doi.org/10.1145/42282.42283)
[10] [Gray and Cheriton, "Leases: An Efficient Fault-Tolerant Mechanism for Distributed File Cache Consistency"](https://doi.org/10.1145/74850.74870)
[11] [Haynes and Noveck, eds., "Network File System (NFS) Version 4 Protocol", RFC 7530, section 9.5](https://www.rfc-editor.org/rfc/rfc7530#section-9.5)
[12] [Turing, "On Computable Numbers, with an Application to the Entscheidungsproblem"](https://doi.org/10.1112/plms/s2-42.1.230)
