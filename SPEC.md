# Praxis

Praxis is the language of knowledge and work. Its graph is made of claims, and a claim is a proposition and a task at once. A machine runs on a claim and proves it or does not, a key signs the run's exit into a log, and an agent's view of the log is a function of its actions and of the machines and the keys the agent trusts.

This file is the design, and the code implements it. Every implementation detail is decided again from this file against the technology at hand. The formats that something outside one implementation depends on are part of the design: the encodings of a claim and an action, from which every store computes the same ids; a machine's context, which machines are written against; and the query's grammar, in which agents write. The open questions and the work are kept outside this file.

```mermaid
flowchart TB
  ifc["agents: a person, an LLM session, a script, through interfaces"]
  log[("the log: claim, revise, assign, withdraw, sign")]
  m["machine: one executable; a claim in, an exit out"]
  rec["view: a set of actions, and the machines and keys an agent trusts"]
  rd["a view: the relations, and accepted"]
  live[("live state: the leases")]
  cas[("the CAS: bytes by hash")]
  ifc -- "an action, signed by a key" --> log
  ifc -- "work: a claim on stdin; exit 0 proves it" --> m
  log --> cas
  log --> rec
  rec --> rd
  rd -- "a query" --> ifc
  ifc -- "an agent's lease" --> live
```

Agents write actions to the log through interfaces, and the log checks an action's signature before it writes the action. A view is a function of actions and of the machines and keys an agent trusts, and an agent that works reads it, takes a lease, does the work, and signs the exit.

## The design in nine statements

Every section of this file applies these statements, and where a section disagrees with them, the statements prevail. A change to the design is a change to these statements first.

1. The log's actions are of five types: `claim`, `revise`, `assign`, `withdraw`, and `sign`.
2. Every action is signed by a key, and Praxis checks the signature.
3. A machine is an executable. Run on a claim, it exits 0 when it proves the claim, 1 when it does not, or neither.
4. A machine proves a claim by computing, by asking a model, by asking a person, or by making the claim so.
5. Work is one run of a machine on a claim. It happens once, outside the log, and writes nothing.
6. A `sign` records a run's exit: it names a claim, a machine, and the exit.
7. An `assign` asks that a machine run on a claim until a `withdraw` ends it. Every `sign` is under one.
8. A view is the log read with the machines and the keys an agent trusts. An agent's view includes a `sign` when the agent trusts the machine that the `sign` names and the key that signed it, and that `sign` counts.
9. Two counting `sign` actions on a claim, one of exit 0 and one of exit 1, make it contested, and nothing resolves it.

## Principles

| Principle | Rule |
|---|---|
| Bytes only | Praxis stores, hashes, and hands on bytes, which are a claim's statement and a machine, and it leaves files, repositories, and version control to the agents. |
| No approval gates | No human gate stands between a machine's exit and the `sign` that records it. |
| A machine proves and a key signs | A machine proves a claim and a key signs actions, and neither does the other's work: no machine holds a key or checks an action's signature, nothing is assigned to a key, and no machine is special or has a mode, since what a machine does is its bytes and which claims it runs on are its assignments. |
| Signed actions | Every action carries its key's signature, which Praxis checks, so a record is what the agent that holds its key says and answers for, and whether to believe it is left to the agent that reads it. |
| Work outside the log | Work is one run of a machine on a claim, and the core runs no machine and starts nothing: the agent that does the work runs the machine and signs the exit, and the log records the `sign` and nothing of the run. |
| One `sign` from each key | One key signs one exit of one machine on one claim, and the log refuses a second, because a machine that could be run again until it proved a claim would prove anything. |
| The promise | Praxis represents the exits its keys signed for its machines, never the world itself: a claim is accepted only because an `accept` names that exact claim or because it is derived from accepted claims, and every `sign` is kept forever. |
| An agent's machines and keys | The log is a shared set of signed actions, and which machines and which keys to believe is each agent's, so accepted has no absolute form: the machines and the keys are arguments of `view`, and no action writes them. |
| The logic is the graph's | How accepted flows through premises (AND) and through several claims with one conclusion (OR), modus ponens, and how a contradiction is read are fixed, and each claim written in that logic, a claim with premises or a NOT, is a claim a machine proves. |
| No order beside what actions name | Every view is a function of a set of actions, so no view depends on the order in which actions arrived, and an order comes only from what an action names: the actions it was written after, the claims a revision revises, and the `assign` actions a `withdraw` removes. |
| Closed actions, open queries | The log's actions are a closed set of five, and every view and every query is a function of them that adds no action; truth is monotone, since accepted among every claim reads no revision and no assignment and never shrinks as actions, machines, or keys are added. |
| Each change at its own rate | An assignment changes as intent changes, while which agent works on what, and when, changes as fast as work does, so it lives in the lease and in the query an agent reads, never in the log. |
| No names | Every reference is a hash, or a store's own number for a claim, and nothing is found by a file's name: a machine is the hash of its bytes, so an edit makes another machine, and a key is the hash of its public key, which is the one name of an agent, such as a person, a script, or a deployer. |
| Nothing kept by hand | No file, folder, or configuration of a store is edited by an agent, since everything in a store enters through an action that an agent writes through an interface. |
| Each object in its own shape | A machine's context is length-prefixed records, a machine is a command, a query is an s-expression, and configuration is arguments. |
| Structure in words and arguments | A distinction is a word or an argument, never a turn of English: accepted is one word that takes a set of claims, and no second word or tense stands for a second scope. |
| Fix forward | The log only grows, so a correction is a new action beside the old one. |
| Prose, not a formal model | The design is this file's prose, which restates known literature, and no formal model is written. |

## What is written

A store contains three things: claims, the actions of its log, and the bytes of machines. Each is named by the hash of its bytes, and none of them changes once written.

### A claim

A claim is an entry of a statement, premises, and a conclusion:

| A claim's | Holds | Read by |
|---|---|---|
| statement | bytes | machines only |
| premises | a set of claims, possibly empty | the graph |
| conclusion | one claim, or none | the graph |

The graph reads no statement: a language exists only once a machine reads a claim. So a statement's language is its machine's, and the language that is Praxis's own is the structure of claims and what is read from the exits signed on them.

A claim contains no time and no machine, since assignments and `sign` actions name it from outside. "Commit A runs" is one claim, and one deployer's machines and another's each run on it.

#### The shapes of a claim

| Premises | Conclusion | The claim states |
|---|---|---|
| none | none | its statement |
| one or more | one | that its premises imply its conclusion |
| one or more | none | that its premises are not all true |
| none | one | nothing: it is refused, since it would mean only that its conclusion is accepted |

A claim with no premises has a statement, and an empty one is refused.

A claim with premises has no statement. Its premises and its conclusion, or the lack of one, are all it states, so words beside them would make one claim two.

#### An entry's bytes and its id

An entry, a claim or an action, is its bytes, and its id is the SHA-256 of those bytes. Nothing is added to them: no header, no separator, and no closing byte.

| Entry | Its bytes |
|---|---|
| a claim with no premises | its statement |
| a claim with premises | its lines: `premise <id>` for each premise in the order of the ids, then `conclusion <id>` when the claim has one |
| an action | its lines (The log) |

Each line ends in a newline, the one byte that separates two lines.

The bytes decide which a claim is. Bytes that are wholly `premise` and `conclusion` lines are a claim with premises, and any other bytes are a statement. So no bytes read two ways, and no statement is the lines of a claim with premises.

A statement that something outside Praxis already names by the SHA-256 of its bytes has that name as its id, as a commit has in a git repository that uses SHA-256 (Truth over time).

So the same bytes are one claim in every store: one statement is one claim, and one set of premises with one conclusion, or with none, is one claim.

A store also numbers its claims `px-N`, in the order it took them in, to find one by. Only the hash crosses stores.

### Premises and a conclusion

A claim with premises states that its premises imply its conclusion. What it states is itself true or false, so it is a claim, and it does three things a binary edge cannot:

| It | Example |
|---|---|
| groups its premises, so AND differs from OR: "c needs a and b" and "c needs a or b" are the same two edges | AND is one claim, {a, b} ⇒ c; OR is two, {x = 2} ⇒ x² = 4 and {x = −2} ⇒ x² = 4 |
| is accepted or not apart from its premises, since it can be untrue when its premises are true | {12 is divisible by 3, 12 is divisible by 4} ⇒ 12 is divisible by 12 is accepted, since 3 and 4 share no factor; {12 is divisible by 2, 12 is divisible by 4} ⇒ 12 is divisible by 8 is not, and its premises stay accepted |
| can be a NOT, which has no conclusion for an edge to reach | {x = 2, x = 3}: the two are not both true |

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

Each letter is a claim with a statement, and each pair in parentheses is a claim with premises, written as its premises and its conclusion.

| Form | What is accepted |
|---|---|
| AND | c, when ({a, b}, c), a, and b are |
| OR | c, when ({a}, c) and a are, or when ({b}, c) and b are |
| NOT | nothing is concluded |

`premise (from, to)` and `conclusion (from, to)` are relations read from each claim's entry: `premise` goes from a claim to each of its premises, and `conclusion` goes from a claim to its conclusion. A claim that is some claim's conclusion may also be accepted by an `accept` of its own.

#### Horn clauses

Read as a circuit, a claim with premises and a conclusion is an AND gate, and the claims with one conclusion are wires that meet for OR. A circuit of AND and OR alone is monotone: turning an input on never turns an output off, so one least answer remains. Unlike a circuit's gate, each such claim passes nothing until it has an `accept`.

The shape is Horn clauses, as in Prolog and Datalog:

| Claim | Horn clause | Prolog |
|---|---|---|
| c, accepted | c | `c.` |
| {a, b} ⇒ c | a ∧ b → c | `c :- a, b.` |
| two claims with conclusion c | two clauses with head c | two rules for `c` |
| {a, b}, no conclusion | a ∧ b → ⊥ | `:- a, b.` |

Prolog takes a rule as true. Praxis takes a claim with premises as a claim a machine proves, since a claim with premises can be untrue, and one that needed no machine's proof would let any agent have any conclusion derived. A claim with premises is no proof: it states that its premises imply its conclusion, and a machine proves that they do, or does not.

