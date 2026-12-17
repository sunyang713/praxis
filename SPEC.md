# Praxis

Praxis is a store of claims in which a claim is accepted only on a proof that the reader trusts. A claim is a statement, or premises with the conclusion that follows from them, or premises that cannot all be true. A machine, which is a program, proves a claim or does not, and an agent signs the result into the store's log. Each agent chooses the machines and the keys that it trusts, and the claims that are accepted for that agent are computed from the log and those choices.

This document specifies Praxis. A term is in italics where it is defined, and the section "Terms" lists the place of each definition.

```mermaid
flowchart LR
  subgraph outside["Outside the core"]
    L["Loops and strategies"]
    M["Machines"]
    N[("Named view: trust, set aside, goals, machine order")]
    I["Interfaces"]
  end
  subgraph core["The core"]
    S[("Store: claims and the log")]
    V["View"]
  end
  L -->|"run on a claim"| M
  M -->|"exit"| L
  L -->|"claim, sign"| S
  S --> V
  N -->|"trust, set aside"| V
  N -->|"goals, machine order"| L
  V --> L
  V --> I
```

## Purpose

AI agents produce plausible statements faster than a person can check them, forget between sessions, and contradict earlier work without noticing. Praxis addresses each failure with one property of the store:

| Failure | Property |
|---|---|
| Unchecked statements | Writing a claim accepts nothing. A claim is accepted only on a proof. |
| Forgetting | The store keeps every claim, and an accepted claim traces to the proofs under it. |
| Unnoticed contradiction | A set of statements that cannot all be true is itself a claim, which a machine can prove. |

A claim that is not accepted is work to do, so the store is a record of knowledge and a list of tasks at once.

## The nine statements

The nine statements are the design. Every other section applies them, and the nine statements prevail over any section that disagrees with them.

1. The log's actions are of two types: `claim` and `sign`.
2. Every action is signed by a key, and Praxis checks the signature.
3. A claim is a statement, or premises and the conclusion that follows from what they say, or premises that cannot all be true by what they say.
4. A machine is a program. Run on a claim, it exits 0 when it proves the claim, 1 when it does not, or neither. It proves a claim by computing, by asking a model, by asking a person, or by making the claim so.
5. Work is one run of a machine on a claim. It happens outside the log and writes nothing.
6. A `sign` records a run's exit: it names a claim, a machine by its hash, and the exit.
7. A view is the log read with one agent's choices: the machines and the keys the agent trusts, and the claims the agent sets aside. No action records those choices.
8. A claim is accepted in a view when a `sign` of exit 0 that counts names it, or when it is the conclusion of an accepted claim whose premises are all accepted. A `sign` counts when the agent trusts its machine and its key.
9. Two counting `sign` actions on a claim, one of exit 0 and one of exit 1, make it contested, and nothing resolves it.

## Components

Praxis consists of a core and the programs around it. The *core* is a library that writes the store and computes views. It reads no statement, runs no machine, and starts no loop.

| Component | Responsibility | Section |
|---|---|---|
| Core | Write claims and actions, check signatures, compute views, queries, and diffs | The store; Views; Queries |
| Machine | Prove a claim | Machines |
| Named view | Store one agent's choices | Agents |
| Loop of work | Run machines on the claims that the goals need, and write each `sign` | Loops |
| Strategy | Choose which claims to write, and write them | Loops |
| Lease | Keep two agents from running one machine on one claim at once | Loops |
| Kit | Supply a language's machines and named relations | Kits |
| Interface | Show a view and accept a person's input | Interfaces |

Praxis ships at least one of each component. An agent can replace any component except the core.

## Claims

A *claim* is a statement or a claim with premises. Statements are the atoms of the logic, and claims with premises relate them.

### Statements

A *statement* is a claim that consists of bytes in some language. The core compares statements by their bytes and interprets none of them. A statement satisfies three conditions, which are the responsibility of the agent that writes it:

- **Self-contained.** The statement names everything that it refers to, and a reader needs no other text.
- **Single.** The statement states one proposition. "A and B" is two statements.
- **Fixed.** The statement names each time and each version on which its truth depends, as in "at commit A, `run` takes a lease". Its truth is then the same at every later time.

