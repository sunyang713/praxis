# A change in the fleet

A person revises a fleet's size from 100 nodes to 10. Step by step, in the words of [SPEC](../SPEC.md), each revision propagates, a calculator proves or does not prove each propagated revision, and the diff of the store before and after names what the change broke, with the person's revision as the cause. [The fleet sample](22-fleet.md) runs the same change at the command line.

## The change

The fleet's graph has five claims with statements and two claims with premises, each of which states that its premises give its conclusion. The diagrams use [the docs' notation](README.md#the-diagrams): a claim with premises is a rounded box, and a NOT is a hexagon. Every diagram of this page is drawn by hand, because the person's machine asks the person at a terminal, and the test that draws the other pages' diagrams runs with no person at a terminal. Two machines, programs that run on a claim and prove the claim or do not, are assigned to the graph's claims:

| Machine | Assigned to |
|---|---|
| The calculator, a machine that computes | Each claim with premises |
| The person's machine, which asks the person | The fleet's size |

The agent that reads the store trusts both machines, the person's key, and the key of a second agent. The second agent runs the calculator on each claim assigned to the calculator that has no `sign` from the calculator yet and whose premises are all accepted, and signs each exit, 0 or 1.

Each of t0 to t3 is the store after the actions of that step, and at each step accepted is read among the current claims, the claims that are not revised. Propagation is a strategy that an agent runs outside the core, such as with the programs [`propagate-claim` and `propagate-revise`](21-command-line.md#propagate-claim-and-propagate-revise); in this page an agent runs it after each revision.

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

Red with a thick border is in a contradiction, and "the fleet serves peak load" is the claim of the diff; green is accepted, and "cause" marks the revision that the person made at t1. Followed from the NOT at the top, down against the arrows, the provenance passes through the capacity's claim with premises to the cause. The diagram is drawn by hand.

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