The move from an accepted claim and its accepted premises to its conclusion, modus ponens, is the graph's. Modus ponens is no claim: a claim for it would need another claim to apply it, without end.

#### One conclusion

A claim has at most one conclusion. "The premises imply c₁ and c₂" is two claims, so each meaning keeps one form. "The premises imply c₁ or c₂" would make neither accepted and leave two least answers in place of one.

A conclusion has no premises of its own: {a} ⇒ ({b} ⇒ c) is {a, b} ⇒ c.

#### Cycles

Two properties are true by construction, and nothing checks or refuses a cycle:

| Property | Holds by |
|---|---|
| Shape: each claim with premises is a Horn clause, with one conclusion or none | the entry, which contains premises and at most one conclusion, and a conclusion's own premises, which must be none |
| Well-foundedness: every accepted claim has a finite derivation that ends at `accept`s | accepted being the least fixpoint of the `accept`s under the rule above |

A loop of claims, (1) ⇒ (2) ⇒ (3) ⇒ (1), states an equivalence. Nothing on it is accepted unless a claim on it is accepted another way, and then the claims after it are derived one by one.

#### A design as claims

Each arc of a system design is a claim of its own, such as writes(agent, token) in a lease's design. So each arc is accepted, revised, and a premise as any claim is, and a machine checks it apart from the design's other arcs.

A system design names, as premises, a library of claims made before it, about servers, hardware limits, distributed messaging, and the speed of light.

The words of a statement are read by machines only, so one set of bytes is one claim whichever agent writes it. A precise statement is the work of the agent that writes it, checked by machines, and not made precise after the fact.

### A machine

A machine is one executable: its bytes, named by their hash, which the agent that does the work runs with no arguments.

| Channel | Carries |
|---|---|
| stdin | the context |
| stderr | the trace |
| exit code | 0, the machine proved the claim; 1, it did not; any other code leaves nothing to sign |

The exit codes are those of `test`, for which POSIX states "The following exit values shall be returned": 0, "expression evaluated to true"; 1, "expression evaluated to false or expression was missing"; and more than 1, "An error occurred" [4].

#### How a machine proves a claim

A machine proves a claim by computing, by asking a model, by asking a person, or by making the claim so, and Praxis reads its exit code and nothing else of how.

| Machine | It proves a claim by | It exits |
|---|---|---|
| a calculator | computing | 0 when the claim's arithmetic is correct, 1 when it is not |
| `entails` | asking a model whether a claim's premises imply its conclusion | 0 on the model's yes, 1 on its no or when the model says neither, more than 1 when no model answers or the claim has no premises |
| a person's machine | showing the claim to a person and asking | 0 on the person's yes, 1 on the person's no, more than 1 when no person answers |
| a machine whose bytes contain a key's id | computing whether that key signed the commit that is the claim's statement | 0 when it did, 1 when it did not, more than 1 when the statement is no commit |
| the what-if machine | nothing: it reads nothing | 0 |

A machine names every setting in its own bytes, such as its model and its prompt, so a change to a setting makes another machine.

#### The context

```text
context = with no premises:  "statement" record(the claim's statement)
          for each premise, in the order of the ids:  "premise" record(its statement)
          with a conclusion:  "conclusion" record(its statement)
record(value) = " " byte-length(value) "\n" value
```

A claim's context is a machine's one input. A length, not a delimiter, ends each value, so the form is total over any bytes.

The context contains statements only: those of the claim, its premises, and its conclusion, never a proof of a premise, since a claim is used through its statement, as a theorem in Lean is. It includes no id, because a machine cannot reach Praxis and could do nothing with one.

#### What a machine writes

A machine writes nothing to the graph: it is handed a claim's context and no store, and the agent that ran it signs its exit.

A machine that makes a claim so returns an exit and nothing else, so what its work makes, such as a commit or a sent message, stays in the world. A claim states what is to be so and never names a thing its work has yet to make. Such a thing enters the graph only as a claim that an agent writes after it looks at the world.

#### What a run covers

A run covers what its machine read. A claim's premises are what a revision reaches, so when a machine reads a thing that no premise names and that thing changes, no revision reaches the run's `sign`.

| Machine | So it |
|---|---|
| `entails` | reads its context and nothing else |
| a machine that asks a source | proves a claim whose premise is the source's statement of one version |
| a machine that makes a claim so | looks afterward, and its exit code is what it finds |

#### The end of a run

| Outcome | End |
|---|---|
| exit 0 | the machine proved the claim, and the agent that ran it signs `exit 0` |
| exit 1 | the machine did not prove the claim, and the agent that ran it signs `exit 1` |
| any other exit, a signal, or the time limit | nothing is signed, and the assignment is unsigned still |

An exit above 1 says that a run ended with neither 0 nor 1, because it failed or because the claim is not one the machine proves, and never that a machine was unsure. A machine that is unsure exits 1, since exit 1 states only that the machine did not prove the claim, never that the claim is false, and a machine run again until it is sure would be a retry.

The agent that runs a machine bounds the run. The machine leads its own process group, and when it exits, whatever it left in its group is killed. A run has a time limit, which is that agent's, since whether a machine ever ends cannot be decided [12]: at the limit, SIGTERM goes to the group, then SIGKILL after a grace.

#### A person's machine

A person's machine shows the claim and asks the person, as `entails` asks a model. It holds no key and checks no signature: a `sign` is a person's by the key that signs it.

The bytes of a machine meant for one person contain that person's name, the id of the person's key. So it is another machine than every other person's, and an assignment to it says who is to be asked. Any agent can run it, and its `sign` counts for an agent only under a key the agent trusts.

A person who changes keys revises their machine, and the revision carries their assignments forward.

#### A doubted `sign`

Work happens once, and nothing in Praxis runs a machine a second time to check a record. An agent that doubts a `sign` trusts the machine without the key, runs the machine, and signs its exit under a key of its own.

A machine that computes returns the same exit to every agent that runs it. A machine that asks a model or a person can return another, and an agent that trusts both keys then reads the claim as contested.

#### The trace

A machine's trace is its stderr, and its format is the machine's. Praxis reads none and keeps none, since work writes nothing. The agent that ran the machine has the trace of that run, and an interface shows its bytes as the machine wrote them.

### The log

The log is a store's set of actions, and nothing in it changes. Its actions are a closed set of five, each done by being written and named in the imperative present. An action marks an intention and reports nothing that occurred:

| Action | Records |
|---|---|
| `claim` | a claim's entry, once: a claim already in the store returns its id and writes nothing |
| `revise` | a revision, which is a claim or a machine, and each claim or each machine it revises |
| `assign` | an assignment: a claim and a machine |
| `withdraw` | the `assign` actions whose assignments it removes |
| `sign` | a run's exit: a claim, a machine, and the exit the machine returned on the claim, 0 or 1 |

No action declares what an agent trusts: belief is the agent's and is no action.

#### An action's form

An action is an entry, and its bytes are these lines.

| Line | Holds |
|---|---|
| `after <action id>` | each action it was written after, in the order of the ids; a store's first action has none |
| `type <word>` | `claim`, `revise`, `assign`, `withdraw`, or `sign` |
| the type's lines | as the next table lists them |
| `key <key id>` | the key that signs the action |
| `signature <hex>` | the key's signature over every line before this one |

| Type | Its lines |
|---|---|
| `claim` | `claim <id>` |
| `revise` | `claim <id>` for a claim or `machine <hash>` for a machine, then `revises <hash>` for each hash it revises, in the order of the hashes |
| `assign` | `claim <id>`, then `machine <hash>` |
| `withdraw` | `assign <action id>` for each, in the order of the ids |
| `sign` | `claim <id>`, then `machine <hash>`, then `exit <code>`, where the code is `0` or `1` |

An action's id is the SHA-256 of those lines, so one action is one action in every store. The key alone signs the action, and no line names an owner or a time. A time that matters is part of a claim's statement.

#### A key and its signature

A key is an SSH public key. Its id is the SHA-256 of the key's encoding in the SSH protocol, written as a hash is: the digest OpenSSH shows as the key's fingerprint.

A signature is an SSH signature in the namespace `praxis`, the one `ssh-keygen -Y sign` makes, which the manual describes as "Cryptographically sign a file or some data using an SSH key" [5]. The signed data is the action's lines before its `signature` line, and the `signature` line contains the signature's bytes in hex.

An SSH signature contains its public key, so an action is checked from the action alone:

| Check | Holds when |
|---|---|
| the key | the public key in the signature has the id on the `key` line |
| the signature | it is that key's signature, in the namespace `praxis`, over the lines before the `signature` line |

The log writes no action that fails either check, and a store that takes in another store's actions checks each the same way, so every action of every log is signed. The signed lines name the actions the action was written after, so a signature fixes the action's place and cannot be used again elsewhere.

The agent that holds a key signs at an interface's boundary, as git signs a commit with an SSH key, and no private key enters the core. Each agent, such as a person, a deployer, or a model's session, is a key to Praxis, and the key's id is the one name Praxis has for the agent.

#### What bounds a `sign`

A `sign` is written after its work and contains none of it. The log runs no machine, so it takes the exit as the agent that signs reports it, and the signature makes that agent answerable for it. Two rules of the log bound a `sign`:

| Rule | The log refuses |
|---|---|
| Every `sign` is under an assignment | a `sign` whose machine no `assign` names on its claim |
| One key signs one exit of one machine on one claim | a second `sign` under the same key that names the same machine and the same claim |

An `assign` names the machine on the claim when three things are true: no `withdraw` names the `assign`; its machine is the machine or one the machine revises; and its claim is the claim or one the claim revises. The check reads every `assign`, `withdraw`, and `revise` of the log, whichever key signed each, since the log reads no keys that an agent trusts.

Every `sign` is under an assignment because an assignment is the one way a run is asked for. The loop of work takes the assignments that have no `sign`, a run that is wanted once is an assignment like any other, and a propagated revision learns from the assignments every machine that ran on the claim it revises.

#### The order of a store's writes