A conditional about the world, such as "if it rains, the picnic moves", is a statement.

### Claims with premises

A *claim with premises* consists of a nonempty set of statements, its *premises*, and at most one further statement, its *conclusion*.

| Conclusion | Written | Meaning |
|---|---|---|
| One | {p₁, …, pₙ} ⇒ c | In every case in which the premises are all true, c is true. |
| None | {p₁, …, pₙ} ⇒ | In no case are the premises all true. |

A claim with premises and no conclusion is called a *NOT*. A claim with premises *holds* when its meaning is true. Premises *imply* a conclusion when the claim that joins them holds. The two meanings are logical consequence, Γ ⊨ c, and unsatisfiability, Γ ⊨ ⊥. They concern what the statements say, so a claim with premises can hold when its premises are false.

A fact that links the premises to the conclusion is itself a premise:

| Claim | Holds |
|---|---|
| {"it rains"} ⇒ "the picnic moves" | No |
| {"it rains", "if it rains, the picnic moves"} ⇒ "the picnic moves" | Yes |
| {"it rains", "it does not rain"} ⇒ | Yes |

Premises and conclusions are statements, as the two sides of a sequent are formulas. An implication is therefore used as a premise in the form of a conditional statement. By the deduction theorem, {a} ⇒ c holds exactly when the statement "if a, then c" is true in every case.

Premises are joined by "and". Several claims with the same conclusion are alternative proofs of that conclusion. A conclusion "c and d" is written as two claims, and a conclusion "c or d" is one statement.

### Encoding

Each claim has one encoding, and its *id* is the SHA-256 of the encoding, written as 64 lowercase hexadecimal digits.

| Claim | Encoding |
|---|---|
| Statement | The statement's bytes |
| Claim with premises | A line `premise <id>` for each premise, in ascending order of the ids, then a line `conclusion <id>` if there is a conclusion |

Each line ends in one newline byte. A statement is nonempty, and bytes that form the encoding of a claim with premises are never a statement, so the encoding determines the claim.

Equal claims have equal ids in every store. A git commit in a SHA-256 repository has the same id in Praxis as in git when the statement is the bytes that git hashes.

Each store also numbers its claims `px-1`, `px-2`, and so on, in the order in which it received them. The numbers are local to the store.

## The store

A *store* consists of claims and a log. The *log* is a set of signed actions, partially ordered by the predecessors that each action names. Claims and actions are added to a store and are never changed or removed.

### Actions

An *action* is of one of two types:

- A `claim` action adds a claim to the store.
- A `sign` action records that a run of a machine on a claim ended with exit 0 or exit 1.

An action is encoded as lines in the order of the table, and its id is the SHA-256 of the encoding. Each line ends in one newline byte.

| Line | Present in | Value |
|---|---|---|
| `predecessor <id>` | Both types, zero or more lines in ascending order | An immediate predecessor |
| `type <type>` | Both types | `claim` or `sign` |
| `claim <id>` | Both types | The claim added, or the claim on which the machine ran |
| `machine <hash>` | `sign` | The SHA-256 of the machine's bytes |
| `exit <code>` | `sign` | `0` or `1` |
| `key <id>` | Both types | The key that signs the action |
| `signature <hex>` | Both types | The signature over all earlier lines |

A store may save an action in another form, provided that it can reproduce the encoding. The store contains no machine, no trace of a run, and no time of writing.

### Keys and signatures

A *key* is an SSH public key. Its id is the SHA-256 of its SSH wire encoding, which is the digest that OpenSSH prints as the key's fingerprint.

A signature is an SSH signature in the namespace `praxis`, in the format of `ssh-keygen -Y sign` [1], and the `signature` line gives its bytes in hexadecimal. The format includes the public key. An action is valid when that public key has the id on the `key` line and the signature verifies over the lines before it.

The core receives a key's id and a signing function. The private key stays with the caller.

### Predecessors

The *predecessors* of an action are the latest actions in the store when the action is written: those that no other action names as a predecessor. A store's first action has none. After a merge, an action can have several.

