# Praxis

Praxis is a store of claims in which a claim is accepted only on a proof that the reader trusts. A claim is a statement, or premises with the conclusion that follows from them, or premises that cannot all be true. A machine, which is a program, proves a claim or does not, and a key signs the result into the store's log. Each agent chooses the keys that it trusts, and the claims that are accepted for that agent are computed from the log and those choices.

This document specifies the core of Praxis: the definitions, encodings, and rules on which every part of Praxis depends. The documentation in `docs/` specifies each kit, strategy, and interface. A term is in italics where it is defined, and the section "Terms" lists the place of each definition.

```mermaid
flowchart LR
  subgraph outside["Outside the core"]
    C["Loop of claiming"]
    W["Loop of work"]
    M["Machines"]
    N[("Named view: trust, set aside, goals, assigned machines")]
    I["Interfaces"]
  end
  subgraph core["The core"]
    S[("Store: claims and the log")]
    V["View"]
  end
  C -->|"sign"| S
  W -->|"run on a claim"| M
  M -->|"exit"| W
  W -->|"sign"| S
  S --> V
  N -->|"trust, set aside"| V
  N -->|"goals, assigned machines"| W
  V --> C
  V --> W
  V --> I
```

## Purpose

AI agents produce plausible statements faster than a person can check them, forget between sessions, and contradict earlier work without noticing. Praxis addresses each failure with one property of the store:

| Failure | Property |
|---|---|
| Unchecked statements | Writing a claim accepts it only for an agent that trusts the writer's key. For every other agent, a claim is accepted only on a proof. |
| Forgetting | The store keeps every claim, and an accepted claim traces to the proofs under it. |
| Unnoticed contradiction | A set of statements that cannot all be true is itself a claim, which a machine can prove. |

A claim that is not accepted is work to do, so the store is a record of knowledge and a list of tasks at once. Martin-Löf gives a proposition the same two readings: "A is a problem (task)" and "a is a method of solving the problem" [8].

## The nine statements

The nine statements are the design. Every other section applies them, and the nine statements prevail over any section that disagrees with them.

1. The log's actions are of one type: `sign`.
2. Every action is signed by a key, and Praxis checks the signature.
3. A claim is a statement, or premises and the conclusion that follows from what they say, or premises that cannot all be true by what they say.
4. A machine is a program together with a key. Run on a claim, the program exits 0 when it proves the claim and exits with any other status when it does not. It proves a claim by computing, by examining the world, or by asking a model, and it changes nothing. No action names a machine.
5. Work is one run of a machine on a claim. It happens outside the log and writes nothing.
6. A `sign` records the exit that a key states on a claim: it consists of the key, the claim's id, the exit, and the key's signature. A machine's key states the exit of a run, a person's key states the person's own judgement, and writing a claim is signing exit 0 on it.
7. A view is the log read with one agent's choices: the keys the agent trusts, and the claims the agent sets aside. No action records those choices.
8. A claim is accepted in a view when a `sign` of exit 0 that counts names it, or when it is the conclusion of an accepted claim whose premises are all accepted. A `sign` counts when the agent trusts its key.
9. Two counting `sign` actions on a claim, one of exit 0 and one of exit 1, make it contested, and nothing resolves it.

## Components

Praxis consists of a core and the programs around it. The *core* is a library that writes the store and computes views. It reads no statement, runs no machine, and starts no loop.

| Component | Responsibility | Specified in |
|---|---|---|
| Core | Write claims and actions, check signatures, compute views, queries, and diffs | The store; Views; Queries |
| Machine | Prove a claim | Machines |
| Named view | Store one agent's choices | Agents |
| Loop of claiming | Write the claims that a strategy calls for | Loops |
| Loop of work | Run machines on the claims that the goals need, and write each `sign` | Loops |
| Kit | Supply a language's statements, machines, and named relations | Kits |
| Interface | Show a view and accept an agent's input | Interfaces |

An agent can replace any component except the core.

## Claims

A *claim* is a statement or a claim with premises. Statements are the atoms of the logic, and claims with premises relate them.

### Statements

A *statement* is a claim that consists of bytes in some language. The core compares statements by their bytes and interprets none of them. A statement satisfies three conditions, which are the responsibility of the agent that writes it:

- **Self-contained.** The statement names everything that it refers to, and a reader needs no other text.
- **Single.** The statement states one proposition. "A and B" is two statements.
- **Fixed.** The statement names each time and each version on which its truth depends, as in "at commit A, `run` takes a lease". Its truth is then the same at every later time.

A conditional about the world, such as "if it rains, the picnic moves", is a statement.

The store does not record which version of a repository or a document is the latest. Statements about two versions are different statements, and both remain true.

### Claims with premises

A *claim with premises* consists of a nonempty set of statements, its *premises*, and at most one further statement, its *conclusion*.

| Conclusion | Written | Meaning |
|---|---|---|
| One | {p₁, …, pₙ} ⇒ c | In every case in which the premises are all true, c is true. |
| None | {p₁, …, pₙ} ⇒ | In no case are the premises all true. |