One store's writes are in one order. A write is one transaction, and its action names, as `after`, each action of the store that no other action of the store names: one action, or several just after the store took in another store's. A write of several actions chains them, each naming the one before.

So two agents that write to one store never fork it, a partition is another store, and two stores' actions meet only when one store takes in the other's.

No query of truth reads `after`, which has four uses:

- Two writes that name the same things stay two actions, so an assignment made again after a `withdraw` is in force.
- A store's past is read as an action and every action before it.
- An action's bytes contain the ids it names, and its id is their hash, so no action is backdated or dropped unseen.
- Two stores find what each lacks by walking back from their last actions.

Where a sequence needs an order, the order of the actions is that each action comes after those it names, with ties in the order of the ids.

#### What the log refuses

- A claim that breaks a claim's shape.
- A premise or a conclusion that is no claim.
- An assignment whose claim is no claim.
- A `withdraw` that names an action that is no `assign`.
- A revision that revises itself, a claim that revises a hash that is no claim, and a machine that revises a hash that no `machine` line names.
- An action whose key or signature fails its check.
- A `sign` under no assignment.
- A second `sign` of one machine on one claim under one key.

A hash names bytes and has no type. The line that contains a hash says how it is used: a `claim`, `premise`, or `conclusion` line uses it as a claim, which a `claim` action made, and a `machine` line uses it as a machine. A `revises` line uses its hash the way the `revise` action's first line uses the revision. So one hash may be used as a statement and as a machine that have the same bytes, no line reads two ways, and a `revise` revises a hash in the one use its lines name.

### The CAS

The CAS contains bytes named by their SHA-256, written as 64 lowercase hex digits. Storing bytes already stored changes nothing, and nothing in the CAS changes.

The CAS knows no claim and no machine. A blob is bytes: there is no manifest and no tree format. A machine's bytes are a blob, and they enter the CAS in the write that contains them.

## What is read

A view is a function of a set of actions and of the machines and the keys an agent trusts, and `view` takes them and returns it. Each type of action defines relations of a view: `claim` defines `premise` and `conclusion`, `revise` defines `revises`, `assign` and `withdraw` define `assignment`, and `sign` defines `accept` and `reject`. Every other word of this file is a query over those relations (The query).

Each part of a view is read only from the one before it:

| In a view | Read from |
|---|---|
| the `accept`s and the `reject`s | the `sign` actions that count |
| `(accepted *)`, accepted among every claim | the `accept`s |
| the current claims | the revisions and `(accepted *)` |
| accepted among the current claims | the current claims |

### What counts

An action counts in an agent's view when the agent trusts the key that signed the action, and a `sign` counts when the agent also trusts the machine that the `sign` names.

A `sign` action records a claim, a machine, and the exit the machine returned on the claim, under the key that signed the action: `exit 0`, the machine proved the claim, or `exit 1`, it did not. An `accept` is a `sign` of exit 0 that counts, and a `reject` is a `sign` of exit 1 that counts. Proved is what a run did, the same for every agent; accepted is what counts for one agent.

No other action makes an `accept`. Nothing stands apart from the machine to prove for it, and each `accept` names its machine and its key. A person's `accept` is the `sign` of exit 0 of a machine that asks that person, signed by the person's key.

The run that a `sign` records happened once, before the `sign` and outside the log, and the log contains nothing of it.

#### Other agents' actions

A `revise`, an `assign`, and a `withdraw` each count only by the rule above. So another agent's actions change an agent's current claims and assignments only when the agent trusts the other agent's key.

A claim exists for every agent once written, and the key of its `claim` action filters nothing.

#### Trust is the agent's

A `sign` counts where the agent trusts that exact machine and that exact key, so a claim is accepted relative to what an agent trusts, never absolutely. A faulty machine's `accept`s stop counting for an agent that stops trusting the machine, and so does every `sign` under a key for an agent that stops trusting the key.

Praxis ranks no machine above another by its type, since a machine's type is what the machine means to the agent that uses it.

### Accepted

Accepted is one word, and it takes a set of claims. In a view, `(accepted S)` is the least set such that a claim of S is in it when the claim has an `accept`, or when it is the conclusion of a claim in `(accepted S)` whose premises are all in `(accepted S)`. A claim is derived when it is in the set for the second reason. A machine such as `entails` proves the claim with premises, that its premises imply its conclusion, whether or not the premises are accepted; derivation is the step of the view that accepts the conclusion once that claim and all of its premises are accepted.

Two sets matter, and each is an argument, never a second word:

| Set | What it is |
|---|---|
| every claim, `(accepted *)` | truth, which never shrinks: adding an action, a machine, or a key never takes a claim out of it, and it reads no revision and no assignment |
| the current claims | what an interface shows: it is computed again over the current claims, so a claim with a revised premise concludes nothing; it is no intersection of `(accepted *)` with the current claims |

Where this file says a claim is accepted and names no set, the set is the current claims.

#### Not accepted

Not accepted means that the claim has no `accept` and is not derived. It never means false, and a premise that no trusted machine proves stays not accepted.

#### Why a claim is accepted, and when it stops

A claim is accepted for one of two reasons, and only the second can stop among the current claims:

| Reason | Stops when |
|---|---|
| the claim has an `accept` | never: no entry withdraws an `accept` |
| the claim is derived | one of the premises is revised, so the claim that concludes it no longer has all its premises accepted |

No machine inspects a claim that is only derived, and no machine withdraws anything when it stops being derived: the `accept` of the claim with premises stands, and the premise under it is revised.

A new `accept` never makes another claim not accepted. Only a revision takes a claim's support away, and only among the current claims.

Premise and conclusion are what a claim is to another claim, and one claim is both: the conclusion of one claim and a premise of the next, or of a NOT. A claim that names another changes nothing in it.

#### How a claim is accepted

How a claim is accepted, by which machines or from which premises, is data that an interface shows beside the claim: the machines and the keys of the `accept`s in its provenance, the length of its longest chain of premises, and the contested claims in it.

Traced down through premises, a conclusion ends at the `accept`s under it, such as a person's for a hypothesis or a proof checker's.

#### No order

A view does not depend on the order in which machines ran or in which actions arrived. Accepted is built of AND and OR alone, adding an `accept` never removes one, and everything else in a view is a function of the set of actions.

The CALM theorem states the general form: "the programs that have consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic" [3]. The order of the `sign` actions changes when an answer arrives and what work is spent, and never what the answer is.

### Truth over time

A claim's id is the hash of its statement, premises, and conclusion, so they are fixed when it is made, and a change is a new claim. Knowledge grows by new claims and by revisions, and nothing is changed in place.

#### A revision

A `revise` action names a revision and each claim it revises, as a `withdraw` names its `assign` actions, after W3C PROV's `wasRevisionOf`.

The earlier claim keeps what it had, its `accept`s among them. A claim names the exact premise it was made with, so a claim whose premise is revised still names that premise.

Nothing that is read of a revision reads an order. Two revisions of one claim, made unseen by each other, both stand, and a later claim that revises both joins them.

A revision serves planning and display: `(accepted *)` reads none.

#### Revised and current

`revises (from, to)` is the relation that the `revise` actions define: one pair for each `revise` action that counts, from the claim it names to each claim it revises.

A revision counts in a view in two steps:

1. A claim x is a revision of a claim y when `revises` leads from x to y, in one step or several.
2. That revision counts once x is in `(accepted *)` or y is outside it.

A claim is revised when a revision of it counts and it is no revision that counts of that revision in turn. A claim that is not revised is current.

So a claim that is not accepted is revised as soon as it has a revision, and an accepted claim is not revised until a revision of it is accepted. The graph therefore contains candidate claims beside accepted ones.

| Case | Actions | In the view |
|---|---|---|
| A candidate | A is accepted; B revises A | B is not accepted: A and B are current. Once B is accepted, A is revised |
| Two revisions unseen by each other | A is accepted; B revises A and C revises A, both accepted | A is revised, and B and C are current. D revises B and C: once D is accepted, D alone is current |
| A candidate of a candidate | A is accepted; B revises A and is not accepted; C revises B and is accepted | C is a revision of A through B, so A and B are revised |
| A restatement | A and B are accepted; B revises A; A revises B | each is a revision of the other, so neither is revised and both are current. Had B not been accepted, B is revised and A is current |
| A revision under a key the agent does not trust | A is accepted; B revises A in a `revise` signed by a key the agent does not trust | A is current. In the view of an agent that trusts that key, A is revised once B is accepted, and the diff of the two shows what believing that key changes |

Restating an earlier claim names that earlier claim. So a way back that leaves the later claim revised is a new claim that names its own version, such as "the fleet has 100 nodes under scaling order 12", and never a restatement.

#### A machine's revision

A machine is revised by the same `revise` action. An edit to a machine's bytes makes another machine with another hash, and the `revise` names the new machine on its `machine` line and each machine it revises.

A `sign` names the exact machine that ran, so a revision of a machine leaves every `sign` as it stands. A machine's revision carries its assignments forward and does nothing else.

An assignment is no entry and has no revision: an `assign` puts it in force and a `withdraw` removes it.

#### The work a revision starts

A revision starts work, and a change is one revision with the work it starts. The core's `revise` writes one action and nothing else: propagation is a strategy, which an agent runs outside the core (Reconciliation: the four loops).

A revision propagates. When a claim has a revision by a `revise` action that counts, each claim that names it, as a premise or as its conclusion, gets a revision of its own: a new claim with the revision in that claim's place, every such name replaced together, and nothing else changed. That new claim is a propagated revision, and it is a revision, so it propagates in turn. Propagation keeps two properties of the store, each by its own loop:

| Loop | Property | Writes |
|---|---|---|
| claiming | every claim that names a claim with a revision, and that no claim revises, has the claim that names the revision in that place | `claim` |
| revising | the claim that names the revision in that place revises the claim that names the revised claim | `revise` |

Propagation reads the `revise` actions, in `revises`, and not which claims are revised, so a candidate's propagated revisions are written before the candidate is accepted. A NOT that revises one of its own premises leaves nothing to put in that premise's place, so that revision does not propagate (Giving up a claim).