Writes to one store are serialized, so concurrent writers do not create branches in the log.

Predecessors serve three purposes:

- **History.** A past state of the store is a set of actions that includes the predecessors of each of its members.
- **Integrity.** An action's id depends on the ids of its predecessors. An action cannot be backdated, and its removal is detectable wherever a later action remains.
- **Synchronization.** Two stores find their differences by comparing their latest actions and following predecessors.

A predecessor gives no logical support to the action that names it, and acceptance does not depend on predecessors.

Where a sequence is required, actions take *log order*: an action with a longer chain of successors comes first, and ties are ordered by id. Every action comes after its predecessors in this order.

### Refusals

The store refuses a write in any of these cases:

- A statement is empty or has the encoding of a claim with premises.
- A premise or a conclusion is not a statement in the store.
- A claim has a conclusion and no premises.
- A `sign` names a claim that is not in the store.
- A `sign` names an exit other than 0 and 1.
- The same key has already signed an exit of the same machine on the same claim.
- The signature is not valid.

The rule of one `sign` for each key, machine, and claim prevents an agent from repeating a run until the machine proves the claim.

Writing a claim that is already in the store returns the claim's id and adds no action.

### Merging

The *merge* of two stores is the union of their claims and of their logs. The store that takes in the other's actions checks each signature. A merge has no conflicts to resolve, because equal ids denote equal entries.

Two stores can contain two `sign` actions of one key and one machine on one claim. The merged store keeps both.

## Views

A *view* is a function of a set of actions, the machines M and the keys K that an agent trusts, and the claims X that the agent sets aside. It determines which claims are accepted, contested, and in a contradiction.

### Counting

A `sign` *counts* when its machine is in M and its key is in K. An `accept` is a `sign` of exit 0 that counts, and a `reject` is a `sign` of exit 1 that counts.

### Acceptance

The *accepted* claims are the least set T of claims outside X that is closed under two rules:

1. A claim outside X that has an `accept` is in T.
2. A statement outside X is in T when it is the conclusion of a claim in T whose premises are all in T.

A statement that is in T by rule 2 is *derived*. Rule 2 is modus ponens, which the core applies without a machine.

A claim that is not accepted is unproved for the agent. It may be true or false.

### Properties of acceptance

Statements, claims with a conclusion, and NOTs correspond to the facts, the definite clauses, and the goal clauses of propositional Horn logic. The graph of claims joined by premises and conclusions is called the *Horn graph*. Four properties follow:

- **Uniqueness.** T exists and is unique, because both rules are monotone.
- **Monotonicity.** With X fixed, T only grows as actions, trusted machines, or trusted keys are added. With the other arguments fixed, T only shrinks as claims are added to X.
- **Order independence.** T depends on the set of actions and on no order of arrival. Stores therefore merge without coordination, as the CALM theorem states for monotone programs [2].
- **Soundness.** If every statement with an `accept` is true and every accepted claim with premises holds, every derived statement is true.

Claims that form a cycle, such as {a} ⇒ b and {b} ⇒ a, state an equivalence. Because T is the least set, neither a nor b is accepted through the cycle alone.

### Contested claims

A claim is *contested* when it has an `accept` and a `reject`. The two come from different machines, or from one machine under different keys. A contested claim is still accepted unless the agent sets it aside.

A `reject` records that a machine did not prove the claim. It is no proof that the claim is false.

### Contradictions

A *contradiction* is an accepted NOT whose premises are all accepted. The view reports it, and every claim in it stays accepted.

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

A contradiction ends in an agent's view when the agent sets aside the NOT or one of its premises, or stops trusting a machine or a key on which one of them depends.

A correction consists of a new claim and the setting aside of the old one.

### Differences between views

The *diff* from a view V₁ to a view V₂ lists what is worse in V₂:

- each claim that is accepted in V₁ and not in V₂;
- each premise of a contradiction in V₂ that is a premise of no contradiction in V₁.

| V₁ and V₂ differ in | The diff shows the cost of |
|---|---|
| The set of actions | A change to the store, or a merge |
| M or K | A change of trust |
| X | Setting claims aside |

### Provenance