A claim with premises and no conclusion is called a *NOT*. A claim with premises *holds* when its meaning is true. Premises *imply* a conclusion when the claim that joins them holds.

The two meanings are entailment and unsatisfiability. Γ entails φ "if and only if v ⊨ φ for every valuation v for which v ⊨ Γ", and Γ is unsatisfiable when no valuation satisfies it [1]. Both concern what the statements say, so a claim with premises can hold when its premises are false.

A fact that links the premises to the conclusion is itself a premise:

| Claim | Holds |
|---|---|
| {"it rains"} ⇒ "the picnic moves" | No |
| {"it rains", "if it rains, the picnic moves"} ⇒ "the picnic moves" | Yes |
| {"it rains", "it does not rain"} ⇒ | Yes |

Premises and conclusions are statements, as the two sides of an entailment are formulas. An implication is therefore used as a premise in the form of a conditional statement. By the semantic deduction theorem, "Γ ⊨ φ → ψ if and only if Γ ∪ {φ} ⊨ ψ" [1], so {a} ⇒ c holds exactly when the statement "if a, then c" is true in every case.

Premises are joined by "and". Several claims with the same conclusion are alternative proofs of that conclusion. A conclusion "c and d" is written as two claims, and a conclusion "c or d" is one statement.

### Encoding

Each claim has one encoding, and its *id* is the SHA-256 of the encoding, written as 64 lowercase hexadecimal digits.

| Claim | Encoding |
|---|---|
| Statement | The statement's bytes |
| Claim with premises | If there is a conclusion, the byte `0x00` and the 32 bytes of the conclusion's id; then, for each premise, in ascending order of the ids, the byte `0x01` and the 32 bytes of the premise's id |

The byte before an id states the id's role, conclusion or premise, and the encoding has no other field: no count, no length, and no mark of a claim's form. The conclusion comes first, as the head of a Horn clause is written before its body, and a claim with no conclusion begins with its first premise. The encoding is 33 bytes for each premise, and 33 more when the claim has a conclusion, in ascending order of those 33 bytes. A statement is nonempty, and bytes that form the encoding of a claim with premises are never a statement, so the encoding determines the claim. A statement of printable text begins with neither role byte, so the store refuses no such statement for its form.

Equal claims have equal ids in every store. A git commit in a SHA-256 repository has the same id in Praxis as in git when the statement is the bytes that git hashes.

Each store also numbers its claims `px-1`, `px-2`, and so on, in the order in which it received them. The numbers are local to the store.

## The store

A *store* consists of claims and a log. The *log* is a set of signed actions, partially ordered by the actions that each action lists in its `from` field. Claims and actions are added to a store and are never changed or removed.

### Actions

An *action* is a `sign`: a key's signature that states exit 0 or exit 1 on a claim. The log has this one type of action. An agent writes a claim by signing exit 0 on it, so a claim enters a store with its first `sign`, and every claim of a store is named by an action.

An action is encoded as the bytes of five fields in the order of the table, and its id is the SHA-256 of the encoding.

| Field | Bytes | Value |
|---|---|---|
| `key` | 32 | The key that signs the action |
| `claim` | 32 | The id of the claim |
| `exit` | 1 | `0x00` or `0x01`, for exit 0 or 1 |
| `from` | 32 for each action listed | The ids of the actions that this action was signed from, in ascending order |
| `signature` | 7,856 | The key's signature over all earlier bytes |

Every field is present in every action. The encoding states no version, type, count, or length, and it has no padding. The `from` field occupies the bytes between the first 65 and the last 7,856, so an encoding is valid only when its length less 7,921 is a multiple of 32 that is not negative, and the number of actions listed has no bound.

The fields are in the order of a function, its argument, and its value: a key states an exit on a claim. The first 64 bytes are the pair of the key and the claim, which at most one action of a store has. Each of the first three fields is at a fixed offset, and the signature is last because it covers every byte before it.

A store may save an action in another form, provided that it can reproduce the encoding. How a store partitions and indexes its actions, by key, by claim, or by both, is the store's choice and changes no id. The store contains no machine, no trace of a run, and no time of writing.

### Keys and signatures

A *key* is a public key of SLH-DSA-SHA2-128s, a stateless hash-based signature scheme of FIPS 205 [17]. A key is 32 bytes. An action contains the key itself, so a key has no other id, and a named view's file writes a key as 64 lowercase hexadecimal digits.

A signature is an SLH-DSA-SHA2-128s signature, which is 7,856 bytes. An action is valid when its signature verifies under its key over the bytes before the signature. An agent signs with the deterministic variant of FIPS 205 and an empty context string, so an agent that signs the same bytes again makes the same signature and the same action. The store cannot require that variant, because the verification of FIPS 205 accepts a signature whatever value randomized it [17]. The holder of a key can therefore make two valid actions that differ only in their signatures, and the two have different ids.