Every assignment of the claim that a propagated revision revises applies to the propagated revision, by that `revise`, and the propagated revision has no `sign` yet, so each of those assignments is unsigned. Each of those machines proves it or does not.

Until propagation runs, a claim that was derived through the revised claim is no longer derived and reads not accepted. So a strategy that has not run leaves work to do, and never an `accept` that is false.

A machine writes no claim. A claim that the work calls for, such as a NOT, comes from an agent, which writes it through an interface.

A propagated revision with the revision as its conclusion states that the same premises imply the revision, and a machine proves that or does not. The change has ended when no unsigned assignment among the current claims has every premise of its claim accepted.

#### A claim about a source

A claim about a source is the conclusion of a claim with premises whose premise is the source's own statement of one version. Where the source numbers its versions, the premise states the number, such as "page 12 has reached revision 7". Where the source names a version by the hash of its bytes, the premise is those bytes, as a commit is in git: {commit A} ⇒ "`run` takes a lease before it runs a machine".

The premise stays true as the source moves to later versions. The source's machine proves the claim with premises by asking the source at that version, such as by reading the code at commit A, so every agent that runs it gets one exit, and the claim stays true.

The source enters the graph as that one statement alone, and the person's own claim is the conclusion.

What becomes untrue is that the version is the source's latest, and an agent that tracks the source keeps that current. When the source has a later version, the agent writes the statement of that version as a revision of the statement of the earlier one. An event in the source starts that agent, or another agent starts it.

The revision then propagates to each claim with premises that names the earlier claim. Every assignment of that claim applies to its propagated revision, and the source's machine runs on the propagated revision at the new version. So every claim about the source is proved again, or not, at each version the agent writes, the conclusion is no longer derived until then, and each `sign` stays true of the version it was signed at.

Such an agent writes revisions only, so a source moves only what the graph already contains. A store therefore states, for each source, the latest version it contains, and an agent that knows a later version sees that the store is behind.

#### A commit

A commit's claim is the bytes git hashes for the commit: the word `commit`, the commit's length, a zero byte, and the commit, which contains its tree's hash, its parents, its author, its message, and its signature. In a repository that uses SHA-256 the claim's id is the commit's hash.

The agent that tracks a repository tracks one branch. When the branch's tip moves, the agent writes the commit at the new tip as a revision of the commit at the earlier tip. It reads no parent and walks no history.

A commit's claim is proved by a machine whose bytes contain a key's id and that proves a commit that the key signed, which it tells from the statement alone. The machine stands for the agent that holds the key and lets a commit into the repository, as a person's machine stands for a person, so an agent trusts it once for every commit the key signs. That machine does not prove a commit with no signature or with another key's.

The checks a repository runs before a commit exists, such as its types, its tests, and its lint, are that agent's work, and Praxis records none of them: the commit is their result. A check that runs after the commit exists, such as a run of continuous integration or a canary, is a claim of its own with the commit as its premise, proved by a machine that asks that check's source.

A claim with no premises that has an `accept` stays accepted. So a statement that names no exact version is the work of the agent that writes it to make precise, with what its source names for the thing, such as a commit's hash or a release's number.

### Contested

A claim is contested when it has an `accept` and a `reject`. Nothing resolves the two: every `sign` stands forever, on the exact claim it names, and no query picks a latest one.

The `accept` and the `reject` are by two machines, or by one machine under two keys, since a machine that asks a model or a person can return two exits on one claim. Contested is read from the `sign` actions alone, and no claim records it. A `sign` on a claim and a `sign` on its revision are on two claims.

Two machines on one claim that disagree show a disagreement in the world: the deployer's machine proves "commit A runs", and a health check's machine that does not prove it leaves it contested. A claim that another agent's machine did not prove reads contested in the view of an agent that trusts both agents' machines and keys, and in neither agent's alone.

#### Accepted, and not accepted without

A claim reads one of three ways: not accepted; accepted; or accepted and not accepted without the contested claims.

What a claim is not accepted without is read by taking a thing away and reading again:

| Taken away | The claims no longer accepted |
|---|---|
| a claim x | `(minus (accepted S) (accepted (minus S "x")))` |
| a machine or a key | those in the diff of the view with it trusted and the view without |

A claim that is not accepted without the premises of a contradiction is read the same way, by a second query beside the first.

An interface raises a contested claim as it sees fit, and in the simplest interface it is a line of text an LLM shows a person. An interface shows, from any claim, the contested claims and the contradictions it is not accepted without, with the machine and the key of each `sign`, so that the agent that reads it decides at the exact place. Praxis decides nothing there.

### A NOT and a contradiction

A NOT is a claim with premises and no conclusion, and it states that its premises are not all true. Nothing else sets it apart: its statement is empty, as every claim with premises has it, and a machine proves it as it proves any claim.

A NOT carries nothing forward and turns nothing off. It is a constraint, as `:- a, b.` is in Datalog. AND and OR alone can never make accepted claims conflict, so a NOT is the one form in which the graph says that claims cannot all be true.

A machine proves a NOT when its premises' statements are incompatible, which it can tell from their content alone, as a calendar tells that one person is not in two cities at 3pm.

#### A contradiction

One invariant is asked of the current claims: those accepted among them can all be true together, so no NOT is accepted with every one of its premises. A contradiction is that invariant broken.

A contradiction comes from `accept`s and from nothing else. A view contains the accepted claims and, among them, every accepted NOT whose premises are all accepted. That second set is the contradictions, read as accepted is read, and nothing schedules, checks, or writes it.

Contradiction takes a set of claims as accepted does. Among every claim a contradiction is ordinary, since a claim and its accepted revision are both accepted there, and what an interface shows is the contradictions among the current claims.

An agent runs the machine of a NOT's assignment once the NOT's premises are all accepted, which is the moment a contradiction could arrive. One NOT stands in both graphs below.

```mermaid
flowchart LR
  A["The mutex is a file lock on one kernel"]:::off
  B["Praxis may manage a fleet of machines"]:::acc
  N(["{A, B}, no conclusion: no sign"]):::off
  A --> N
  B --> N
  classDef acc fill:#d4edda
  classDef off fill:#e2e3e5
```

Green is accepted and gray is not accepted. One premise is not accepted, so no agent has run the NOT's machine, and the view has no contradiction: the NOT stands written, for its machine to run on if the file lock is ever accepted.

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

Green is accepted and red is the contradiction; the dashed arrow marks that the contradiction is no entry. An `accept` of the file lock has arrived, the NOT's machine proved the NOT, and the invariant is broken.

#### A refutation

A machine that finds a claim c untrue proves the NOT of c, the claim with the one premise c and no conclusion, so a refutation stands beside the `accept` it refutes.

| A machine | Leaves |
|---|---|
| does not prove c | c contested, once another machine proves it |
| proves the NOT of c | a contradiction, once c is accepted |

A `reject` states only that its machine did not prove the claim, which is less than a NOT. So a claim may be contested with no NOT that names it, and a contradiction may stand among claims that every machine proved.

A library of NOTs is the graph's guard against conflicts that no revision shows: a drug interaction, a conflict of interest, a separation of duties, a physical limit.

#### What a contradiction changes

A contradiction takes nothing from what is accepted, and no state is false. No entry withdraws, voids, or discounts an `accept`: every entry is a best attempt at truth, and Praxis reads each as it stands.

An agent answers a contradiction by adding entries. A contradiction among the current claims ends when one of the NOT's premises, or the NOT, is revised, and it ends in one agent's view when that agent ceases to trust a machine or a key behind one of the `accept`s. A `reject` of the NOT by another machine leaves the NOT contested, and a contested claim is still accepted, so the contradiction stands.

#### Giving up a claim

No claim is removed. An agent gives up a claim by a revision of it, or marks the claim by a `reject`:

| The agent has | It writes | Then |
|---|---|---|
| a corrected statement | the correction, as a revision of the claim | the claim is revised once the correction is accepted |
| an accepted NOT that names the claim among its premises | a `revise` in which the NOT revises that premise | the claim is revised, and nothing takes its place |
| a denial of the claim, or doubt alone | a statement of the denial or of the doubt, as a revision of the claim | the claim is revised once that statement is accepted |
| doubt, and no wish to decide for other agents | a `sign` of exit 1 on the claim, by another machine | the claim is contested, and still accepted |

A NOT may revise one of its own premises. The rule for a revision is unchanged (Revised and current): the revision counts once the NOT is in `(accepted *)`, so a machine proves the NOT first, and which premise is given up is the choice of the agent whose key signs the `revise`. With one premise, the NOT is the refutation of that claim. Where a revision is a NOT that names the revised claim among its premises, the revision does not propagate, since nothing takes the premise's place, and the claims that named the premise conclude nothing.

- The assignments of the premise apply to the NOT, as they do to any revision. So a machine that proved the premise runs on the NOT, and where that machine does not prove the NOT, the NOT is contested.
- A later correction of the premise propagates to the NOT as to any claim that names the premise (The work a revision starts), and the NOT's machines run on the NOT's propagated revision.
- The choice stands until an agent undoes it. When another premise of the NOT is revised and its revision no longer conflicts, the premise given up stays revised. A `revise` in which that premise revises the NOT makes each a revision of the other, and both are current again.
- Two agents may give up different premises of one NOT, and an agent that trusts both keys reads both premises as revised.
- An agent may give up a premise of an accepted NOT before the NOT's other premises are accepted.
- `(accepted *)` reads no revision, so truth and a merge are as they were.

A statement of denial, such as "c is not so", is a claim beside the NOT of c, since the graph reads no statement. Written as a revision of c, that statement propagates to each claim that named c: the propagated revision names the statement in c's place, and the claim's machines run on it.

A claim with premises is given up in the same ways except the second: no level writes a NOT of a claim with premises, and a machine's context could not show one, since a claim with premises has no statement (A level).

An agent that reads for itself, and takes no other agent's choice, reads accepted without the contested claims (Contested).

### Assignments and what an agent trusts

The assignments say which machines are to run on which claims, and the machines and the keys an agent trusts say which actions count.