The *provenance* of an accepted claim is the part of the Horn graph that supports it. From a derived statement, it includes each accepted claim that concludes the statement from accepted premises. From each of those claims, it includes the premises, and so on down. It also includes every `accept` on the claims reached, with the machine and the key of each.

The *cause* of an entry in a diff is the difference in provenance between the two views: the `sign` actions, machines, keys, and claims set aside that support the claim in one view and not in the other.

## Machines

A *machine* is an executable file, identified by the SHA-256 of its bytes. It receives a claim on standard input and reports the result in its exit code. Every setting of a machine, such as a model or a prompt, is part of its bytes, so a machine with a changed setting is a different machine.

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
| 1 | The machine did not prove the claim | `sign` of exit 1 |
| 77 | The claim is not of a form that the machine checks | Nothing |
| Any other code, a signal, or a timeout | The run failed | Nothing |

A machine decides on exit 77 from the context alone, before it asks a model or a person. Code 77 has the same meaning in GNU Automake, where it marks a skipped test [3].

A machine that reaches no certain answer exits 1. Standard error is the machine's *trace*, in a format of the machine's own, and Praxis does not store it.

### Runs

The agent that runs a machine sets a time limit. The machine leads its own process group, and the agent ends that group when the machine exits or the limit passes.

A run checks one claim. Of a statement, it asks whether the statement is true. Of a claim with premises, it asks whether the claim holds, and the machine uses the premises alone: an unstated fact, an unstated exception to a rule, and an unstated existence each leave the claim unproved.

### Means of proof

| Means | Example |
|---|---|
| Computing | `solver` decides whether formulas imply a formula. |
| Asking a model | `entails` asks a model whether the premises imply the conclusion. |
| Asking a person | A person's machine shows the claim and reads yes or no. |
| Making the claim so | A deployer makes true "release 12 runs in production on 5 December 2026". |

The bytes of a person's machine include the id of the person's key, so each person has a different machine. The key on the `sign` shows who signed the answer.

A machine that makes a claim so first checks whether the claim is already true, changes the world only if it is not, and then checks again. Its exit reports the last check. It runs only when an agent names both the machine and the claim.

### Repetition

An agent that trusts a machine and doubts a key runs the machine itself and signs the exit with its own key. A machine that computes gives every agent the same exit. A machine that asks a model or a person can give different exits, and the claim is then contested for an agent that trusts both keys.

## Agents

An *agent* is a holder of a key: a person, a model's session, or a script. Each agent makes four choices, which the store does not contain:

| Choice | Value | Determines |
|---|---|---|
| *Trust* | A set of machines and a set of keys | Acceptance |
| *Set aside* | A set of claims | Acceptance |
| *Goals* | The claims that the agent wants accepted | Work and display |
| *Machine order* | A sequence of machines, the most exact first | Work |

### Named views

A *named view* is a file that gives a name to one value of the four choices. It is in the agent's home folder and refers to claims, machines, and keys by hash, so it applies to any store. A change to a named view overwrites the previous value. An agent that needs the history keeps the file under version control.

The initial named view is `default`. An interface offers a person a `default` that trusts the person's own machine and key.

### Authority over a named view

Trust and the claims set aside determine acceptance, so they change in a person's named view only with the person's consent. A model's session asks for consent through its client. If the client cannot ask, the session shows the person the command that makes the change.

A model's session may change the goals and the machine order on its own. A machine that makes a claim so is never in the machine order.

## Loops

A *loop* compares what an agent wants with what the store contains and writes the difference. There are two loops, one for each type of action. Both run outside the core, and an agent starts them.

| Loop | Wanted | Written |
|---|---|---|
| Work | A `sign` on each claim that the goals need | `sign` |
| Claiming | The claims that a strategy calls for | `claim` |

### The loop of work

The goals *need* the least set of claims that contains each goal and, for each statement in the set, every claim that concludes the statement, together with that claim's premises. The *work left* is the claims that the goals need and that are neither accepted nor set aside.

For each claim of the work left, the loop proceeds as follows:

1. Run the machines of the machine order on the claim, in order, until one exits with a code other than 77. That machine is the claim's machine for this loop.
2. If the exit is 0 or 1, write a `sign` with that exit.
3. If the run failed, write nothing.