The security of the scheme rests on its hash function alone, and the ids of claims and of actions rest on a hash function already. One scheme is fixed for every store, because the `key` field is the key, and every key therefore has one length. An action names no scheme, so one rule decides in every program whether an action is valid, and no agent weighs the scheme of one key against the scheme of another.

A signature establishes which key asserts an action and does not establish that the action is true, as in the calculus of Abadi and others, where "the key K says s" [10]. The core receives a key and a signing function. The private key stays with the caller.

### The `from` field

The *`from` field* of an action lists the latest actions in the store when the action is written: those that no other action lists. A store's first action lists none. After a merge, an action can list several.

Writes to one store are serialized, so concurrent writers do not create branches in the log.

The `from` field serves three purposes:

- **History.** A past state of the store is a set of actions that includes the actions that each of its members lists.
- **Integrity.** An action's id depends on the ids that it lists. An action cannot be backdated, and its removal is detectable wherever a later action remains. Haber and Stornetta introduced such linking for time-stamps, where a service "cannot feasibly back-date a document" because later certificates contain bits of it [14].
- **Synchronization.** Two stores find their differences by comparing their latest actions and following the `from` fields.

A log whose actions list earlier actions is a Merkle-Clock: "New events are added as new root nodes", and the structure "corresponds in fact to a Grow-Only-Set" [15].

An action that is listed gives no logical support to the action that lists it. Acceptance depends on the `from` field in one way: an agent can limit a trusted key to a past state of the log, as the section "Counting" states.

A claim has no order, because a statement's truth is the same at every time. An action has an order, because an agent signs it when the store contains some actions and not others. The order is partial and no clock states it: one action is earlier than another only where the second lists the first, directly or through other actions.

Where a sequence is required, actions take *log order*: an action with a longer chain of successors comes first, and ties are ordered by id. Every action comes after the actions that it lists in this order.

### Refusals

The store refuses a write in any of these cases:

- A statement is empty or has the encoding of a claim with premises.
- A premise or a conclusion is not a statement in the store.
- A claim has a conclusion and no premises.
- A `sign` names a claim that is not in the store and that the write does not give.
- A `sign` names an exit other than 0 and 1.
- The same key has already signed an exit on the same claim.
- The signature is not valid.

The rule of one `sign` for each key and claim prevents an agent from repeating a run under one key until the machine proves the claim.

Writing a claim that the same key has written returns the claim's id and adds no action.

### Merging

The *merge* of two stores is the union of their claims and of their logs. The store that takes in the other's actions checks each signature. A merge has no conflicts to resolve, because equal ids denote equal entries. Union is commutative, associative, and idempotent, which are the conditions under which replicas that received the same updates reach the same state [13].

Two stores can each contain a `sign` of one key on one claim. The merged store keeps both.

## Views

A *view* is a function of a set of actions, the keys K that an agent trusts with the limit on each, and the claims X that the agent sets aside. It determines which claims are accepted, contested, and in a contradiction.

No view is privileged. Each agent controls its own trust, which Blaze, Feigenbaum, and Lacy call "local control of trust relationships" [11], and two agents can read one log differently.

### Counting

A `sign` *counts* when its key is in K and the `sign` is within the key's limit, where the agent has set one. An `accept` is a `sign` of exit 0 that counts, and a `reject` is a `sign` of exit 1 that counts.

A *limit* on a trusted key is a set of actions that the agent names. A `sign` of the key is within the limit when it is one of the named actions or when a named action lists it, directly or through other actions. A named action that a set of actions lacks puts no `sign` within the limit there. A key with no limit counts in every `sign`.

An agent limits a key that is no longer good: one whose private key was lost or copied, or whose holder the agent no longer believes. The store cannot tell the two cases apart, because an action states a key and nothing of who held it. The named actions are a past state of the log in which the agent still believes the key. Whoever has the private key cannot add a `sign` to that state, because each action's id depends on the ids that it lists, so the key's signs within the limit count as before and its other signs do not. The agent then trusts another key, and the holder of that key signs again what the limited key signed outside the limit. The log records no link between the two keys.

A limit cannot tell an honest `sign` from a forged one where neither is within it. A `sign` that the key's holder made in another store before the loss, and that no named action lists, does not count until the agent names an action that lists it.

### Acceptance

The *accepted* claims are the least set T of claims outside X that is closed under two rules:

1. A claim outside X that has an `accept` is in T.
2. A statement outside X is in T when it is the conclusion of a claim in T whose premises are all in T.

A statement that is in T by rule 2 is *derived*. Rule 2 is modus ponens, which the core applies without a machine.

A claim that is not accepted is unproved for the agent. It may be true or false.

### Properties of acceptance

Statements, claims with a conclusion, and NOTs correspond to the facts, the definite clauses, and the goal clauses of propositional Horn logic. The word "goal" has two uses here: a NOT has the form of a goal clause, and an agent's goals are the claims that the agent wants accepted, which is the use of the word in logic programming. The graph of claims joined by premises and conclusions is called the *Horn graph*. T is the least fixpoint of the two rules, as the meaning of a logic program is "the minimal fixpoint of a transformation associated with the program" [2]. Four properties follow:

- **Uniqueness.** T exists and is unique, because both rules are monotone and a monotone function on a complete lattice has a least fixpoint [3].
- **Monotonicity.** With X and the limits fixed, T only grows as actions or trusted keys are added. With the other arguments fixed, T only shrinks as claims are added to X or as a key is given a limit, and T only grows as an action is added to a limit.
- **Order independence.** T depends on the set of actions and on no order of arrival. A limit reads the `from` fields, which are part of the actions, so it adds no dependence on arrival. Stores therefore merge without coordination: "the programs that have consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic" [12].
- **Soundness.** If every statement with an `accept` is true and every accepted claim with premises holds, every derived statement is true.

Claims that form a cycle, such as {a} ⇒ b and {b} ⇒ a, state an equivalence. Because T is the least set, neither a nor b is accepted through the cycle alone.

### Contested claims

A claim is *contested* when it has an `accept` and a `reject`. The two come from different keys. A contested claim is still accepted unless the agent sets it aside.

A `reject` records that a machine did not prove the claim, or that a person judged it not proved. It is no proof that the claim is false. A key that proves a statement false signs exit 0 on a NOT whose one premise is the statement, and the statement is then in a contradiction, as the section "Contradictions" states. A contested claim and a contradiction are therefore two findings: the first is of the keys that checked one claim, and the second is of what several claims say.

A derived statement that has a `reject` and no `accept` is not contested. The derivation and the key disagree, and the disagreement is about what the derivation rests on: a premise, the claim that concludes the statement, or the key that states the `reject`. A view reports such a statement with its provenance, and the statement stays accepted unless the agent sets a claim aside.

### Contradictions

A *contradiction* is an accepted NOT whose premises are all accepted. The view reports it, and every claim in it stays accepted. A NOT has the role of a nogood in truth maintenance, a set of assumptions that leads to a contradiction [6].

```mermaid
flowchart LR
  A["Every lease of Praxis is a file lock on one kernel"]:::acc
  B["Praxis manages a fleet of computers"]:::acc
  C["Whatever manages a fleet of computers has a lease that is no file lock on one kernel"]:::acc
  N(["NOT"]):::acc
  A -->|premise of| N
  B -->|premise of| N
  C -->|premise of| N
  classDef acc fill:#d4edda
```

Green marks an accepted claim. The first two statements are consistent with each other. The third is the fact that makes the set unsatisfiable, so the contradiction can be found only after some agent writes that fact.

A statement c that is false in the world takes the same form. An agent writes "not c", a machine that examines the world proves "not c", and the NOT of c and "not c" holds by what the two statements say.

### Setting a claim aside

An agent *sets aside* a claim by adding it to X. The claim and every statement whose derivations all depend on it are then not accepted in that agent's view. Any claim can be set aside, including one with an `accept`, and removing it from X restores it.

A contradiction ends in an agent's view when the agent sets aside the NOT or one of its premises, or stops trusting a key on which one of them depends.

A correction consists of a new claim and the setting aside of the old one.

### Differences between views

The *diff* from a view V₁ to a view V₂ lists what is worse in V₂:

- each claim that is accepted in V₁ and not in V₂;
- each premise of a contradiction in V₂ that is a premise of no contradiction in V₁.

| V₁ and V₂ differ in | The diff shows the cost of |
|---|---|
| The set of actions | A change to the store, or a merge |
| K | A change of trust |
| X | Setting claims aside |

### Provenance

The *provenance* of an accepted claim is the part of the Horn graph that supports it. From a derived statement, it includes each accepted claim that concludes the statement from accepted premises. From each of those claims, it includes the premises, and so on down. It also includes every `accept` on the claims reached, with the key of each. Truth maintenance records the same structure, "the reasons for program beliefs" [5].

The *cause* of an entry in a diff is the difference in provenance between the two views: the `sign` actions, keys, and claims set aside that support the claim in one view and not in the other.

The provenance of a derived statement is a proof in the sense of the Curry–Howard correspondence, in which a derivation corresponds to a construction [7]. The correspondence ends at an `accept`. An `accept` is the signed exit that a key states, and the store contains no proof beneath it. Its worth is the worth of its key, which is the soundness of the machine that signs with the key or the judgement of the person who holds it, and trust in a key is therefore the agent's choice.

## Machines

A *machine* is a program together with the key that signs the exits of its runs. The program is an executable file, identified by the SHA-256 of its bytes. It receives a claim on standard input and reports the result in its exit code. Every setting of a machine, such as a model or a prompt, is part of the program's bytes, so a program with a changed setting is a different program.

A machine belongs to the view of the agent that runs it. The log names no machine, and no rule of the core gives a meaning to a claim about a machine or about a key.

### Input

A machine runs with no arguments. Its standard input is the *context* of the claim, which is the sequence of the claim's statements:

```text
context  = "statement" record
         | { "premise" record } [ "conclusion" record ]
record   = " " length "\n" bytes
```