| Thing | Holds | Written by |
|---|---|---|
| The assignments | a claim and a machine: the machine is to run on the claim | `assign`, one at a time; `withdraw` removes the assignments whose `assign` actions it names |
| What an agent trusts | the machines and the keys the agent believes | no action: they are arguments of `view`, and an interface keeps a name for each set of them the agent uses (An interface's own state) |

An `assign` names a machine and never a key: an assignment asks that a machine run on a claim, and an agent that trusts the machine works it.

#### Where an assignment applies

`assignment (from, to)`, from a claim to a machine, is read in a view from the `assign` actions that count and that no counting `withdraw` names:

| An assignment of machine m to claim c applies to | Rule |
|---|---|
| claims | c, and each claim that `revise` actions that count lead to c, whether or not the revision is accepted yet, so a candidate has the machines that could prove it |
| machines | of m and the machines that such `revise` actions lead to m, each one the agent trusts that no other one the agent trusts revises, by the rule that reads a claim as revised, without its condition on accepted |

So no assignment needs a new `assign` when a claim or a machine is revised.

An assignment is unsigned when its machine has neither an `accept` nor a `reject` on its claim. It is unsigned even when another machine has already proved its claim, because every machine assigned to a claim is to run on it.

#### A change of machine

A change of machine is tested against the earlier machine's whole record:

| The agent trusts | Counts | Unsigned |
|---|---|---|
| v1 alone | v1's `sign` actions | v1 on the claims it has not run on |
| v1 and its revision v2 | v1's `sign` actions and v2's | v2 on every claim assigned to v1, read as unsigned, and run at the rate an agent's query sets |
| v2 alone | v2's `sign` actions; none of v1's | v2 on every claim assigned to v1 |

Nothing is grandfathered. A machine that is to start with no history is assigned as a new machine and is no revision.

The core takes an exact set of machines and never picks a latest one. An interface moves the machines of an agent's named view along a machine's revisions.

#### Sets of machines

Two sets of machines differ only in their machines, and all read the one set of claims. "Commit A runs" is one claim, assigned to one deployer's machine and to another's, and no set of machines has claims of its own.

Sets compose by union in the interface that keeps them. No set stands before another: an `accept` counted in one forces nothing in another, and which one an agent works first is that agent's.

#### A person's assignments

A person proves claims through their machine. A claim that a person is to prove is assigned to that person's machine, and the person sees it among their unsigned assignments.

A person's `accept` counts in the view of every agent that trusts the person's machine and the person's key, so one `accept` serves every agent that trusts both.

#### What shrinks

Two things in a view shrink as actions are added: the assignments, from which a `withdraw` removes, and the current claims, from which a `revise` takes a claim. Planning and display read them, and truth reads neither. The assignments form an observed-remove set: the `assign` actions and the `withdraw` actions only grow, each `withdraw` removes the `assign` actions it names and no other, and an `assign` written in another store at the same time survives the merge.

So stores converge by the union of their actions, the log only grows, and truth stays monotone, since `(accepted *)` reads no assignment.

### The diff and its provenance

A view is a set of actions read with the machines and the keys an agent trusts, and `diff` compares any two:

| The two views | The diff shows |
|---|---|
| one agent's machines and keys, over a store's actions up to an earlier action and over all of them | what a change broke |
| one agent's machines and keys, over a store's actions before and after it took in another store's | what the other store's actions change |
| one set of actions, with an agent's machines and keys and with the agent's and another agent's | what believing the other agent costs |

The diff is the one function that computes what was made worse, and it names two sets of claims, each read among the current claims:

- A claim that was accepted in the first view, while neither it nor a revision of it is accepted in the second.
- A claim that is in a contradiction in the second and was not in the first.

A claim whose revision is accepted has changed and is in no diff. The contradictions of one view are its diff from the view of no actions.

#### Provenance

Provenance traces premises downward: from a contradiction to its NOT's premises, and from a claim to the accepted claim that concludes it and on to that claim's premises, until every branch ends at a claim with an `accept`.

| A claim of the diff | Its provenance |
|---|---|
| newly in a contradiction | the contradiction's, read in the second view |
| no longer accepted | the claim's own, read in the first, where the claim was accepted |

The provenance also lists each claim with each machine that accepted it, so an agent can trace a diff down to a claim and a machine.

#### The cause

The cause is the part of that provenance that the two views do not share: a revision that counts in one and not in the other, a `sign` that counts in one and not in the other, or a machine or a key that one trusts and the other does not.

Across a change, the cause is the revision that started the change, as against the revisions its work brings.

#### What an interface prints

An interface prints each claim of a diff plainly, with a line of reason, that the claim is no longer derived or that it cannot stand with the claims named, and shows its provenance. An agent may narrow what is shown to chosen claims.

A contradiction does not single out any premise of its NOT, so the diff contains each premise that was accepted in the first view. An interface prints the contradiction once, under one of those premises, and lists the others on its line of reason. The interface chooses which premise, and an agent's narrowing can set it.

### What an interface shows

The view before a change is taken as it stands, so an interface shows nothing that is accepted and unchanged. An agent writes to an interface in plain language and is shown what a change makes worse, and never a premise, a conclusion, or a NOT.

| Shown | Meaning |
|---|---|
| the diff | what a change makes worse: claims no longer accepted and claims newly in a contradiction, each with its cause |
| claims that would change | what a change revises |
| claims not yet accepted | the work still to do |
| contested claims | where an `accept` and a `reject` meet, each machine and key named |

Each line opens into its provenance, down to the machines, and under a what-if the what-if machine is among them.

## Work

Work is one run of a machine on a claim's context. The graph starts nothing, and the core starts no work. An agent that trusts the machine does the work, outside the core, and the work writes nothing.

### Unsigned assignments

An assignment is unsigned in a view when it is in the view's assignments (Assignments and what an agent trusts) and its machine has neither an `accept` nor a `reject` on its claim. Unsigned is read from the log, as accepted is, and nothing writes it: no queue exists.

An agent runs the machine of an unsigned assignment whose claim is current and has every premise accepted, which is a query (Query vocabulary). An unsigned assignment under a live lease is leased.

The log refuses no `sign` for coming early. An `accept` of a claim whose premises are not yet accepted stands and waits, since no view depends on the order of the `sign` actions.

### Work and its `sign`

`sign (claim, machine, exit)` records the exit and runs nothing, so work and its `sign` are done in order by the agent that works:

1. Build the context from the claim.
2. Run the machine's bytes on the context, under a time limit.
3. On exit 0 or 1, call `sign` with the exit, under the agent's key. On any other end, sign nothing.

An agent runs only a machine it trusts: an agent's view contains the bytes of each machine that the agent trusts, where the store has them, and the bytes of no other.

Every `sign` is under an assignment (The log), so no `sign` stands apart from an assignment. A propagated revision of a claim with a `sign` is unsigned for each machine that ran on that claim, a person's among them. To run a machine on a claim that it is not assigned to, an agent writes the `assign` and then does the work.

### The lease

A lease is a mutex on one claim and one machine, held by one agent, with no roles. Work is outside the core, so the agent takes the lease before it works.

A lease ends when the agent that holds it is found dead, or when its assignment gains a `sign` and is unsigned no longer, and nothing else releases it.

Two machines can be worked on one claim at once, each under its own lease. One `sign` counts in the view of every agent that trusts the machine it names and the key that signed it, so an assignment is worked once however many agents trust both.

#### Safety and liveness

Every property of a system is the intersection of a safety property, that nothing bad happens, and a liveness property, that something good eventually happens [6].

| Property | For the lease | Needs |
|---|---|---|
| Safety | One agent at a time works one claim for one machine | No clock: the fencing token ensures it at the resource, and possession ensures it across stores (Many stores) |
| Liveness | The work of an agent that died is done again | A failure detector, a means of finding the agent that holds the lease dead [8] |

On one kernel the detector is exact, since the kernel sees a process end and frees what the process held.

Between hosts no detector is exact. With no bound on how long a step or a message takes, a host that crashed cannot be told from one that is slow, and every protocol for agreement can fail to end, even with only one faulty process [7].

Partial synchrony, a bound that applies from some unknown time on, "lies between the cases of a synchronous system and an asynchronous system" [9], and under it a period with no word from the agent that holds the lease stands for that agent's death. A lease in the literature is a lock granted for such a period [10], and between hosts a file lock is one too: "The purpose of a lease is to allow a server to remove stale locks that are held by a client that has crashed or is otherwise unreachable" [11].

#### The two forms

A lease therefore takes one of two forms, by where its agents run, and the design includes both:

| Form | Its agents | The agent that holds it is found dead | Clock |
|---|---|---|---|
| A lock held by the agent's process and the run it starts | On the store's host | When both have ended, by the kernel | None |
| A lock held for a period | On hosts that share the store | When its period passes with no renewal | The store's one clock |

In the second form, the agent calls `lease` with the period within which it will call again, and each later call that shows the lease's fencing token renews it. The period is the agent's argument, since only the agent knows how long a step of its work takes.

#### The fencing token

Each taking of a lease on a claim and a machine gets a number that only grows, a fencing token: "a fencing token is simply a number that increases (e.g. incremented by the lock service)" [1].

`lease` issues the token to the agent, and the agent shows it to the resource it changes, which checks it, since "this requires the storage server to take an active role in checking tokens, and rejecting any writes on which the token has gone backwards" [1].

The log never checks a lease: `sign` takes an exit whatever became of the lease of the agent that signs it. A person present takes no lease.

#### What the lease is for

The lease serves planning, the avoiding of work done twice, and truth needs none. `sign` actions only accumulate.

| Two agents on one assignment | The log |
|---|---|
| under one key | writes the first `sign` and refuses the second |
| under two keys | writes both, and where their exits differ the claim is contested |

A lease, or an authority that assigns claims (Many stores), keeps the cost of the same work from being paid twice, and the agent that works chooses to hold one or not. Without one, work on the world may be done twice, and that is accepted.

The leases are live state outside the log, and the log reads none.

### Work done once

Work that cannot be repeated, such as a sent message or a deploy, is kept to once by three things:

| Kept by | How |
|---|---|
| Praxis | One key signs one exit of a machine on a claim, so an assignment with a `sign` is never unsigned again for an agent that trusts its key, and a new claim, such as a propagated revision, is the only new work |
| The lease | One agent at a time works on one claim for one machine |
| The machine | A claim states what is so and never an instruction, so a machine that makes a claim so looks first, and makes it so only when the claim is not yet true |

Praxis cannot make an agent meet the third, since the graph reads no statement. A run that ends with neither exit 0 nor exit 1 leaves no `sign`, so its assignment is unsigned still.

### Reconciliation: the four loops

Each type of action defines a relation of a view, and a loop keeps one relation: an agent takes what is wanted of the relation, less what is there, and writes the rest as that relation's action. Reconciliation is that form. There are four loops for the five actions:

| Loop | Relation | Writes |
|---|---|---|
| claiming | `premise`, `conclusion` | `claim` |
| revising | `revises` | `revise` |
| assigning | `assignment` | `assign`, for what is wanted and missing; `withdraw`, for what is there and no longer wanted |
| work | `accept`, `reject` | `sign` |

The loops share the store and nothing else. None calls another, and one waits on another only because it reads what the other wrote, as work waits for an assignment.

A strategy is what an agent wants of a relation: a function from the store's relations to what a loop writes. It is said with its loop, as a strategy for claiming is. A strategy runs outside the core, and the core contains none. The strategy of the loop of work is the agent's query. A strategy that needs no model is a program that reads with `query` and writes its loop's action, and a claim already in the store returns its id and writes nothing, so two strategies for claiming run on one store.

The world enters a store at two points: a statement's bytes, in a `claim`, and an exit, in a `sign`. Everything else that is written is a function of what the store contains. An agent believes a `sign` by the machine it names, so a machine is specified: its bytes, its context, and its exit codes. No agent believes a statement for where it came from, so a statement arrives by any route.

The core starts no loop.

### The loop of work

An agent that works runs a loop of its own:

1. Read a view of the store as it is, with the agent's machines and keys, the agent's own key among them. Take an unsigned assignment in the agent's query whose claim has every premise accepted. If there is none, stop.
2. Take the lease of the claim and the machine, waiting while another agent holds it, and go to 1 when the assignment is unsigned no longer.
3. Do the work, holding the lease, and `sign` the exit with the agent's key.
4. Go to 1.

A view does not depend on the order of the `sign` actions, so an agent takes assignments in any order. Each pass reads the store again, so an assignment that a `sign` makes ready is also worked. In one pass an agent does not run again a machine that exited with neither 0 nor 1 on a claim, since a pass has to end.

A machine that asks a person asks the person at the terminal where the loop runs, so a person works their own unsigned assignments by starting the loop of work.

The core starts no loop of work. When to work, and how much, belongs to the agent that starts the loop.

### The loop of claiming

An agent writes claims by a loop of its own, and its writing accepts nothing: a claim it writes is accepted only when a machine assigned to it proves it. So a person, a model's session, and a script write alike, and a wrong proposal is a claim that stays not accepted.

There is one type of claim, and a claim comes to be in one of two ways:

| Way | What is written | Its bytes come from |
|---|---|---|
| a statement arrives | a claim with no premises | outside the store, by any route: a person, a source, a model's session |
| a claim with premises is made | a claim with premises | the store: its lines are the ids of claims already there, so a program can make it |

```text
a statement c arrives                a claim with premises is made

a ──┐                                a ──┐
    ├──► ({a, b}, g) ──► g               ├──► ({a, b}, g) ──┐
b ──┘                                b ──┘                  ├──► g
                                                            │
c                                    c ──► ({c}, g) ────────┘
```

Both are the one action `claim`, and a `revise` is no part of claiming. Everything else an agent does in this loop is made of the two:

| Composition | Made of |
|---|---|
| pairing c with d | three claims with premises are made: ({d}, c), ({c}, d), and ({c, d}, none) (Where a claim joins) |
| dividing g | a statement arrives for each premise, and then ({p₁ … pₖ}, g) is made |
| ingesting a source | the source's bytes arrive, the source is divided into its propositions, and each proposition is paired (A source of prose) |
| a merge | the other store's claims arrive (Many stores), and each of its statements is paired |

An agent that divides runs backward from what is to be shown, so a premise that is not accepted is work still to do: the claims a loop has not finished are its plan. A claim is divided until a machine can prove each part from its context, and a claim has no smaller unit than that. A premise that is a proposition about a source is written as the conclusion of a claim with premises whose premise is the source's statement of its latest version (Truth over time), and a source enters as that statement alone.

#### A statement

A statement stands alone. A machine is handed statements only, so a statement names each thing it speaks of and is read with no other text. It states one proposition, as a claim has one conclusion.

#### Where a claim joins

A claim with no premises is set against the current claims with no premises in the store. Three claims state how a claim c joins a claim d:

| Claim | States |
|---|---|
| premise d, conclusion c | d implies c |
| premise c, conclusion d | c implies d |
| premises c and d, no conclusion | c and d are not both true |

Those that a machine proves are how c joins d: as what d implies, as what implies d, or under a NOT with d. A premise joined so is a premise of a claim with premises, which is AND, and two claims that imply one conclusion are OR. Two statements of one meaning are two claims, and the two claims each way, both proved, state that they are equivalent (Premises and a conclusion).

A premise must be a claim, so a claim is written before any claim names it. A claim that joins no claim in the store therefore stays written, and the claims that set it against the store stay not accepted. Which of those claims an agent writes, and when, is the agent's choice (The agent's own choices).