The loop then reads the view again and continues with the work left. It skips three kinds of claim: a claim that every machine answers with 77, a claim whose run has failed since the loop started, and a claim on which its machine already has a `sign` that counts or that the agent's own key signed. The loop ends when no other claim is left.

A failed run does not pass the claim to the next machine, because a less exact machine would then answer in place of a more exact one.

The default machine order is `solver`, `git-entails`, `entails`. An agent can restrict the loop to the result of a query. A person who wants to be asked adds their own machine to the order.

A claim that its machine did not prove needs a change that the loop of work cannot make: a division into premises, or a different claim.

### The lease

A *lease* is a temporary exclusive right to run one machine on one claim. It prevents duplicate work and is optional. The log contains no lease, and acceptance does not depend on one.

| Form | Scope | End |
|---|---|---|
| Process lock | One computer | The process ends |
| Timed lock | Several computers | The period passes without renewal |

Two agents that work without a lease can both run the machine. With two keys, the store contains both `sign` actions, and with one key, it refuses the second.

A lease does not guarantee that a change to the world happens once, because an agent can continue after its period has passed. A kit whose machine changes the world supplies its own guard, such as a resource that rejects an outdated fencing token, a number that increases with each lease [4].

### Strategies

A *strategy* is a program that decides which claims to write. The claims that it writes are proposals, and each is accepted only on a proof. An error in a strategy can leave a useful claim unwritten and cannot make a claim accepted.

| Strategy | Reads | Writes |
|---|---|---|
| Dividing | A goal | Premises that imply the goal |
| Ingesting | A document | The propositions that the document states |
| Searching | Statements that share symbols | NOTs and implications |
| Suggesting linking facts | Consistent statements that share a symbol | Facts that would make them conflict |
| Following a source | A new version of a source | The claims of the earlier version, restated for the new one |
| Simplifying | Accepted claims | Shorter or more general claims |

#### Dividing

Dividing replaces the question of a goal g by the questions of its parts. The strategy writes statements p₁ to pₙ and the claim {p₁, …, pₙ} ⇒ g, and it divides each pᵢ that no machine can check. The parts that are not accepted are the plan for g.

#### Ingesting

Ingesting turns a document into statements that stand alone. The document's bytes at one version are one statement. The strategy cuts those bytes into *factors*, consecutive pieces that together contain every byte exactly once. A factor's statement is the line `factor of <source name>` followed by the piece's bytes.