`length` is the number of bytes in the statement, in decimal. The premises are in ascending order of their ids. The context omits the ids and any proof of a premise.

### Exit codes

| Exit | Meaning | Recorded |
|---|---|---|
| 0 | The machine proved the claim | `sign` of exit 0 |
| Any other code | The machine did not prove the claim | `sign` of exit 1 |
| None, because a signal or a timeout ended the run | The run failed | Nothing |

A `sign` records whether the exit code is 0 and nothing else of the code, so no meaning depends on which other code a program exits with. A program that breaks and exits has not proved the claim, and its `sign` of exit 1 says so. A machine whose exits an agent no longer believes, such as a program with a fault, has a key that is no longer good, and the agent limits the key or ends its trust in it, as the section "Counting" states. A failed run records nothing, because the machine did not finish, and a later run of the same machine on the same claim can.

A machine that reaches no certain answer exits with a code other than 0. Standard error is the machine's *trace*, in a format of the machine's own, and Praxis does not store it.

### Runs

The agent that runs a machine signs the exit of the run with the machine's key. The agent sets a time limit, because no procedure decides whether a program halts [4]. The machine leads its own process group, and the agent ends that group when the machine exits or the limit passes.

A run checks one claim. Of a statement, it asks whether the statement is true. Of a claim with premises, it asks whether the claim holds, and the machine uses the premises alone: an unstated fact, an unstated exception to a rule, and an unstated existence each leave the claim unproved.

A machine can fail to answer on a claim that holds. Church and Turing "independently proved that the entscheidungsproblem is unsolvable" [4], so no machine decides every entailment between statements of first-order logic. For the same reason, the core treats two statements as equal only when their bytes are equal, and an equivalence between two statements is a pair of claims to prove.

### Means of proof

| Means | Example |
|---|---|
| Computing | A solver decides whether formulas imply a formula. |
| Examining the world | A probe reads whether release 12 runs in production on 5 December 2026. |
| Asking a model | A machine asks a model whether the premises imply the conclusion. |

A person proves a claim by no machine. A person states an exit on a claim with the person's own key, and that `sign` is the person's judgement.

A machine reads the claim's context and, where it examines the world, the world, and it changes neither the world nor the store. A statement can say how the world is to be at a named time or version, as "release 12 runs in production on 5 December 2026" does. Such a statement is not accepted until a machine that examines the world proves it, and the agent that deploys the release does so outside the store.

### Repetition

An agent that doubts a key runs a machine of its own on the claim and signs the exit with that machine's key. A program that computes gives every agent the same exit. A program that asks a model can give different exits, and so can two people, and the claim is then contested for an agent that trusts both keys.

## Agents

An *agent* is a holder of a key: a person, a model's session, or a script. Each agent makes four choices, which the store does not contain:

| Choice | Value | Determines |
|---|---|---|
| *Trust* | A set of keys, each with or without a limit | Acceptance |
| *Set aside* | A set of claims | Acceptance |
| *Goals* | The claims that the agent wants accepted | Work and display |
| *Assigned machines* | The machines of the agent's own that the loop of work runs, each with the query that selects its claims | Work |

### Named views

A *named view* is a file that gives a name to one value of the four choices. It is in the store's folder, beside the store, where an interface finds it by its name. It refers to claims and actions by id, to keys, and to programs by hash, so a copy of it applies to any store. A change to a named view overwrites the previous value. An agent that needs the history keeps the file under version control.

A named view's file has one line for each member of the four choices, one line for each action of a key's limit, one line for each machine of the agent's own, and one line for each key that the agent names: `trust <key>`, `to <key> <id>`, `aside <id>`, `goal <id>`, `assign <key> <query>`, `machine <key> <hash>`, and `name <key> <name>`. A `trust` line names a trusted key. A `to` line names one action of the limit on a key, and a key has as many `to` lines as its limit has actions. An interface refuses a `to` line whose key has no `trust` line in the file. A `machine` line gives the key that a machine signs with and the hash of the machine's program. An `assign` line assigns the machine of that key the claims that its query selects, and the query `*` assigns it every claim. An interface refuses an `assign` line whose key has no `machine` line in the file, and one that states no query. A `name` line gives a key a *name*, a noun phrase after the key and one space, such as `name <key> the forecaster`. A name is the reader's word for a key, as trust is the reader's choice, and the reader names a key whether the view trusts the key or not. A key has at most one `name` line, and no action records a name. An interface shows the name in place of the key, and `view` takes no name, so a name changes nothing that is accepted.

The initial named view is `default`. An interface that makes a named view for a person starts it with the person's own key trusted. It assigns no machine: a view runs only the machines that its agent assigns.

### Authority over a named view

Trust and the claims set aside determine acceptance, so they change in a person's named view only with the person's consent. A model's session asks for consent through its client. If the client cannot ask, the session shows the person the command that makes the change.

A model's session may change the goals and the assigned machines on its own.

### Private keys