A claim that arrives between two others needs no case of its own, since the pairs place it. Where a implies c and b arrives, the claims of the pairs {a, b} and {b, c} that a machine proves put b where it stands:

```text
a ──► ({a}, c) ──► c

a ──► ({a}, b) ──► b ──► ({b}, c) ──► c
```

#### A level

A set of k claims has k + 1 claims with premises: one for each member as the conclusion of the others, and one NOT of them all.

```text
a ──┐
    ├──► ({a, b}, c) ──► c          a and b imply c
b ──┘

a ──┐
    ├──► ({a, c}, b) ──► b          a and c imply b
c ──┘

b ──┐
    ├──► ({b, c}, a) ──► a          b and c imply a
c ──┘

a ──┐
b ──┼──► ({a, b, c}, none)          a, b, and c are not all true
c ──┘
```

| Level k | The claims of one set |
|---|---|
| 1 | 1: ({c}, none), since a claim with a conclusion and no premises is refused |
| 2 | 3: the three claims of a pair |
| 3 | 4: the drawing above |
| k | k + 1 |

A level is a property of the store, and no event starts it. At level k: every k current claims with no premises have their k + 1 claims. A strategy for a level writes the claims that are missing, about nᵏ of them for n claims, and a check lists the sets that lack one.

- A level is exact, and an agent keeps any set of levels. One level does not stand in for a lower one: a NOT of two claims is true of every larger set that contains them, but a machine handed many premises can miss what it proves of two.
- A strategy for a level ends. It reads only claims with no premises and writes only claims with premises, so it never reads what it wrote, and it writes a fixed count of claims for the statements in the store.
- A level reads every claim that can be derived, since a conclusion has no premises.
- A statement that arrives leaves a level more to write. Dividing is statements arriving and no part of a level, and it stops where a machine can prove each part from its context.
- Dividing and a NOT of many claims each write some of a set's claims: ({p₁ … pₖ}, g) is one of the k + 1 claims of the set of g and its premises, and the NOT of n claims is the NOT of the one set of n.
- No level writes a NOT of a claim with premises. A statement about what implies what, such as "a does not imply c", conflicts with the claim ({a}, c) and with no statement, and an agent writes that NOT by hand. A level that also read the claims whose premises are all statements would end too, and none does.
- The current claims are read in a view, so a level is true in a view, and each agent's strategy ends on that agent's own.

#### The agent's own choices

Which levels an agent keeps, and by which strategy, is the agent's own, as the query in the loop of work is the agent's. A strategy that misses leaves a claim unwritten or not accepted, and never an `accept`.

A narrowing writes fewer claims than a level, and is the agent's choice also. A NOT of many claims, such as the NOT of every proposition a source states, serves to search for a smaller one, since a NOT accepted with every premise accepted puts each of its premises in a contradiction. An assignment and a `sign` made for the search are signed by a key kept for the search, as a what-if's are by the what-if's key, so the search's `accept`s count only where that key is trusted. Halving the premises of a NOT accepted there finds a smaller NOT in at most 2k·log₂(n/k) + 2k runs for n premises and a NOT found of k premises, and the agent assigns that NOT under its own key. No premise can be left out of the NOT found only where the machine proves every NOT that is true: with a checker that is "correct, but incomplete", the search "always returns a conflict, but not necessarily a minimal one" [13]. A machine that misses on the first run, with every premise, ends the search with nothing found, though it proves the NOT of two of them. So halving is no level: it writes NOTs only, and nothing checks what it left. The search run again without one premise of each NOT found finds a next NOT, and not every one.

How an agent sets a new claim c against the store is the agent's choice also. The three claims for c and each current claim with no premises find each claim that c implies, each claim that implies c, and each NOT of c and one claim, at three claims and a run of each assigned machine for each claim in the store. One NOT of c and every current claim with no premises, written for the search, finds whether c cannot stand with them, at one claim and a run of each assigned machine; where the search's key is trusted and that NOT is accepted, halving with c in every half finds a NOT that has c among its premises. The one NOT finds no claim that c implies or that implies c, and a machine handed many premises can miss a conflict that it proves in a pair. An agent can write the one NOT first and the pairs' claims after it, which stay work to do until a machine runs on them.

Which machine an agent assigns is the agent's choice also. Any machine may be assigned to any claim, and a second machine assigned to the claims a first one ran on is compared with it where the two leave a claim contested.

#### A source of prose

A source of prose, such as a wiki page or a design document, is ingested by the same loop. Its bytes at one version are one claim, which states that what the source says is so. A source describes a world outside itself, so reading the source proves only that the source states a proposition, and never the proposition.

The loop writes the propositions the source states, each a statement that stands alone, and two kinds of claim with premises, each of which a machine proves from its context:

| Claim | States | Not proved when |
|---|---|---|
| premise the source, conclusion a proposition, one for each proposition | the source states the proposition | the proposition is not one the source states |
| premises every proposition, conclusion the source | the propositions state all that the source states | the propositions leave something out |

The propositions are the agent's proposal, and writing them accepts nothing. An agent revises a proposition whose claim is not proved, adds what the second claim finds left out, and leaves what it cannot prove not accepted, as work still to do. With every one of these claims accepted, the loop of claims states that the propositions and the source are equivalent (Cycles): what the source implies, its propositions imply, and the source is derived once every proposition is accepted.

Each proposition joins the claims in the store as any claim does (Where a claim joins), so a proposition that cannot stand with another, of the same source or of any other, is under a NOT a machine proves. A level pairs the source's own claim as it pairs any claim, since no claim has a type. A strategy may leave the source's claim out, as a narrowing, and let its propositions stand in its place.

Until a machine an agent trusts proves the source's claim, as the person's machine does when the person vouches for the source, the source reads not accepted, and a proposition is accepted only where a machine proves it on its own. To read what the source leads to, an agent assigns the what-if machine to the source's claim: in a view that trusts the what-if machine, the source is accepted, every proposition is derived, and each contradiction among them or with the store's claims is read with provenance that ends at the source (A what-if).

When the source has a later version, the agent that tracks the source writes the later bytes as a revision of the earlier bytes, which it names by their hash. The revision propagates to each claim whose premise is the source: the propagated revision names the later version and keeps the claim's assignments, so each proposition is proved again against the later version, and one the later version no longer states is no longer derived. The revision propagates to the claim that concludes the source too, with the later version as the conclusion. Where the later version states more than the propositions do, a machine does not prove that claim, and the agent writes the propositions the later version adds and a claim that all of its propositions imply the later version.

### A what-if

Realizing and a what-if are the same work read in two sets of machines:

| Set of machines | Has | So |
|---|---|---|
| The set an agent relies on | The machines that compute, ask, or make claims so | A claim not yet accepted becomes accepted |
| The what-if's set | Those machines and the what-if machine, assigned to each claim the what-if is about | A claim the what-if machine is assigned to reads accepted, and what is derived from it is worked |

No set an agent relies on has the what-if machine. That is the protocol of the agents that keep the sets, as the what-if machine is no special machine but one that reads nothing and proves.

#### What a what-if shows

In a what-if, the what-if machine proves each claim it is assigned to, the claims that name such a claim as a premise become work for the machines assigned to them, and the view with the what-if machine trusted shows what the what-if leads to.

The diff of the view without the what-if machine and the one with it is the what-if's result. A contradiction under the what-if is found by the one rule, and its provenance ends at the claim the what-if machine proved.

A revision or an assignment made for the what-if is signed by a key kept for the what-if and trusted only where the what-if machine is trusted, so a view without that key reads none of it.

#### What a what-if leaves

Every `accept` the what-if gains from another machine stands, on its exact claim, and counts in the view of any agent that trusts that machine, so realizing the what-if later takes only the work that makes claims so.

Work built on a premise that may never be accepted, such as P ≠ NP, is read in a set of machines in which the what-if machine proves that premise, and every `accept` such work gains stands, on its exact claim, for any agent that trusts the same machine and key.

#### A what-if done in fact

Where the world can be copied, as code can, a what-if may also be done in fact: in a copy of the world that has a store of its own, such as a git worktree with its own store. A command opens the store nearest the directory it starts in, so an agent that works in the copy changes the copy and signs its exits in the copy's store.

## Many stores

Praxis is many stores that sync, not one store with many agents. One store is the case of one, and one source of truth remains possible under many stores.

### A merge

A store's log is a set of actions, and a merge of two stores is the union of the two sets. So a merge cannot fail and decides nothing: every reference is a hash, and two writes never meet in one name.

`(accepted *)` only grows under a merge. A merge can also show something neither store held, and each is read from the merged set, and none is a failure:

- A claim that is derived from one store's premise and the other's claim with premises.
- A contradiction.
- A contested claim.
- Two current revisions of one claim.

A merge of logs is no merge of beliefs. One set of actions reads three ways: with one agent's machines and keys, with the other's, and with the union of the two. The diff of those views is where the two agents disagree, each down to a claim and its machines.

Praxis merges without deciding and never resolves: no neutral rule picks which belief to drop.

### Central planning and competition

Praxis serves central planning and competition from the same core.

| | Central planning | Competition |
|---|---|---|
| Machines and keys | Every agent reads with one set | Each agent reads with its own |
| Who works what | An authority leases each unsigned assignment to an agent, which is scheduling and changes as fast as work does | Agents work with no lease |
| The same work done twice | Kept from happening | Accepted, and every `sign` stands |

Under central planning, an authority keeps an agent off a claim by leaving the claim out of the agent's store. The lease's fencing token lets the resource an agent changes refuse an agent whose lease another agent has since taken (The lease).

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

A term's place says whether it is a set or a relation: the first term of `image`, the term of `converse`, `closure`, and `topo`, and the terms of an operator in such a place are relations. Parsing a printed term returns the term. A parse error names what the grammar expected, what it found, and the character offset.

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
| `(closure R)` | R composed with itself one or more times: the least transitive relation containing R |
| `(accepted S)` | the claims of S accepted among S (Accepted) |
| `(match "text")` | the claims whose id, `px-N`, or statement contains the text, ignoring case; a statement is read as UTF-8, with each invalid byte read as U+FFFD |

A query's value is a sequence of claims and machines. A set's is its members in creation order, the order of the actions (The log) applied to the action that first names each. A sort is outermost and takes one set:

| Query | Sequence |
|---|---|
| a set, `(sort created S)` | S in creation order |
| `(sort (topo R) S)` | S with each member before every member of S that `(closure R)` reaches from it, so a member S leaves out still carries the order; ties in creation order; on a cycle, the oldest member left first |

A view interprets the names. The core supplies one operator, `accepted`, and these relations, and nothing else that is read from the log keeps a name in the core:

| Relation | From, to | Holds |
|---|---|---|
| `premise` | a claim, a claim | each claim with each of its premises |
| `conclusion` | a claim, a claim | each claim with its conclusion |
| `revises` | a claim, a claim | each claim that a `revise` action that counts names, with each claim it revises (Truth over time) |
| `assignment` | a claim, a machine | the assignments (Assignments and what an agent trusts) |
| `accept` | a claim, a machine | each `accept`: a `sign` of exit 0 whose machine and key the agent trusts |
| `reject` | a claim, a machine | each `reject`: a `sign` of exit 1 whose machine and key the agent trusts |
| `lease` | a claim, a machine | the live leases, when the view is of the store as it is; empty otherwise. It is the one relation not read from actions |

An interface adds named sets of its own to a view before it queries it; the named sets are data, and that is the plugin seam. A name the view lacks is an error.

### Query vocabulary

Each adjective of this file is a query. A capital letter stands for the query of an earlier row.

| Word | Query |
|---|---|
| premises of x | `(image premise "x")` |
| the claims that name x as a premise | `(image (converse premise) "x")` |
| the conclusion of x | `(image conclusion "x")` |
| the claims that conclude x | `(image (converse conclusion) "x")` |
| claims with premises | `(image (converse premise) *)` |
| N, the NOTs | `(minus (image (converse premise) *) (image (converse conclusion) *))` |
| revised | `(image (minus (closure revises) (converse (closure revises))) *)` |
| C, current | `(minus * revised)` |
| A, accepted among the current claims | `(accepted C)` |
| not accepted | `(minus C A)` |
| accepted, and not accepted without x | `(minus A (accepted (minus C "x")))` |
| contested | `(intersect (image (converse accept) (image accept *)) (image (converse reject) (image reject *)))` |
| in a contradiction | `(image premise (minus (intersect N A) (image (converse premise) (minus * A))))` |
| O, a relation: the unsigned assignments | `(minus assignment (union accept reject))` |
| U, with an unsigned assignment | `(image (converse O) (image O *))` |
| ready | `(minus (intersect U C) (image (converse premise) (minus * A)))` |
| leased | `(image (converse lease) (image lease *))` |
| assigned to me | `(image (converse assignment) "<my machine>")` |
| the machines that accepted x | `(image accept "x")` |
## Interfaces

Each interface translates its own protocol into `core`'s functions and reaches nothing past `core`: a person's keystrokes, an LLM session's tool calls, a script's arguments, an agent's loop of work, a source's event. Every write is one of the log's actions, so the log's refusals apply to every interface.

A claim is named by its `px-N` or by its id in each interface, and every function of `core` that takes a claim takes either.

### An interface's own state

An interface's own state belongs to the interface and enters no store: an agent's selection of claims, its named views, and the agent's machine and key.

A named view is a name that an interface keeps for a set of machines and keys an agent trusts. The name is shorthand and nothing else: `view` takes the machines and the keys and never a name, two names for the same machines and keys name one view, and no name stands before another. A named view is read over the store as it is unless a set of actions is passed with it.

A view with no machine and no key trusted has no accepted claim and no assignment. So an interface offers a first named view, named `default`, with the agent's own machine and key trusted.

The machines and the keys of a named view decide what is accepted in it, so an interface changes a person's named view on the person's own word alone. The command line takes the person's command. A model's session asks the person through its client, which shows the person the question or answers it by a hook that the person set up, and the interface changes the named view only when the person agrees. A session whose client cannot ask the person changes no named view, and shows the person the command that changes it.

### `core`'s functions

`core`'s functions are the writes and reads this file names, each whole and callable alone.

No path leaves Praxis. An interface reaches `core` only and names no other interface, and each of the log, the live state, and the CAS is reached by one module of `core` alone.

Each write also takes the key that signs: the key's id, and a function that signs an action's lines. The lines name the store's last action and are known only in the write, so the write asks for each signature, and the private key stays at the interface's boundary.

