# The fleet sample

The targets of [`sample/Makefile`](../sample/Makefile) write a fleet's claims into an empty store and then change the fleet's size from 100 nodes to 10, and `praxis diff` shows what the change broke. A store is a folder `.praxis` that contains claims and a log of the actions written to the store, and a claim is something true or false written to a store. The later sections show the same change step by step in SPEC's words, with the person's machine in place of the what-if machine that proves the sample's facts, then the diff's provenance and what an interface shows.

## The store

The `store` target writes nine claims, which the store numbers px-1 to px-9 in the order that they are written:

| Claim | Statement, or premises and conclusion |
|---|---|
| px-1 | The fleet has 100 nodes |
| px-2 | Each node of the fleet has a capacity of 1,000 requests a second |
| px-3 | The fleet's capacity is the sum of the capacities of its nodes |
| px-4 | The fleet's capacity is 100,000 requests a second |
| px-5 | px-1, px-2, and px-3 imply px-4 |
| px-6 | The fleet's peak load is 60,000 requests a second |
| px-7 | A fleet serves any load that does not exceed its capacity |
| px-8 | The fleet serves its peak load |
| px-9 | px-4, px-6, and px-7 imply px-8 |

The target then assigns two machines, programs that run on a claim and prove the claim or do not, and creates the named view `fleet`, a name for a set of machines and keys that you trust, with both machines trusted:

| Machine | Assigned to | Does |
|---|---|---|
| The what-if machine | px-1, px-2, px-3, px-6, and px-7 | Reads nothing and proves every claim it runs on |
| The calculator, [`sample/calculator`](../sample/calculator) | px-5 and px-9 | Multiplies the fleet's nodes by each node's capacity and compares the product with the capacity that px-5 concludes, or compares the peak load with the capacity for px-9, and proves the claim when the numbers agree |

No machine is assigned to px-4 or px-8, so each of the two is accepted only when it is derived, as the conclusion of an accepted claim whose premises are all accepted: px-4 from px-5, and px-8 from px-9.

The what-if machine proves every claim it runs on, so px-1, px-2, px-3, px-6, and px-7 are accepted in `fleet` without any check of a fleet. The calculator computes from its claim's context alone, so every run of the sample returns the same exits.

## The run

```sh
make -C sample store STORE=/tmp/fleet VIEW=fleet
praxis work --store /tmp/fleet --view fleet
praxis query --store /tmp/fleet --view fleet accepted
make -C sample change STORE=/tmp/fleet VIEW=fleet
praxis work --store /tmp/fleet --view fleet
praxis diff --store /tmp/fleet --view fleet <revise action>
```

