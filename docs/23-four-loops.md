# Reconciliation: the four loops

An agent changes a store in four loops: claiming, revising, assigning, and work. Each loop compares what the agent wants of one relation of the store with what the store contains, and writes the difference as actions of one type. SPEC calls that form reconciliation. What an agent wants of a relation is a strategy. Praxis contains no strategy and starts no loop: each agent chooses its own strategies and runs its own loops. [SPEC's section of the same name](../SPEC.md#reconciliation-the-four-loops) states the design.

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

Each row is one loop: the relation that the loop keeps, read in a view, and the action that the loop writes. Assigning is the one loop with two actions, since `withdraw` is the other direction of the same relation.

## One form

The loop of assigning shows the form. An agent wants `entails` assigned to px-1 and to px-2. The store's assignments are `entails` on px-1 and `entails` on px-3. The loop compares the two sets:

| Assignment | The agent wants it | The store contains it | The loop writes |
|---|---|---|---|
| `entails` on px-1 | Yes | Yes | Nothing |
| `entails` on px-2 | Yes | No | An `assign` |
| `entails` on px-3 | No | Yes | A `withdraw` |

The other three loops have the same form. The loop of claiming writes each claim that its strategy wants and the store lacks, and the loop of revising writes each revision that its strategy wants and the store lacks. The loop of work writes a `sign` for each unsigned assignment, after a run of the assignment's machine.

None of the loops calls another, and one waits on another only because it reads what the other wrote, as work waits for an assignment. So an agent may run one loop, all four, or a loop that another agent's loop feeds: a person who writes claims and assigns machines, and a script that runs `praxis work`, each keep their own loops on one store.

## Strategies

A strategy is what an agent wants of a relation: a function from the store's relations to what a loop writes. A strategy is said with its loop, as a strategy for claiming is. It runs outside the core, and the core contains none. A strategy that needs no model is a program that reads with `query` and writes its loop's action. A claim already in the store gives its id and writes nothing, so a strategy for claiming writes every claim that it wants each time, and two strategies for claiming run on one store.

SPEC names these strategies for each loop:

- Claiming: a level; dividing a claim into premises; pairing a new claim with the store; ingesting a source; and propagation, which writes each propagated revision.
- Revising: propagation, which writes the `revise` in which each propagated revision revises the claim that named the revised claim; and following a source, which writes each later version of the source as a revision.
- Assigning: the agent's own choice of which machine to assign to which claim.
- Work: the agent's query, which selects the unsigned assignments that the agent works.

Propagation is one strategy for two loops, claiming and revising, and its two halves share only the store. [Revisions](09-revisions.md#the-work-a-revision-starts) states its properties, and [Levels and strategies](24-levels-and-strategies.md) gives the level and the choices of an agent among strategies for claiming.

A strategy that misses leaves a claim unwritten or not accepted, and never an accept: a claim is accepted only when a machine that the agent trusts proves it under a key the agent trusts, or when it follows.

## What comes from outside the store

The world enters a store at two points: a statement's bytes, in a `claim`, and an exit, in a `sign`. Everything else that is written is a function of what the store contains.

An agent believes a `sign` by the machine that the `sign` names, so a machine is specified: its bytes, its context, and its exit codes. No agent believes a statement for where it came from, so a statement arrives by any route: from a person, a source, or a model's session.

## The loop of claiming

There is one type of claim, and a claim comes to be in one of two ways:

| Way | What is written | Its bytes come from |
|---|---|---|
| A statement arrives | A claim with no premises | Outside the store, by any route |
| A claim with premises is made | A claim with premises | The store: its lines are the ids of claims already there, so a program can make it |

The store before has three claims with statements, a, b, and g, and one claim with premises, ({a, b}, g):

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

A claim with premises is made. No statement is added. One claim is added between claims that are already there, here ({c}, g). Its bytes are lines of ids, so they follow from the store's claims:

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

Pairing c with g is the second way three times:

```text
c ──► ({c}, g) ──► g          c gives g

g ──► ({g}, c) ──► c          g gives c

c ──┐
    ├──► ({c, g}, none)       c and g are not both true
g ──┘
```

Pairing c with the whole store is that for each of a, b, and g: nine claims with premises around the one new claim. All nine are written and none is accepted. Those that a machine proves are how c joins the graph:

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

[Where a new claim joins](08-joining.md) gives the commands for one pair, and [Levels and strategies](24-levels-and-strategies.md) gives pairing kept for every pair of the store, which is level 2.

An agent's writing accepts nothing: a claim that it writes is accepted only when a machine assigned to it proves it. So a person, a model's session, and a script write alike, and a wrong proposal is a claim that stays not accepted.

## The loop of revising

A `revise` writes one action, which names a revision and each claim or machine that it revises. The core writes nothing else. A strategy for revising writes the revisions that an agent wants: propagation writes, for each propagated revision, a `revise` in which the propagated revision revises the claim that named the revised claim, and by that `revise` every assignment of the earlier claim applies to the propagated revision. An agent that follows a source writes each later version of the source as a revision of the earlier one. [Giving up a claim](25-giving-up-a-claim.md) gives the revisions that give up a claim.

## The loop of assigning

An `assign` asks that a machine run on a claim until a `withdraw` ends it. Which machine an agent assigns to which claim is the agent's own: any machine may be assigned to any claim. The loop writes an `assign` for each assignment wanted and missing, and a `withdraw` for each assignment there and no longer wanted. Every `sign` is under an assignment, because an assignment is the one way a run is asked for, so a run wanted once is an assignment like any other. An assignment applies to each revision of its claim, so no assignment needs a new `assign` when a claim is revised. [Machines](05-machines.md#assigning-a-machine) gives the commands.

## The loop of work

The loop of work takes the unsigned assignments in the agent's query whose claims have every premise accepted, runs each machine, and signs each exit 0 or 1. Its strategy is the agent's query. `praxis work` runs one pass of it, as [Doing the work](07-working.md) describes.

The core starts no loop, and when to run one, and how much, is the agent's.