| Function | Takes | Returns |
|---|---|---|
| `open` | where the store is | the store |
| `claim` | a statement, or premises and a conclusion | the claim |
| `revise` | a claim or a machine's bytes, and the claims or the machines it revises | the revision |
| `assign` | a claim, and a machine by its hash or its bytes | the assignment |
| `withdraw` | the `assign` actions to remove | — |
| `sign` | a claim, a machine, and an exit, 0 or 1 | the `sign` action |
| `lease` | a claim and a machine; the second form adds the period | the lease, once held, with its fencing token |
| `view` | a store and a set of its actions, for those actions and every action before them; the leases held now, or none for the store's past; and the machines and the keys an agent trusts | the view: each claim with its statement, its premises, its conclusion, and its `px-N`, each trusted machine with its bytes where the store has them, the relations a query reads, and `accepted` |
| `query` | a view and a term | a sequence of claims and machines |
| `diff` | two views | the claims no longer accepted and the claims newly in a contradiction, each with its provenance and its cause |

### Where a store is found

A store is found as git finds `.git`: a command opens the nearest store up from the directory it starts in, and with none, the home directory's.

Each command reads its environment variables, its directory, and its arguments once, at its boundary, and hands the paths down. No function below the boundary reads them.

## Not in Praxis

### Machines

| Absent |
|---|
| Counterparts to linters, typesetting, and toolchains: Praxis calls them as machines |
| A machine that the core runs, or that anything runs a second time to check a record |
| An input to a machine beside a claim's context |
| An agent named as the one that wrote or owns a machine |
| A special machine: one that holds a key, one that checks an action's signature, or a person apart from the machine that asks the person |
| A mode on a machine |
| A type or a role of machine: one that checks a claim apart from one that makes it so |
| A trace's format read by Praxis, or a trace kept in an entry |

### The log and its entries

| Absent |
|---|
| Git or any version control inside Praxis |
| CAS manifests and file trees |
| Context files, folders, a workspace lifecycle, `publish` |
| Capability tokens and roles |
| A time in an entry |
| The machines or keys an agent trusts, written to the log, named in a claim, or named in an assignment |
| A condition on an assignment: an assignment is a claim and a machine and nothing more |
| An assignment to a key, or a `sign` that names no machine |
| A retry: a second `sign` of one machine on one claim under one key |
| A second action that records an exit beside `sign` |
| An action added for one query |
| A branch head, or any name for a line of the log, held by the store |
| A name that finds a machine or a claim, beside its hash and a store's `px-N` |
| A file, folder, or configuration of a store kept by hand |

### Views

| Absent |
|---|
| A view that depends on the order in which actions arrived |
| A query of truth that reads a revision or an assignment |
| A name for a view in the core: a view is its arguments, and a name is an interface's shorthand for them |
| A second word, or a tense, for accepted in a second set of claims |
| A rule that resolves two agents' beliefs |
| An order of sets of machines held by Praxis |
| A claim's material, or its projections: a rendering of claims is no part of the graph |
| s-expressions outside the query |

### Work

| Absent |
|---|
| Human approval gates |
| A state machine over steps, or a queue that a write adds to |
| Work that the core starts, or a loop that the core starts |
| A claim that the core makes: propagation is a strategy |
| A strategy or a level held in the core |
| An agent, or a schedule of which agent works on what, held in the log |
| The log reading the live state |

### Interfaces

| Absent |
|---|
| A second door into `core` beside its functions |
| An interface that reaches another |

## The words

Each word below names one thing, in this file and in every interface. An interface made for one field says that field's words, such as "ticket" for a claim: each such word stands for exactly one word below or one named set, and the interface shows which. A thing with no word here is described in these words and takes no noun of its own. The words lie in four layers: entries, which are nouns; actions, which are imperatives; what a view contains; and what is outside the core.

| Layer | Word | Meaning |
|---|---|---|
| entry | entry | a claim or an action, named by the hash of its bytes |
| entry | claim | an entry of a statement, premises, and a conclusion: a thing that is true or false |
| entry | statement | a claim's bytes, which machines read and the graph does not |
| entry | premise | a claim that another claim names as an input |
| entry | conclusion | the claim that a claim with premises names as its output |
| entry | NOT | a claim with premises and no conclusion: its premises are not all true |
| entry | machine | an executable that, run on a claim, exits 0 when it proves the claim and 1 when it does not, named by the hash of its bytes (A machine) |
| action | action | one entry of the log, done by being written. It names the actions it was written after, its type in the imperative present, `claim`, `revise`, `assign`, `withdraw`, or `sign`, and its key, and it carries the key's signature |
| action | key | what signs an action, named by the hash of its public key (The log) |
| action | signature | a key's signature over an action's lines, which Praxis checks |
| action | log | a store's set of actions, in which nothing changes |
| action | exit | what a `sign` action records of a machine's run on a claim: 0, the machine proved the claim; 1, it did not. A run that ends any other way leaves nothing to sign |
| view | counts | an action counts in an agent's view when the agent trusts the key that signed it, and a `sign` counts when the agent also trusts the machine it names |
| view | `accept` | the relation of the `sign` actions of exit 0 that count, and an `accept` is one of them; written in code font, since it is a relation's name and differs from accepted |
| view | `reject` | the relation of the `sign` actions of exit 1 that count, and a `reject` is one of them: a trusted machine did not prove the claim, which is no proof that the claim is false |
| view | assignment | a claim and a machine that an `assign` action names and no `withdraw` action removes: the machine is to run on the claim |
| view | unsigned | an assignment whose machine has neither an `accept` nor a `reject` on its claim |
| view | revision | a claim or a machine that a `revise` action names on its first line, with each claim or machine it revises |
| view | revised | a claim that a revision revises and that does not revise that revision in turn: at once when the claim is not accepted, and otherwise once the revision is accepted |
| view | current | a claim that is not revised |
| view | accepted | among a set of claims: a claim of the set that has an `accept`, or that is derived |
| view | derived | a claim is derived when it is the conclusion of an accepted claim whose premises are all accepted |
| view | contested | a claim that has an `accept` and a `reject` |
| view | contradiction | `accept`s that cannot all stand: a NOT is accepted, and so is every one of its premises. It is read and never an entry; each of those premises is in the contradiction |
| view | view | the relations and `accepted` that `view` computes from a set of actions and the machines and the keys an agent trusts. Each agent has its own, and a view has no name in the core: its arguments are the whole of it |
| view | diff | the claims that are worse in one view than in another: claims no longer accepted, and claims newly in a contradiction |
| view | provenance | the accepted claims that conclude a claim, with their premises, traced down to the claims with an `accept` |
| view | change | one revision and the work it starts |
| outside | work | one run of a machine on a claim |
| outside | proved | what a machine did on a claim when its run exited 0, the same for every agent, where accepted is what counts for one agent |
| outside | agent | whoever holds a key and signs actions with it: a person, an LLM session, or a script. A machine is never an agent: it holds no key, and the agent that ran it answers for its exit |
| outside | interface | the channel through which an agent writes actions and reads the store: the command line, the TUI, the MCP server, or a script's calls to `core` |
| outside | the what-if machine | a machine that reads nothing and proves every claim it runs on |
| outside | named view | a name that an interface keeps for a set of machines and keys an agent trusts |
| outside | loop | an agent's keeping of one relation: what is wanted of it, less what is there, written as that relation's action. There are four: claiming, revising, assigning, and work |
| outside | reconciliation | the form of the four loops |
| outside | strategy | what an agent wants of a relation: a function from the store's relations to what a loop writes, said with its loop |
| outside | propagation | the strategy by which a revision reaches each claim that names the revised claim: that claim gets a revision of its own, a propagated revision, which names the revision in that place |
| outside | level | at level k, every k current claims with no premises have their k + 1 claims with premises |

There is one type of claim. "A claim with premises" and "NOT" say whether a claim has premises and whether it has a conclusion, and nothing else in a claim says which it is. The machines and the keys an agent trusts take no noun: they are arguments of `view`, and a named view is a name that an interface keeps for a set of them. A machine's trace is its stderr (A machine), and provenance is the word for the path from a claim down to the `accept`s under it. Truth maintenance systems have the same structure under other names: lecture notes on the field say "A justification node has inputs from sentence nodes, its premises or justifiers, and has output to a sentence node, its conclusion or justificand." [2] Praxis keeps its own words, and "a claim with premises" stands where that field says "justification".

---

## Sources

[1] [Kleppmann, "How to do distributed locking"](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html)
[2] [Lecture notes on truth maintenance systems](https://cis.temple.edu/~giorgio/cis587/readings/tms.html)
[3] [Hellerstein and Alvaro, "Keeping CALM: When Distributed Consistency Is Easy"](https://arxiv.org/abs/1901.01930)
[4] [`test`, EXIT STATUS, in POSIX.1-2024 (IEEE Std 1003.1-2024)](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/test.html)
[5] [`ssh-keygen(1)`, `-Y sign`, in the OpenBSD manual](https://man.openbsd.org/ssh-keygen.1)
[6] [Alpern and Schneider, "Defining Liveness"](https://doi.org/10.1016/0020-0190(85)90056-0)
[7] [Fischer, Lynch, and Paterson, "Impossibility of Distributed Consensus with One Faulty Process"](https://doi.org/10.1145/3149.214121)
[8] [Chandra and Toueg, "Unreliable Failure Detectors for Reliable Distributed Systems"](https://doi.org/10.1145/226643.226647)
[9] [Dwork, Lynch, and Stockmeyer, "Consensus in the Presence of Partial Synchrony"](https://doi.org/10.1145/42282.42283)
[10] [Gray and Cheriton, "Leases: An Efficient Fault-Tolerant Mechanism for Distributed File Cache Consistency"](https://doi.org/10.1145/74850.74870)
[11] [Haynes and Noveck, eds., "Network File System (NFS) Version 4 Protocol", RFC 7530, section 9.5](https://www.rfc-editor.org/rfc/rfc7530#section-9.5)
[12] [Turing, "On Computable Numbers, with an Application to the Entscheidungsproblem"](https://doi.org/10.1112/plms/s2-42.1.230)
[13] [Junker, "QuickXplain: Preferred Explanations and Relaxations for Over-Constrained Problems"](https://cdn.aaai.org/AAAI/2004/AAAI04-027.pdf) (AAAI-04, pp. 170–171)