1. `make store` writes the nine claims, the seven assignments, and the named view.
2. The first `praxis work` runs both machines. The calculator proves px-5 and px-9, and the query lists all nine claims as accepted.
3. `make change` writes the claim "The fleet has 10 nodes" as px-10, then a `revise` in which px-10 revises px-1, and runs [`propagate-claim` and then `propagate-revise`](21-command-line.md#propagate-claim-and-propagate-revise) in the named view `fleet`. The revision propagates: `propagate-claim` writes px-11, the propagated revision of px-5, with px-10 in the place of px-1, and `propagate-revise` writes a `revise` in which px-11 revises px-5.
4. The second `praxis work` runs the what-if machine on px-10 and the calculator on px-11. The calculator does not prove px-11, since 10 × 1,000 is 10,000.
5. `praxis diff` lists px-4 and px-8 as no longer derived, and names the revision as the cause.

For `<revise action>`, use the id of the `revise` action in which px-10 revises px-1. The history of px-10 in `praxis tui --store /tmp/fleet` shows the id.

## The store before and after

```mermaid
flowchart LR
  accTitle: The fleet after the first work
  px1["px-1: The fleet has 100 nodes"]:::accepted
  px2["px-2: Each node of the fleet has a capacity of 1,000 requests a second"]:::accepted
  px3["px-3: The fleet's capacity is the sum of the capacities of its nodes"]:::accepted
  px4["px-4: The fleet's capacity is 100,000 requests a second"]:::accepted
  px5(["px-5"]):::accepted
  px6["px-6: The fleet's peak load is 60,000 requests a second"]:::accepted
  px7["px-7: A fleet serves any load that does not exceed its capacity"]:::accepted
  px8["px-8: The fleet serves its peak load"]:::accepted
  px9(["px-9"]):::accepted
  whatif[["what-if"]]
  calculator[["calculator"]]
  px1 --> px5
  px2 --> px5
  px3 --> px5
  px5 --> px4
  px4 --> px9
  px6 --> px9
  px7 --> px9
  px9 --> px8
  px1 ---|proved| whatif
  px2 ---|proved| whatif
  px3 ---|proved| whatif
  px5 ---|proved| calculator
  px6 ---|proved| whatif
  px7 ---|proved| whatif
  px9 ---|proved| calculator
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
```

```mermaid
flowchart LR
  accTitle: The fleet after the change
  px1["px-1: The fleet has 100 nodes"]:::revised
  px2["px-2: Each node of the fleet has a capacity of 1,000 requests a second"]:::accepted
  px3["px-3: The fleet's capacity is the sum of the capacities of its nodes"]:::accepted
  px4["px-4: The fleet's capacity is 100,000 requests a second"]:::notaccepted
  px5(["px-5"]):::accepted
  px6["px-6: The fleet's peak load is 60,000 requests a second"]:::accepted
  px7["px-7: A fleet serves any load that does not exceed its capacity"]:::accepted
  px8["px-8: The fleet serves its peak load"]:::notaccepted
  px9(["px-9"]):::accepted
  px10["px-10: The fleet has 10 nodes"]:::accepted
  px11(["px-11"]):::notaccepted
  whatif[["what-if"]]
  calculator[["calculator"]]
  px1 --> px5
  px2 --> px5
  px3 --> px5
  px5 --> px4
  px4 --> px9
  px6 --> px9
  px7 --> px9
  px9 --> px8
  px2 --> px11
  px3 --> px11
  px10 --> px11
  px11 --> px4
  px1 -. revised by .-> px10
  px1 ---|proved| whatif
  px2 ---|proved| whatif
  px3 ---|proved| whatif
  px5 ---|proved| calculator
  px6 ---|proved| whatif
  px7 ---|proved| whatif
  px9 ---|proved| calculator
  px10 ---|proved| whatif
  px11 ---|not proved| calculator
  classDef revised fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The two diagrams are the store in the named view `fleet` after the first `praxis work` and after the second, drawn by a test from the store that the commands of this page make. Green is accepted, gray is not accepted, and gray with a dashed border is revised. A rounded box is a claim with premises, a box with doubled sides is a machine, and each line from a claim to a machine is an assignment, labeled proved, not proved, or unsigned.

## The change, step by step

A person revises the fleet's size from 100 nodes to 10. Step by step, in the words of [SPEC](../SPEC.md), each revision propagates, a calculator proves or does not prove each propagated revision, and the diff of the store before and after names what the change broke, with the person's revision as the cause.

The fleet's graph has five claims with statements and two claims with premises, each of which states that its premises imply its conclusion. The diagrams use [the docs' notation](README.md#the-diagrams): a claim with premises is a rounded box, and a NOT is a hexagon. Every diagram of this section is drawn by hand, because the person's machine asks the person at a terminal, and the test that draws the other diagrams runs with no person at a terminal. Two machines, programs that run on a claim and prove the claim or do not, are assigned to the graph's claims:

| Machine | Assigned to |
|---|---|
| The calculator, a machine that computes | Each claim with premises |
| The person's machine, which asks the person | The fleet's size |

The agent that reads the store trusts both machines, the person's key, and the key of a second agent. The second agent runs the calculator on each claim assigned to the calculator that has no `sign` from the calculator yet and whose premises are all accepted, and signs each exit, 0 or 1.

Each of t0 to t3 is the store after the actions of that step, and at each step accepted is read among the current claims, the claims that are not revised. Propagation is a strategy that an agent runs outside the core, such as with the programs [`propagate-claim` and `propagate-revise`](21-command-line.md#propagate-claim-and-propagate-revise); in this section an agent runs it after each revision.

### t0: before the change

Every claim is accepted.

```mermaid
flowchart LR
  accTitle: The fleet at t0, before the change
  N["The fleet has 100 nodes"]:::accepted
  R["Each node serves 1,000 requests a second"]:::accepted
  K1(["claim with premises: proved by the calculator"]):::accepted
  C["Capacity is 100,000"]:::accepted
  P["Peak load is 60,000"]:::accepted
  K2(["claim with premises: proved by the calculator"]):::accepted
  H["The fleet serves peak load"]:::accepted
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 --> H
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
```

Green is accepted. The diagram is drawn by hand.

### t1: the person revises the fleet's size

The person writes "the fleet has 10 nodes" as a revision of "the fleet has 100 nodes", and the person's machine proves the revision when the person answers yes. The revision propagates: the claim with premises that named the earlier claim gets a propagated revision, with the revision in that premise's place.

| Claim | In the view | Because |
|---|---|---|
| "The fleet has 100 nodes" | Revised | Its revision is accepted, so the revision counts |
| The claim with premises that named it | Current, and concludes nothing | Its own revision is not accepted yet, and its premise is revised |
| That claim's propagated revision, with "10 nodes" | Unsigned | The calculator's assignment applies to it, and it has no `sign` |
| "Capacity is 100,000" and "The fleet serves peak load" | Not accepted | No claim that concludes them has all its premises accepted |

Among every claim, `(accepted *)`, each of these claims is accepted as at t0, because accepted among every claim reads no revision.

```mermaid
flowchart LR
  accTitle: The fleet at t1, after the person revises the fleet's size
  N["The fleet has 10 nodes: the person's revision"]:::accepted
  R["Each node serves 1,000 requests a second"]:::accepted
  K1(["claim with premises: proved by the calculator, its premise '100 nodes' revised"]):::accepted
  K1b(["propagated revision with '10 nodes'<br/>unsigned"]):::notaccepted
  C["Capacity is 100,000"]:::notaccepted
  P["Peak load is 60,000"]:::accepted
  K2(["claim with premises: proved by the calculator"]):::accepted
  H["The fleet serves peak load"]:::notaccepted
  R --> K1
  K1 --> C
  N --> K1b
  R --> K1b
  K1b --> C
  C --> K2
  P --> K2
  K2 --> H
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

Green is accepted and gray is not accepted; "unsigned" marks the propagated revision, whose assignment to the calculator has no `sign` yet. The diagram is drawn by hand.

### t2: the capacity is revised

The second agent runs the calculator on the propagated revision, and the calculator does not prove the claim, because 10 × 1,000 is 10,000.

A person or another agent then writes two claims: "capacity is 10,000", as a revision of the conclusion, and the claim with premises that concludes it, as a revision of the claim that the calculator did not prove. The calculator proves that claim with premises.

The claim with premises accepted at t0 now has an accepted revision, through the claim that the calculator did not prove, so the claim of t0 is revised. The next claim with premises named the earlier capacity, so the capacity's revision propagated to it, and propagation wrote that claim's propagated revision. The calculator's assignment applies to the propagated revision and is unsigned.

```mermaid
flowchart LR
  accTitle: The fleet at t2, after the capacity is revised
  N["The fleet has 10 nodes: the person's revision"]:::accepted
  R["Each node serves 1,000 requests a second"]:::accepted
  K1(["claim with premises: proved by the calculator"]):::accepted
  C["Capacity is 10,000: a revision"]:::accepted
  P["Peak load is 60,000"]:::accepted
  K2(["propagated revision with 'capacity is 10,000'<br/>unsigned"]):::notaccepted
  H["The fleet serves peak load"]:::notaccepted
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 --> H
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

Green is accepted and gray is not accepted; "unsigned" marks the propagated revision, whose assignment to the calculator has no `sign` yet. The diagram is drawn by hand.

### t3: the change ends

The second agent runs the calculator on the propagated revision with "capacity is 10,000", and the calculator does not prove the claim, because 10,000 is below 60,000. A person or another agent writes the NOT of the capacity, the peak load, and "the fleet serves peak load", a claim with those three premises and no conclusion, which states that the three are not all true, and assigns the calculator to the NOT.

The view then depends on whether a machine ever proved "the fleet serves peak load" itself. In the first case, "the fleet serves peak load" was only ever a conclusion. The claim is no longer accepted, so the NOT has a premise that is not accepted, and no agent runs the calculator on the NOT. The NOT has no `sign`, and the view has no contradiction. No unsigned assignment among the current claims has every premise of its claim accepted, so the change has ended.

```mermaid
flowchart LR
  accTitle: The fleet at t3, where the peak load was only ever a conclusion
  N["The fleet has 10 nodes: the person's revision"]:::accepted
  R["Each node serves 1,000 requests a second"]:::accepted
  K1(["claim with premises: proved by the calculator"]):::accepted
  C["Capacity is 10,000: a revision"]:::accepted
  P["Peak load is 60,000"]:::accepted
  K2(["propagated revision: not proved by the calculator"]):::notaccepted
  H["The fleet serves peak load"]:::notaccepted
  X{{"the NOT of the three: no sign"}}:::notaccepted
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 --> H
  C --> X
  P --> X
  H --> X
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

Green is accepted and gray is not accepted, and the hexagon is the NOT. The diagram is drawn by hand.

In the second case, the person's machine also proved "the fleet serves peak load" when the person answered yes. The claim then stays accepted from t0 to t3, because no action removes a `sign`. Every premise of the NOT is then accepted, so an agent runs the calculator on the NOT, the calculator proves the NOT, and the view has a contradiction.

```mermaid
flowchart LR
  accTitle: The fleet at t3, where the person also proved the peak load
  N["The fleet has 10 nodes: the person's revision"]:::accepted
  R["Each node serves 1,000 requests a second"]:::accepted
  K1(["claim with premises: proved by the calculator"]):::accepted
  C["Capacity is 10,000: a revision<br/>in a contradiction"]:::contradiction
  P["Peak load is 60,000<br/>in a contradiction"]:::contradiction
  K2(["propagated revision: not proved by the calculator"]):::notaccepted
  H["The fleet serves peak load: proved by the person<br/>in a contradiction"]:::contradiction
  X{{"the NOT of the three: proved by the calculator"}}:::accepted
  N --> K1
  R --> K1
  K1 --> C
  C --> K2
  P --> K2
  K2 --> H
  C --> X
  P --> X
  H --> X
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
  classDef contradiction fill:#f8d7da,stroke:#c0392b,stroke-width:3px,color:#000
```

Green is accepted, gray is not accepted, and red with a thick border is in a contradiction: each premise of the accepted NOT. Praxis computes the contradiction from the `sign` actions that count, and never writes it as an entry. The diagram is drawn by hand.

### Before and after

| Claim | t0 | t3, a conclusion only | t3, also proved by the person |
|---|---|---|---|
| The fleet has 100 nodes | accepted | revised | revised |
| Capacity is 100,000 | accepted | revised | revised |
| The fleet serves peak load | accepted | not accepted | accepted, in a contradiction |

## The diff's provenance

The diff of the store at t0 and at t3 contains "the fleet serves peak load", and the claim's provenance leads from that claim down to the cause. In the second case, the provenance ends at four claims that a trusted machine proved, and one of the four, "the fleet has 10 nodes", is the revision that the person made at t1.

```mermaid
flowchart BT
  accTitle: The provenance of the diff's claim, down to the cause
  N["The fleet has 10 nodes: the person's revision at t1<br/>cause"]:::accepted
  R["Each node serves 1,000 requests a second"]:::accepted
  K1(["claim with premises: proved by the calculator"]):::accepted
  C["Capacity is 10,000: a conclusion<br/>in a contradiction"]:::contradiction
  P["Peak load is 60,000<br/>in a contradiction"]:::contradiction
  H["The fleet serves peak load: proved by the person<br/>in the diff, in a contradiction"]:::contradiction
  X{{"the NOT of the three: proved by the calculator"}}:::accepted
  N --> K1
  R --> K1
  K1 --> C
  C --> X
  P --> X
  H --> X
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef contradiction fill:#f8d7da,stroke:#c0392b,stroke-width:3px,color:#000
```

Red with a thick border is in a contradiction, and "the fleet serves peak load" is the claim of the diff; green is accepted, and "cause" marks the revision that the person made at t1. Traced from the NOT at the top, down against the arrows, the provenance passes through the capacity's claim with premises to the cause. The diagram is drawn by hand.

In the first case, the claim is no longer accepted at t3, so the claim's provenance is read at t0, where the claim was accepted. That provenance passes through the capacity down to "the fleet has 100 nodes", the claim that the person's revision revised, so the cause is the same revision.

## What an interface shows

The three screens in this section illustrate SPEC's design, in which an agent writes to an interface in plain language and is shown what a change makes worse.

Under a what-if, the agent asks about a cut to 10 nodes:

```text
> what if we cut the fleet to 10 nodes?

1 contradiction
  The fleet serves peak load
    cannot stand with: Capacity is 10,000 · Peak load is 60,000
    cause: The fleet has 10 nodes   (your what-if)

1 claim would change
  Capacity is 100,000  ->  Capacity is 10,000
```

The agent changes the what-if until the diff is empty:

```text
> and if each node also served 8,000?

nothing made worse

2 claims would change
  Capacity is 100,000  ->  Capacity is 80,000
  Each node serves 1,000  ->  Each node serves 8,000

1 claim not yet accepted in the world
  Each node serves 8,000   (your what-if)
```

The agent then makes the what-if real:

```text
> do it

The fleet has 10 nodes        proved by: the scaling crew
Each node serves 8,000        not proved by: the load test
```