An agent signs with the *private key* of a key. An interface makes a pair of a key and its private key only when an agent asks for one under a name. The interface writes the private key to a file of that name in the store's folder, which only the file's owner can read, and it prints the key. The file has no passphrase. A private key of SLH-DSA-SHA2-128s contains its key, so no second file states the key, and an interface prints the key of a named private key on request. An interface refuses to make a pair under a name that has a file.

The store's folder contains the store, the named views, the private keys, and the programs of the agent's machines, so an agent that makes a store in a folder has everything of that store there. A folder under version control that includes the private keys publishes them.

Every write names the private key that signs it. An interface has no default private key and reads none from a named view, so it refuses a write that names no private key. A model's session signs with the private key that the person named when the person started the session.

An agent adds a machine to a named view by giving the machine's program, and gives no key. The interface copies the program into the store's folder under the hash of the program, makes a pair for the machine under that hash as the name when the store's folder has none, and writes the `machine` line with the pair's key. The private key is random and is no function of the program, because an agent that could compute a machine's private key from the program could sign an exit without running the program. A program with a changed byte has another hash, so it is another machine with another key. The loop of work signs a run's exit with the private key of the key that the machine's `machine` line gives, and it takes no other key. It refuses a run when the store's folder lacks the machine's program or that private key, and it names what is missing.

## Loops

A *loop* compares what an agent wants with what the store contains and writes the difference, the form of a controller that "compares a desired state … against the observed state …, and takes actions to converge the observed and desired states" [16]. There are two loops.

| Loop | Wanted | Written |
|---|---|---|
| The loop of claiming | The claims that a strategy calls for | A `sign` of exit 0 on each new claim |
| The loop of work | A run of each assigned machine on each claim that the goals need and that the machine's query selects | A `sign` of each run's exit |

The two loops are independent. Each runs outside the core, and an agent starts each. The loop of work calls no strategy. A strategy is an agent's program, and a strategy that searches starts the loop of work on the claims it wrote and then reads the view again. They interact only through the store: the loop of work proves what the loop of claiming wrote, and the loop of claiming reads what is accepted.

### The loop of claiming

The loop of claiming writes the claims that its strategy calls for and that the store lacks. A *strategy* is a program that decides which claims to write, such as one that divides a goal into premises, one that extracts the propositions of a document, or one that searches for conflicting statements.

A strategy signs with its agent's key. The loop of claiming signs each claim that the strategy writes with the private key of the agent that runs the strategy, the private key that signs the agent's other writes. A view that trusts the agent's key therefore accepts each claim of the strategy as written, because the `sign` of exit 0 on the claim counts in that view. A strategy that searches reads the store through a named view that trusts the keys of the machines and leaves out the agent's key, so a claim that the strategy reads as accepted is a claim that a machine proved or a derived claim. In a view that does not trust the agent's key, a claim of the strategy is accepted only when a `sign` of exit 0 by a trusted machine names the claim or when the claim is derived. An error in a strategy can leave a useful claim unwritten, and in such a view the error makes no claim accepted.

Writing a claim that the agent's key has written adds nothing, so the loop can run again at any time.

### The loop of work

The loop of work runs each assigned machine on the claims that the agent's goals need and that the machine's query selects. The goals *need* the least set of claims that contains each goal, that contains, for each statement in the set, every claim that concludes the statement, together with that claim's premises, and that contains every NOT whose premises are all in the set. The *work left* is the runs that the goals still need: each pair of an assigned machine and a claim that the goals need, that the machine's query selects, and that is not set aside, where the machine's key has no `sign` on the claim.

The goals need such a NOT whichever key wrote it, and whether or not a key that the agent trusts has a `sign` on it. The NOT has work left as any other claim that the goals need has: each assigned machine whose query selects the NOT runs on it, and the agent's trust decides whether a `sign` of exit 0 on the NOT counts. The agent's assign queries decide which of these NOTs the agent's machines check, so the agent limits by its queries the cost of checking the NOTs that many keys write.

An agent assigns a machine the claims of a form that the machine checks, such as the claims with premises. A machine that runs on a claim of another form does not prove the claim, and its `reject` contests the claim where another machine proves it.

A claim that is accepted can have work left. A claim that one assigned machine has proved still needs a run of each other assigned machine, and so does a derived statement, on which no machine has run.

For each run of the work left, the loop proceeds as follows:

1. Run the machine on the claim.
2. If the machine exits, write a `sign` under the machine's key: of exit 0 when the exit code is 0, and of exit 1 when it is any other code.
3. If the run failed, write nothing.

The loop then reads the view again and continues with the work left. It skips a run that has failed since the loop started. The loop ends when no other run is left.

Two assigned machines whose keys the agent trusts and that exit 0 and 1 on one claim leave the claim contested.

A claim that no assigned machine proved needs a change that the loop of work cannot make: a division into premises, or a different claim. That change is the loop of claiming's.

A *lease* is a temporary exclusive right to run one machine on one claim. An agent can take one to avoid duplicate work. The log contains no lease, and acceptance does not depend on one: two agents that run the same program on the same claim write two `sign` actions under two keys, and under one key the store refuses the second.

