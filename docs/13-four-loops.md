# The four loops

An agent changes a store in four loops: claiming, revising, assigning, and work. Each loop compares what the agent wants of one relation of the store with what the store contains, and writes the difference as actions of one type. SPEC calls that form reconciliation. What an agent wants of a relation is a strategy. Praxis contains no strategy and starts no loop: each agent chooses its own strategies and runs its own loops. [SPEC's section on reconciliation](../SPEC.md#reconciliation-the-four-loops) states the design.

A relation is a set of pairs that a view reads from the log. The relation `premise`, for example, relates each claim with premises to each of its premises, and the relation `assignment` relates each claim to each machine assigned to it.

```mermaid
flowchart LR
  accTitle: The four loops, each reading one relation of the store and writing one type of action
  S[("the store")]
  C[/"the loop of claiming"/]
  R[/"the loop of revising"/]
  A[/"the loop of assigning"/]
  W[/"the loop of work"/]
  S -->|"premise, conclusion"| C
  C -->|"claim"| S
  S -->|"revises"| R
  R -->|"revise"| S
  S -->|"assignment"| A
  A -->|"assign, withdraw"| S
  S -->|"accept, reject"| W
  W -->|"sign"| S
```

Each parallelogram is a loop, which runs outside the graph. An arrow out of the store names the relation that the loop reads, and an arrow into the store names the type of action that the loop writes. The diagram is drawn by hand.

| Loop | Relation | Writes |
|---|---|---|
| Claiming | `premise`, `conclusion` | `claim` |
| Revising | `revises` | `revise` |
| Assigning | `assignment` | `assign`, for what is wanted and missing; `withdraw`, for what is there and no longer wanted |
| Work | `accept`, `reject` | `sign` |

Each row is one loop: the relation that the loop reads in a view, and the type of action that the loop writes. Assigning is the one loop with two types of action, because an `assign` adds a pair to the relation `assignment` and a `withdraw` removes one.

## One form

The loop of assigning shows the form. An agent wants `entails` assigned to px-1 and to px-2. The store's assignments are `entails` on px-1 and `entails` on px-3. The loop compares the two sets:

| Assignment | The agent wants it | The store contains it | The loop writes |
|---|---|---|---|
| `entails` on px-1 | Yes | Yes | Nothing |
| `entails` on px-2 | Yes | No | An `assign` |
| `entails` on px-3 | No | Yes | A `withdraw` |

The other three loops have the same form. The loop of claiming writes each claim that its strategy wants and the store lacks, and the loop of revising writes each revision that its strategy wants and the store lacks. The loop of work writes a `sign` for each unsigned assignment, after a run of the assignment's machine.

None of the loops calls another, and one waits on another only because it reads what the other wrote, as work waits for an assignment. So an agent may run one loop, all four, or a loop that reads what another agent's loop wrote: a person who writes claims and assigns machines and a script that runs `praxis work` each run their own loops on one store.

## Strategies

A strategy is what an agent wants of a relation: a function from the store's relations to what a loop writes. A strategy is named by its loop, as in "a strategy for claiming". An agent runs a strategy outside the core, and the core contains none. A strategy that needs no model is a program that reads with `query` and writes its loop's type of action. Writing a claim that the store already contains returns the claim's id and adds nothing, so a strategy for claiming can write every claim that it wants each time it runs, and two strategies for claiming can run on one store.

SPEC names these strategies for each loop:

- Claiming: a level; dividing a claim into premises; pairing a new claim with the store; ingesting a source; and propagation, which writes each propagated revision.
- Revising: propagation, which writes the `revise` in which each propagated revision revises the claim that names the revised claim; and tracking a source, which writes each later version of the source as a revision.
- Assigning: the agent's own choice of which machine to assign to which claim.
- Work: the agent's query, which selects the unsigned assignments that the agent works.

Propagation is one strategy in two loops, claiming and revising, and the two loops have only the store in common: the program `propagate-claim` writes the propagated revisions, and the program `propagate-revise` writes their `revise` actions. [Revisions](08-revisions.md#the-work-a-revision-starts) states its properties, and [Levels and strategies](15-levels-and-strategies.md) describes the level and how an agent chooses among strategies for claiming.

A wrong or incomplete strategy can leave a claim unwritten or not accepted, and it never makes a claim accepted: a claim is accepted only when a machine that the agent trusts proves it under a key that the agent trusts, or when it is derived.

## What comes from outside the store

Two kinds of data come from outside a store: a statement's bytes, in a `claim`, and a machine's exit, in a `sign`. Everything else that an agent writes is a function of what the store contains.

A `sign` counts for an agent because of the machine that the `sign` names and the key that signed it, so a machine is specified in full: its bytes, the context that it reads, and its exit codes. Where a statement came from changes nothing in any view, so a statement can come from anywhere: a person, a document, or a model's session.

## The loop of claiming

There is one type of claim, and a claim comes to be in one of two ways:

| Way | What is written | Its bytes come from |
|---|---|---|
| A statement arrives | A claim with no premises | Outside the store, by any route |
| A claim with premises is made | A claim with premises | The store: its lines are the ids of claims already there, so a program can make it |

Before either way, the store has three claims with statements, a, b, and g, and one claim with premises, ({a, b}, g):

```text
a ──┐
    ├──► ({a, b}, g) ──► g
b ──┘
```

Each letter is a claim with a statement, and each pair in parentheses is a claim with premises, written as its premises and its conclusion, as SPEC draws them.

A statement arrives. One claim is added, and it names no claim. Its bytes are words from outside the store:

```text
a ──┐
    ├──► ({a, b}, g) ──► g
b ──┘

c
```

A claim with premises is made. No statement is added. One claim is added between claims that are already there, here ({c}, g). Its bytes are lines of ids, so a program can compute them from the store's claims:

```text
a ──┐
    ├──► ({a, b}, g) ──┐
b ──┘                  ├──► g
                       │
c ──► ({c}, g) ────────┘
```

Both ways are the one action `claim`, and a `revise` is no part of claiming. Everything else an agent does in this loop is made of the two:

| Composition | Made of |
|---|---|
| Pairing c with d | Three claims with premises are made: ({d}, c), ({c}, d), and ({c, d}, none) |
| Dividing g | A statement arrives for each premise, and then ({p₁ … pₖ}, g) is made |
| Ingesting a source | The source's bytes arrive, the source is divided into its propositions, and each proposition is paired |
| A merge | The other store's claims arrive, and each of its statements is paired |

Pairing c with g makes three claims with premises, each by the second way:

```text
c ──► ({c}, g) ──► g          c gives g

g ──► ({g}, c) ──► c          g gives c

c ──┐
    ├──► ({c, g}, none)       c and g are not both true
g ──┘
```

Pairing c with the whole store pairs c with each of a, b, and g, which makes nine claims with premises. All nine are written, and none is accepted yet. The claims among them that a machine proves connect c to the rest of the graph:

```text
          ┌──► ({c}, a) ──► a
          ├──► ({c}, b) ──► b
          ├──► ({c}, g) ──► g
c ────────┤
          ├──► ({c, a}, none) ◄── a
          ├──► ({c, b}, none) ◄── b
          └──► ({c, g}, none) ◄── g

a ──► ({a}, c) ──┐
b ──► ({b}, c) ──┼──► c
g ──► ({g}, c) ──┘
```

[Where a new claim joins](14-joining.md) gives the commands for one pair, and [Levels and strategies](15-levels-and-strategies.md) describes level 2, at which every pair of claims in the store is paired.

An agent's writing accepts nothing: a claim that it writes is accepted only when a machine assigned to it proves it. So a person, a model's session, and a script write alike, and a wrong proposal is a claim that stays not accepted.

## The loop of revising

The loop of revising reads the relation `revises` and writes `revise` actions. A `revise` names a revision and each claim or machine that it revises, and the core writes nothing else with it.

A revision exists because nothing in a store changes once written. A claim's id is the hash of its statement, premises, and conclusion, so a change to any of them makes a new claim with a new id, and every claim that named the earlier id still names it. A `revise` records that the new claim succeeds the earlier one. The earlier claim keeps every `sign` it had, so an `accept` of a claim about commit A stays true of commit A. [Revisions](08-revisions.md) gives the commands, and tells a revised claim from a current one.

### Propagation

When c2 revises c, each claim that names c still names c, as a premise or as its conclusion:

```text
c ───── revised by ────► c2

a ──► ({a}, c) ──► c          ({a}, c) names c as its conclusion
c ──► ({c}, d) ──► d          ({c}, d) names c as a premise
```

So d, derived through c, is no longer derived. Propagation gives each claim that names c a revision of its own, the same claim with c2 in c's place, called a propagated revision:

```text
a ──► ({a}, c2) ──► c2        revises ({a}, c)
c2 ──► ({c2}, d) ──► d        revises ({c}, d)
```

Propagation is one strategy that writes in two loops, and the two loops have only the store in common:

| Loop | What propagation writes | Program |
|---|---|---|
| Claiming | The propagated revision, such as ({c2}, d), with a `claim` | `propagate-claim` |
| Revising | The `revise` in which ({c2}, d) revises ({c}, d) | `propagate-revise` |

By that `revise`, every assignment of ({c}, d) applies to ({c2}, d), which has no `sign` yet, so each of its machines has work to do: the loop of work runs them, and d is derived again once a machine proves ({c2}, d). A propagated revision is a revision, so it propagates in turn on the next run of the two programs.

| Case | What propagation does |
|---|---|
| No agent runs it | d reads not accepted until a propagated revision is proved, so a strategy that has not run leaves work to do and never an `accept` that is false |
| Several premises of one claim are revised | Every such name is replaced together, so the result is the same in any order |
| The revision is not accepted yet | Propagation reads the `revise` actions, not which claims are revised, so a candidate's propagated revisions exist before the candidate is accepted |
| A NOT revises one of its own premises | Nothing can stand in that premise's place, so that revision does not propagate |

Run `propagate-claim`, then `propagate-revise`, and run the two again until `propagate-claim` prints nothing. [The command line](21-command-line.md#propagate-claim-and-propagate-revise) gives their options.

### Other strategies for revising

| Strategy | The `revise` that it writes |
|---|---|
| Tracking a source | The source's later version revises its earlier one. Git's hook writes the commit at the branch's new tip as a revision of the commit at its earlier tip, as [Git](11-git.md) describes |
| A correction | A claim with the right statement revises the wrong one |
| Giving up a claim | An accepted NOT revises one of its premises, which ends the contradiction |

Giving up a claim is the one revision whose revision is a NOT:

```text
before      a ──┐
                ├──► ({a, b}, none)      accepted, with a and b accepted: a contradiction
            b ──┘

writes      a revise: ({a, b}, none) revises a

after       a is revised and no longer current; b is accepted; the contradiction has ended
```

[Giving up a claim](18-giving-up-a-claim.md) gives each way to give up a claim.

## The loop of assigning

The loop of assigning reads the relation `assignment` and writes two types of action: an `assign` for each assignment that the agent wants and the store lacks, and a `withdraw` for each assignment that the store contains and the agent no longer wants. [One form](#one-form) works the comparison through.

An `assign` and a `sign` both name a claim and a machine, and they record different things:

| | `assign` | `sign` |
|---|---|---|
| Written | Before a run | After a run |
| States | That the machine is to run on the claim | The run's exit, 0 or 1 |
| Read by accepted | No | Yes: an `accept` is the one source of a proof |
| Ended by | A `withdraw` that names it | Nothing: every `sign` stands |

Every `sign` is under an assignment, because an assignment is the one way that a run is asked for. To run a machine once on a claim, an agent writes the `assign` and then does the work.

### An assignment and a revision

An assignment applies to its claim and to each revision of the claim, and to its machine and to each revision of the machine that the agent trusts. So no assignment needs a new `assign` when a claim or a machine is revised:

```mermaid
flowchart LR
  accTitle: An assignment of entails to px-4 applies to px-9, which revises px-4
  px4["px-4"]:::revised
  px9["px-9"]:::notaccepted
  entails[["entails"]]
  px4 -.->|revised by| px9
  px4 ---|proved| entails
  px9 ---|unsigned| entails
  classDef revised fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

One `assign` gave `entails` to px-4, and `entails` proved px-4. px-9 revises px-4, so the same assignment applies to px-9, which has no `sign` from `entails` yet: the assignment is unsigned, and the loop of work runs `entails` on px-9. The diagram is drawn by hand.

The same rule gives the reason for `withdraw`. An assignment keeps applying to every later revision, so an agent that moves a claim's work from one machine to another writes an `assign` of the new machine and a `withdraw` of the old one's `assign`; without the `withdraw`, the old machine runs on every later revision too.

### What shrinks

The assignments are one of two things in a view that shrink as actions are added; the current claims, from which a `revise` takes a claim, are the other. Truth reads neither, so accepted stays monotone. A `withdraw` removes only the `assign` actions that it names, so an `assign` written in another store at the same time survives a merge of the two stores.

### Which machine

Which machine an agent assigns to which claim is the agent's own choice, and Praxis contains no rule for it. A wrong choice accepts nothing in the view of an agent that does not trust the machine, and a machine that does not prove a claim leaves the claim not accepted.

| Claim | A machine that an agent commonly assigns |
|---|---|
| A claim with premises, or a NOT | A machine that reads the premises and the conclusion, such as `entails` or `solver` |
| A statement that a program can check | A test, a script, or a query |
| A statement that only a person can check | That person's own machine, which asks the person at the terminal |
| A commit | The machine of the key that signed it, as [Git](11-git.md) describes |

[Machines](05-machines.md) gives the commands, and what a change of machine does to the claims that the earlier machine proved.

## The loop of work

The loop of work reads the assignments and the `sign` actions, and writes a `sign` for each assignment that it works. Its strategy is the agent's query, which selects the assignments that the agent works, and `praxis work` runs one pass of it, as [Doing the work](07-working.md) describes.

An assignment is ready when it is unsigned, its claim is current, and every premise of its claim is accepted. Ready is a query of the log, like accepted, and no queue holds it. So the machines run first on the claims with no premises, and on each claim with premises once its premises are accepted:

```text
a, b             ready at once: no premises
({a, b}, g)      ready once a and b are accepted
({a, b}, none)   ready once a and b are accepted, the moment a contradiction could arise
```

An agent may run a machine early, and its `accept` stands and waits until the premises are accepted, since no view depends on the order of the `sign` actions.

A run writes no action of its own: the `sign` records the run's exit, under the key of the agent that answers for it. A run that ends with an exit other than 0 or 1 leaves no `sign`, so its assignment stays unsigned. An action written when a run starts would stay with no end for each such run, and the log would then contain a queue.

### Two agents on one assignment

Two agents may work the same assignment, and the log reads their `sign` actions by key:

| The two agents | The log |
|---|---|
| Sign with one key | Writes the first `sign` and refuses the second |
| Sign with two keys | Writes both, and where the exits differ, the claim is contested |

A second run under a second key is a check that does not rest on believing the first agent, and a contested claim shows where two runs differ. A lease, a lock on one claim and one machine, keeps two agents from paying for the same work twice:

| Form | The agents | The lease ends |
|---|---|---|
| A lock held by the agent's process and the run that it starts | On the store's host | When both have ended, as the kernel sees |
| A lock held for a period | On hosts that share the store | When the period passes with no renewal |

The log never checks a lease, and accepted reads none: the lease serves planning only. [The fields Praxis draws on](26-fields.md#distributed-systems) gives the results from distributed systems that the lease uses.

## When a loop runs

The core starts no loop. Each agent decides when to run a loop and how much of it to run.
