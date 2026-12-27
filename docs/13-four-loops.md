# The two loops

An agent changes a store in two loops, and each writes `sign` actions, the one type of action in the log. The loop of claiming writes the claims that a strategy calls for, each by a `sign` of exit 0 under the strategy's key, and the loop of work runs machines on the claims that the agent's goals need, and writes each exit as a `sign` under the machine's key. Each loop compares what the agent wants with what the store contains and writes the difference. The two loops are independent: each runs outside the core, an agent starts each, neither calls the other, and they interact only through the store. [SPEC's section on loops](../SPEC.md#loops) states the design.

```mermaid
flowchart LR
  accTitle: The two loops, each reading the store and writing sign actions
  S[("the store: claims and the log")]
  N[/"the named view: trust, claims set aside, goals, assigned machines"/]
  C[/"the loop of claiming"/]
  W[/"the loop of work"/]
  M[["the assigned machines"]]
  S -->|"what is accepted"| C
  C -->|"a new claim, with a sign of exit 0"| S
  S -->|"the work left"| W
  N -->|"goals, assigned machines"| W
  W -->|"runs on a claim"| M
  M -->|"exit"| W
  W -->|"a sign of each exit"| S
```

Each parallelogram is a loop or a file outside the store's log, and the box with doubled sides is the machines. An arrow into the store names what a loop writes. The diagram is drawn by hand.

| Loop | What the agent wants | What the loop writes | Command or program |
|---|---|---|---|
| The loop of claiming | The claims that a strategy calls for | A `sign` of exit 0 on each new claim | `praxis claim`, `level`, a skill |
| The loop of work | A run of each assigned machine on each claim that the goals need and that the machine's query selects | A `sign` of each run's exit | `praxis work`, the tool `work` of `praxis mcp` |

Each loop has the form of a controller that "compares a desired state … against the observed state …, and takes actions to converge the observed and desired states", in the words that SPEC quotes from Burns and his coauthors. The loop of work proves what the loop of claiming wrote, and the loop of claiming reads what is accepted. A person who writes claims and a script that runs `praxis work` therefore each run one loop on one store, and neither waits for a message from the other.

## What comes from outside the store

Two kinds of data come from outside a store: a statement's bytes, in a claim, and an exit, in a `sign`. A claim with premises consists of the ids of claims already in the store, so a program can compute it from the store.

A `sign` counts for an agent because of the key that signed it, and a machine's key signs only the exits of the machine's runs, so a machine is specified in full: its program's bytes, the context that it reads, and its exit codes. A statement can come from anywhere: a person, a document, or a model's session. Writing it accepts it only for an agent that trusts the writer's key, and for every other agent it is accepted only on a proof.

## The loop of claiming

There is one type of claim, and a claim comes to be in one of two ways:

| Way | What is written | Its bytes come from |
|---|---|---|
| A statement arrives | A claim with no premises | Outside the store, by any route |
| A claim with premises is made | A claim with premises | The store: its encoding is the ids of claims already there, so a program can make it |

Before either way, the store has three claims with statements, a, b, and g, and one claim with premises, ({a, b}, g):

```text
a ──┐
    ├──► ({a, b}, g) ──► g
b ──┘
```

Each letter is a claim with a statement, and each pair in parentheses is a claim with premises, written as its premises and its conclusion.

A statement arrives. One claim is added, and it names no claim. Its bytes are words from outside the store:

```text
a ──┐
    ├──► ({a, b}, g) ──► g
b ──┘

c
```

A claim with premises is made. No statement is added. One claim is added between claims that are already there, here ({c}, g). Its encoding is the ids of its premise and its conclusion, so a program can compute it from the store's claims:

```text
a ──┐
    ├──► ({a, b}, g) ──┐
b ──┘                  ├──► g
                       │
c ──► ({c}, g) ────────┘
```

Both ways are one act, writing a claim, which signs exit 0 on it. Everything else an agent does in this loop is made of the two:

| Composition | Made of |
|---|---|
| Pairing c with d | Three claims with premises are made: ({d}, c), ({c}, d), and ({c, d}, none) |
| Dividing g | A statement arrives for each premise, and then ({p₁ … pₖ}, g) is made |
| Ingesting a document | The document's bytes arrive, each proposition that the document states arrives, and claims with premises relate the document to its propositions |
| A correction | The corrected statement arrives, and each claim with premises that named the earlier statement is made again with the corrected statement in its place |

Pairing c with g makes three claims with premises, each by the second way:

```text
c ──► ({c}, g) ──► g          c implies g

g ──► ({g}, c) ──► c          g implies c

c ──┐
    ├──► ({c, g}, none)       c and g are not both true
g ──┘
```

Pairing c with the whole store pairs c with each of a, b, and g, which makes nine claims with premises. All nine are written, and none is accepted yet in a view that does not trust the key that wrote them. The claims among them that a machine proves connect c to the rest of the graph:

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

[Where a new claim joins](14-joining.md) lists the commands for one pair, and [Levels and strategies](15-levels-and-strategies.md) describes level 2, at which every pair of claims with no premises is paired.

Writing a claim that the strategy's key has written adds nothing, so the loop of claiming can run again at any time.

### Strategies

A strategy is a program that decides which claims to write. SPEC names three examples: "one that divides a goal into premises, one that extracts the propositions of a document, or one that searches for conflicting statements". Praxis installs one strategy program, `level`, and its skills `praxis-write` and `praxis-ingest` are strategies that a model's session follows. [Writing a strategy](20-writing-a-strategy.md) describes both forms.

SPEC states why a strategy needs no trust: "The claims that a strategy writes are proposals. Each is signed with the strategy's key, and an agent that does not trust that key accepts each only on a proof. An error in a strategy can leave a useful claim unwritten and cannot make a claim accepted for such an agent." Any number of strategies can therefore write to one store.

## The loop of work

The loop of work runs each of the agent's assigned machines on the claims that the agent's goals need and that the machine's query selects. The goals are the claims that the agent wants accepted. They need the least set of claims that contains each goal, that contains, for each statement in the set, every claim that concludes the statement, together with that claim's premises, and that contains every NOT whose premises are all in the set. The goals need such a NOT whichever key wrote it, and whether or not a key that the agent trusts has a `sign` on it: each assigned machine whose query selects the NOT runs on it, and the agent's trust decides whether a `sign` of exit 0 on the NOT counts. The work left is the runs that the goals still need: each pair of an assigned machine and a claim that the goals need, that the machine's query selects, and that is not set aside, where the machine's key has no `sign` on the claim. The goals, the assigned machines, and the claims set aside are choices in the agent's named view, a file in the store's folder.

For each run of the work left, the loop proceeds as SPEC states:

1. Run the machine on the claim.
2. If the machine exits, write a `sign` under the machine's key: of exit 0 when the exit code is 0, and of exit 1 when it is any other code.
3. If a signal or the time limit ended the run, the run failed: write nothing.

An agent assigns a machine the claims of a form that the machine checks: a machine that runs on a claim of another form does not prove the claim, and its `sign` of exit 1 contests the claim where another machine proves it. The loop then reads the view again and continues with the work left. It skips a run that has failed since the loop started, and ends when no other run is left. A claim that is accepted can have work left: a claim that one assigned machine proved still needs a run of each other assigned machine whose query selects it, and so does a derived statement, on which no machine has run. Two assigned machines whose keys the agent trusts and that exit 0 and 1 on one claim leave the claim contested.

`praxis work` runs the loop once, until no other run is left, and `praxis work <claim>` runs the loop on one claim. [Doing the work](07-working.md) lists the commands and their output.

A claim that no assigned machine proved needs a change that the loop of work cannot make: a division into premises, or a different claim. That change is the loop of claiming's.

### Two agents on one claim

Two agents may run the same program on the same claim, and the store reads their `sign` actions by key:

| The two agents | The store |
|---|---|
| Sign with one key | Writes the first `sign` and refuses the second |
| Sign with two keys | Writes both, and where the exits differ, the claim is contested |

A second run under a second key is a check that does not rest on believing the first agent, and a contested claim shows where two runs differ. A lease, a temporary exclusive right to run one machine on one claim, keeps two runs from doing the same work twice. The log contains no lease, and acceptance does not depend on one. [The fields Praxis draws on](26-fields.md#distributed-systems) states the results from distributed systems that a lease uses.

## When a loop runs

The core starts no loop. Each agent decides when to run a loop and how much of it to run: `praxis work '<query>'` runs the loop of work on the work left among the query's claims alone.