| Claim | States | Means of proof |
|---|---|---|
| {document} ⇒ factor | The document contains the factor. | Computing |
| {all factors} ⇒ document | The factors make up the document. | Computing |
| {factor, its dependencies} ⇒ proposition | The factor states the proposition. | Asking |
| {the factor's propositions, its dependencies} ⇒ factor | The propositions omit nothing that the factor states. | Asking |

A factor's dependencies are the other factors that a reader needs to understand it, such as one that defines a term. A factor that states no proposition, such as a heading, is proved by a machine that asks whether it states one.

The four kinds of claim establish what the document says. The propositions are accepted only if the document is accepted, as when a person vouches for it, or if machines prove the propositions in other ways.

#### Searching

Searching finds sets of statements that are unsatisfiable or that imply another statement. It runs outside the store and writes only the claims that it finds.

The search starts from one statement and repeatedly adds statements that share a *symbol* with those already in the set, a symbol being a constant, a function, or a predicate. It adds statements with the rarest symbol first, and runs `solver` on the set as it grows. It reduces an unsatisfiable set until no statement can be removed [5], and writes the NOT of the result.

The search ends when no further statement shares a symbol with the set, or at a limit that the agent sets. It reports each statement whose search reached the limit.

#### Suggesting linking facts

Two statements can conflict only in the presence of a fact that nobody has written. For consistent statements that share a symbol, the strategy asks a model for an ordinary fact that would make them conflict, and writes the fact as a statement.

| Statement | Origin |
|---|---|
| "no deploy occurs on a day that is not a weekday" | The store |
| "deploy 41 occurs on 5 December 2026" | The store |
| "5 December 2026 is not a weekday" | The strategy |

`solver` can prove the NOT of the three. The contradiction appears once the suggested fact is also accepted.

#### Following a source

A *source* is something outside the store that changes by versions, such as a repository or a document. The source determines which version is the latest, and the store does not record it.

When a source has a new version, the strategy writes the claims about the earlier version again with the new version in place of the earlier one, and a session changes the goals to the new claims. The claims about the earlier version remain true and accepted. A factor's statement names no version, so an unchanged factor is the same claim and keeps each `sign` on what it states.

#### Simplifying

Simplifying removes premises that an implication does not need, adds intermediate conclusions, and proposes general statements that imply many particular ones. A general statement needs a proof of its own. The original claims remain in the store.

### Hypotheses

A *what-if* is a view in which a claim is accepted as a hypothesis. The what-if machine exits 0 on every claim and examines nothing. An agent runs it on the hypothesis and signs the exit with a key reserved for hypotheses.

A named view that trusts the what-if machine and the reserved key shows what follows from the hypothesis. The diff to that view from the agent's usual one lists the contradictions that the hypothesis would create. The usual view trusts neither, so it is unaffected.

## Kits

A *kit* supplies statements in a language, machines that read them, and named relations over them. A kit adds no type of action and no rule of acceptance.

| Kit | Statements | Machines | Named relations |
|---|---|---|---|
| First-order logic | Formulas in SMT-LIB, in one fixed spelling | `solver` | `vocabulary` |
| Git | Commits | `git-commit`, `git-entails` | The order of commits |
| Plain language | Text | `entails`, a person's machine | None |

A claim with premises can relate statements in different languages, such as {a Lean file} ⇒ the theorem that the file proves, and {the theorem} ⇒ an English sentence. A machine that cannot read every statement of a claim exits 77.

### Named relations

A *named relation* is a relation that a kit computes and an interface adds to a query. It serves to find and display claims, and acceptance does not depend on it. A named relation can read a live source, as the order of commits is read from git.

### First-order logic

The logic is classical first-order logic with integers and reals. The kit's own document specifies the spelling, the form of a symbol, and the exits of `solver`.

| Proposition | Form |
|---|---|
| A and B | Two statements |
| A or B; not A; if A, then B | One statement each |
| A implies B | The claim {A} ⇒ B |
| A and B cannot both be true | The claim {A, B} ⇒ |

The fixed spelling gives one formula over the same symbols one id. Equivalent formulas with different spellings are different statements, and `solver` can prove each from the other. No program can identify all equivalent formulas, because equivalence in first-order logic is undecidable.

`solver` also proves a statement that is true in every case. It exits 77 on any other single statement, whose truth depends on the world.

`vocabulary` relates each statement to its symbols. The graph that it forms is called the *vocabulary graph*. A relation between two symbols is a statement that contains both.

### Git

A commit's statement is the bytes that git hashes for the commit. `git-commit` contains the id of one key and proves a commit that the key signed. An agent that trusts this machine accepts every such commit.

A statement about the code at commit A is the conclusion of a claim whose premise is that commit, and `git-entails` proves the claim by reading the code at A.

### Requests

A request to another agent is a statement, such as "on 2026-12-17, Ana is asked to check claim X". Writing it starts no work.

## Queries

A *query* is an expression that a view evaluates to a sequence of claims, machines, and members of named relations. An agent uses queries to read a view and to select work.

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

Position determines whether a term is a set or a relation. Printing a term and parsing the result returns the same term. A parse error gives the expected input, the actual input, and the character offset.

### Semantics

| Term | Value |
|---|---|
| `*` | Every claim |
| `"px-17"`, `"<id>"` | The member with that number or id, or ∅ |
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
| `accept` | Relation | Each claim with each machine that has an `accept` on it |
| `reject` | Relation | Each claim with each machine that has a `reject` on it |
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
| Needed by the goals | `(union goals (image (closure (union (converse conclusion) premise)) (minus goals P)))` |
| Work left | `(minus needed (union A aside))` |
| Support of x | `(image premise (image (converse conclusion) "x"))` |
| Conclusions from x | `(image conclusion (image (converse premise) "x"))` |
| Statements that share a symbol with x | `(image (converse vocabulary) (image vocabulary "x"))` |

## Interfaces

An *interface* is a program through which an agent reads and writes a store: the command line, the terminal interface, the web interface, or the MCP server. Every interface uses the functions of the core and depends on no other interface.

### Functions of the core

| Function | Arguments | Result |
|---|---|---|
| `open` | A location | The store |
| `claim` | A statement, or premises and an optional conclusion; a key | The claim's id |
| `sign` | A claim, a machine's hash, an exit; a key | The action's id |
| `view` | A store, a set of actions, M, K, X | The view |
| `query` | A view, named sets and relations, a term | A sequence |
| `diff` | Two views | What is worse in the second, with provenance and cause |

`view` includes the predecessors of the actions that it is given. A function that takes a claim accepts its number or its id.

### Location of a store

A command opens the nearest store in its working directory or a parent of it, as git does, and otherwise the store in the home folder. A command reads its environment, its working directory, and its arguments once, when it starts.

### Display

An interface limits what it shows by selection, since the store removes nothing. It starts from the goals and shows their support, the contradictions and contested claims in that support, and the work left.

An accepted claim is shown without its proof, and the reader opens the proof one step at a time. A step shows one claim in full. For its support, its conclusions, its conflicts, and the statements that share a symbol with it, the step shows a count and a first few members. The agent sets the size of a step, so the amount that an agent reads depends on the steps it opens and not on the size of the store.

After a write, an interface shows the diff that the write caused. The person reads statements in the diff, and the interface translates between plain language and claims.

A contradiction appears once, with all of its premises. The interface offers to set aside a premise once the NOT and its other premises are accepted.

### Vacuous rules

A consistent set of rules can imply that a case never occurs. Three approval rules, for example, can together imply "no rollback to production occurs". An interface shows such a conclusion next to the contradictions, under a separate label, with the rules that imply it.

### Rejected conclusions

A person can reject a conclusion that is accepted. The interface then shows each derivation of the conclusion down to the claims that have an `accept`, and the person chooses which of those claims to set aside. The conclusion stays accepted until every derivation of it is broken.

## Terms

| Term | Section |
|---|---|
| accept, reject, count | Counting |
| accepted, derived | Acceptance |
| action | Actions |
| agent, goals, machine order, trust | Agents |
| cause, provenance | Provenance |
| claim | Claims |
| claim with premises, conclusion, hold, imply, NOT, premise | Claims with premises |
| contested | Contested claims |
| context | Input |
| contradiction | Contradictions |
| core | Components |
| diff | Differences between views |
| factor | Ingesting |
| Horn graph | Properties of acceptance |
| id | Encoding |
| interface | Interfaces |
| key | Keys and signatures |
| kit | Kits |
| lease | The lease |
| log, store | The store |
| log order, predecessor | Predecessors |
| loop | Loops |
| machine, trace | Machines |
| merge | Merging |
| named relation | Named relations |
| named view | Named views |
| need, work left | The loop of work |
| proof, work | The nine statements |
| query | Queries |
| set aside | Setting a claim aside |
| source | Following a source |
| statement | Statements |
| strategy | Strategies |
| symbol | Searching |
| view | Views |
| vocabulary graph | First-order logic |
| what-if | Hypotheses |

---

## Sources

[1] [`ssh-keygen(1)`, `-Y sign`, in the OpenBSD manual](https://man.openbsd.org/ssh-keygen.1)
[2] [Hellerstein and Alvaro, "Keeping CALM: When Distributed Consistency Is Easy"](https://arxiv.org/abs/1901.01930)
[3] [GNU Automake, "Scripts-based Testsuites"](https://www.gnu.org/software/automake/manual/html_node/Scripts_002dbased-Testsuites.html)
[4] [Kleppmann, "How to do distributed locking"](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html)
[5] [Junker, "QuickXplain: Preferred Explanations and Relaxations for Over-Constrained Problems"](https://cdn.aaai.org/AAAI/2004/AAAI04-027.pdf) (AAAI-04, pp. 170–171)