## Kits

A *kit* supplies statements in a language, machines that read them, and named relations over them. A kit adds no type of action and no rule of acceptance.

A claim with premises can relate statements in different languages. An agent assigns such a claim to a machine that can read every statement of it.

A *named relation* is a relation that a kit computes and an interface adds to a query, such as the relation from a statement in logic to its symbols. It serves to find and display claims, and acceptance does not depend on it. A named relation can read a live source, as the order of commits is read from git.

## Queries

A *query* is an expression that a view evaluates to a sequence of claims, keys, and members of named relations. An agent uses queries to read a view and to select work.

### Grammar

```text
query    = set | "(" "sort" order set ")"
order    = "created" | "(" "topo" relation ")"
set      = "*" | literal | number | id | name
         | "(" "union" set set ")" | "(" "intersect" set* ")"
         | "(" "minus" set set ")" | "(" "image" relation set ")"
         | "(" "accepted" set ")"
         | "(" "match" literal ")"
relation = name | "(" "converse" relation ")" | "(" "closure" relation ")"
         | "(" "union" relation relation ")" | "(" "intersect" relation relation* ")"
         | "(" "minus" relation relation ")"
literal  = '"' (any character but '"' or '\', or '\' then any character)* '"'
number   = "px-" [0-9] [0-9]*
id       = [0-9a-f]{64}
name     = [a-z] [a-z0-9-]*
```

Position determines whether a term is a set or a relation. A term that has the form of a number or of an id is that number or id and is no name. Printing a term and parsing the result returns the same term. A parse error gives the expected input, the actual input, and the character offset.

### Semantics

| Term | Value |
|---|---|
| `*` | Every claim |
| `px-17`, `<id>`, `"px-17"`, `"<id>"` | The member with that number or id, or ∅ |
| `(union A B)`, `(minus A B)` | A ∪ B, A ∖ B |
| `(intersect A B …)` | A ∩ B ∩ …; with no argument, every claim |
| `(image R S)` | {y : x ∈ S, (x, y) ∈ R} |
| `(converse R)` | {(y, x) : (x, y) ∈ R} |
| `(closure R)` | The transitive closure of R |
| `(accepted S)` | The accepted claims of the same view with every claim outside S also set aside |
| `(match "text")` | The claims whose number, id, or statement contains the text, ignoring case |

`match` decodes a statement as UTF-8 and reads each invalid byte as U+FFFD.

A set is listed in creation order, which is the log order of the first action that names each member. Members that no action names come last, in order of their ids. `(sort (topo R) S)` lists each member before the members that `(closure R)` relates it to, with ties in creation order. On a cycle, the oldest member comes first.

### Names

The core defines five names:

| Name | Type | Value |
|---|---|---|
| `premise` | Relation | Each claim with each of its premises |
| `conclusion` | Relation | Each claim with its conclusion |
| `accept` | Relation | Each claim with each key that has an `accept` on it |
| `reject` | Relation | Each claim with each key that has a `reject` on it |
| `aside` | Set | The claims set aside |

An interface defines the set `goals`, any sets of its own, and the named relations of the agent's kits. A query that uses an undefined name is an error.

### Common queries

A name in the first column abbreviates its query in later rows.

| Name | Query |
|---|---|
| `A`, accepted | `(accepted *)` |
| `P`, claims with premises | `(image (converse premise) *)` |
| `N`, NOTs | `(minus P (image (converse conclusion) *))` |
| Contested | `(intersect (image (converse accept) (image accept *)) (image (converse reject) (image reject *)))` |
| Accepted without contested claims | `(accepted (minus * contested))` |
| Accepted only with x | `(minus A (accepted (minus * "x")))` |
| Premises of contradictions | `(image premise (minus (intersect N A) (image (converse premise) (minus * A))))` |
| `U`, the goals with the claims under them | `(union goals (image (closure (union (converse conclusion) premise)) (minus goals P)))` |
| Needed by the goals | `(union U (minus N (image (converse premise) (minus * U))))` |
| Derived with a `reject` | `(minus (intersect A (image (converse reject) (image reject *))) (image (converse accept) (image accept *)))` |
| Work left for the assigned machine of the key k and the query q | `(minus (minus (intersect needed q) aside) (image (converse (union accept reject)) "k"))` |
| Support of x | `(image premise (image (converse conclusion) "x"))` |
| Conclusions from x | `(image conclusion (image (converse premise) "x"))` |

The provenance of a query's answer, why each answer holds, has a general algebraic form for Datalog [9], and provenance in Praxis is its instance for the two rules of acceptance.

## Interfaces

An *interface* is a program through which an agent reads and writes a store: the command line, the terminal interface, the web interface, or an MCP server. Every interface uses the functions of the core and depends on no other interface.

### Functions of the core

| Function | Arguments | Result |
|---|---|---|
| `open` | A location | The store |
| `sign` | A claim, or the statement or the premises and optional conclusion of a new claim; an exit; a key | The action's id |
| `view` | A store, a set of actions, K, X | The view |
| `query` | A view, named sets and relations, a term | A sequence |
| `diff` | Two views | What is worse in the second, with provenance and cause |

`view` includes the actions that the given actions list in their `from` fields, and the actions that those list. A function that takes a claim accepts its number or its id.

### Location of a store

A command opens the nearest store in its working directory or a parent of it, as git does. Where neither the working directory nor a parent of it has a store, a command other than the one that makes a store is refused, and the refusal names the command that makes one. A command reads its environment, its working directory, and its arguments once, when it starts.

## Terms

| Term | Section |
|---|---|
| accept, count, limit, reject | Counting |
| accepted, derived | Acceptance |
| action | Actions |
| agent, assigned machines, goals, trust | Agents |
| cause, provenance | Provenance |
| claim | Claims |
| claim with premises, conclusion, hold, imply, NOT, premise | Claims with premises |
| contested | Contested claims |
| context | Input |
| contradiction | Contradictions |
| core | Components |
| diff | Differences between views |
| Horn graph | Properties of acceptance |
| id | Encoding |
| interface | Interfaces |
| key | Keys and signatures |
| kit, named relation | Kits |
| lease, need, work left | The loop of work |
| log, store | The store |
| `from` field, log order | The `from` field |
| loop | Loops |
| machine | Machines |
| merge | Merging |
| name of a key, named view | Named views |
| proof, work | The nine statements |
| query | Queries |
| set aside | Setting a claim aside |
| statement | Statements |
| strategy | The loop of claiming |
| trace | Exit codes |
| view | Views |

---

## Sources

The first sixteen sources are those on which the design rests, in the order of the fields: logic, computability, proof, truth maintenance, trust, distribution, and control. The last two are the standards that the signature and one exit code follow.

[1] [Open Logic Project, "Propositional Logic: Syntax and Semantics"](https://builds.openlogicproject.org/content/propositional-logic/syntax-and-semantics/syntax-and-semantics.pdf) (Definition syn.18, Proposition syn.20, Theorem syn.21)
[2] [van Emden and Kowalski, "The Semantics of Predicate Logic as a Programming Language"](https://doi.org/10.1145/321978.321991) (p. 733)
[3] [Tarski, "A lattice-theoretical fixpoint theorem and its applications"](https://doi.org/10.2140/pjm.1955.5.285) (p. 286)
[4] [Stanford Encyclopedia of Philosophy, "Computability and Complexity"](https://plato.stanford.edu/entries/computability/) (section 1, reporting Church, "A Note on the Entscheidungsproblem", 1936, and [Turing, "On Computable Numbers, with an Application to the Entscheidungsproblem"](https://doi.org/10.1112/plms/s2-42.1.230), 1936)
[5] [Doyle, "A Truth Maintenance System"](https://dspace.mit.edu/handle/1721.1/5733)
[6] [de Kleer, "An Assumption-based TMS"](https://www.dekleer.org/Publications/An%20Assumption-Based%20TMS.pdf)
[7] [Howard, "The Formulae-as-Types Notion of Construction"](https://www.cs.cmu.edu/~crary/819-f09/Howard80.pdf) (p. 481)
[8] [Martin-Löf, "Intuitionistic Type Theory"](https://archive-pml.github.io/martin-lof/pdfs/Bibliopolis-Book-retypeset-1984.pdf) (p. 4)
[9] [Green, Karvounarakis, and Tannen, "Provenance Semirings"](https://doi.org/10.1145/1265530.1265535)
[10] [Abadi, Burrows, Lampson, and Plotkin, "A Calculus for Access Control in Distributed Systems"](https://doi.org/10.1145/155183.155225) (p. 707)
[11] [Blaze, Feigenbaum, and Lacy, "Decentralized Trust Management"](https://doi.org/10.1109/SECPRI.1996.502679) (p. 165)
[12] [Hellerstein and Alvaro, "Keeping CALM: When Distributed Consistency Is Easy"](https://arxiv.org/abs/1901.01930)
[13] [Shapiro, Preguiça, Baquero, and Zawirski, "Conflict-free Replicated Data Types"](https://doi.org/10.1007/978-3-642-24550-3_29) (p. 4)
[14] [Haber and Stornetta, "How To Time-Stamp a Digital Document"](https://doi.org/10.1007/BF00196791) (pp. 99, 104)
[15] [Sanjuán, Pöyhtäri, Teixeira, and Psaras, "Merkle-CRDTs: Merkle-DAGs meet CRDTs"](https://arxiv.org/abs/2004.00107) (section IV)
[16] [Burns, Grant, Oppenheimer, Brewer, and Wilkes, "Borg, Omega, and Kubernetes"](https://doi.org/10.1145/2890784) (p. 82)
[17] [National Institute of Standards and Technology, FIPS 205, "Stateless Hash-Based Digital Signature Standard"](https://doi.org/10.6028/NIST.FIPS.205) (the parameter set SLH-DSA-SHA2-128s)
