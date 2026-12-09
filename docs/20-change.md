# A change in the fleet

A person revises a fleet's size from 100 nodes to 10. Step by step, in the words of [SPEC](../SPEC.md), the change builds claims again, a calculator proves or does not prove each claim built again, and the diff of the store before and after names what the change broke, with the person's revision as the cause. [The fleet sample](19-fleet.md) runs the same change at the command line.

## The change

The fleet's graph has five claims with statements and two claims with premises, each of which states that its premises give its conclusion. The diagrams draw a claim with premises as a rounded box. Two machines, programs that run on a claim and prove the claim or do not, are assigned to the graph's claims:

| Machine | Assigned to |
|---|---|
| The calculator, a machine that computes | Each claim with premises |
| The person's machine, which asks the person | The fleet's size |

The agent that reads the store trusts both machines, the person's key, and the key of a second agent. The second agent runs the calculator on each claim assigned to the calculator that has no `sign` from the calculator yet and whose premises are all accepted, and signs each exit, 0 or 1.

Each of t0 to t3 is the store after the actions of that step, and each reading is among the current claims, the claims that are not revised.

### t0: before the change

Every claim is accepted.

```mermaid
flowchart LR
  N["The fleet has 100 nodes"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: proved by the calculator"]):::acc
  C["Capacity is 100,000"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["claim with premises: proved by the calculator"]):::acc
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

### t1: the person revises the fleet's size

The person writes "the fleet has 10 nodes" as a revision of "the fleet has 100 nodes", and the person's machine proves the revision on the person's yes. The same write builds again the claim with premises that named the earlier claim, with the revision in that premise's place.

| Claim | Reads | Because |
|---|---|---|
| "The fleet has 100 nodes" | Revised | Its revision is accepted, so the revision counts |
| The claim with premises that named it | Current, and concludes nothing | Its own revision is not accepted yet, and its premise is revised |
| That claim, built again with "10 nodes" | Unsigned | The calculator's assignment applies to it, and it has no `sign` |
| "Capacity is 100,000" and "The fleet serves peak load" | Not accepted | No claim that concludes them has all its premises accepted |

Among every claim, `(accepted *)`, each of these claims is accepted as at t0, because accepted among every claim reads no revision.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: proved by the calculator, its premise '100 nodes' revised"]):::acc
  K1b(["built again with '10 nodes': unsigned"]):::que
  C["Capacity is 100,000"]:::off
  P["Peak load is 60,000"]:::acc
  K2(["claim with premises: proved by the calculator"]):::acc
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

### t2: the capacity is revised

The second agent runs the calculator on the claim built again, and the calculator does not prove the claim, because 10 × 1,000 is 10,000.

A person or another agent then writes two claims: "capacity is 10,000", as a revision of the conclusion, and the claim with premises that concludes it, as a revision of the claim that the calculator did not prove. The calculator proves that claim with premises.

The claim with premises accepted at t0 now has an accepted revision, through the claim that the calculator did not prove, so the claim of t0 is revised. The next claim with premises named the earlier capacity, so the write of the capacity's revision built that claim again, and the calculator's assignment on the claim built again is unsigned.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: proved by the calculator"]):::acc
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

### t3: the change ends

The second agent runs the calculator on the claim built again with "capacity is 10,000", and the calculator does not prove the claim, because 10,000 is below 60,000. A person or another agent writes the NOT of the capacity, the peak load, and "the fleet serves peak load", a claim with those three premises and no conclusion, which states that the three are not all true, and assigns the calculator to the NOT.

The reading then depends on whether a machine ever proved "the fleet serves peak load" itself. In the first case, "the fleet serves peak load" was only ever a conclusion. The claim is no longer accepted, so the NOT has a premise that is not accepted, and no agent runs the calculator on the NOT. The NOT has no `sign`, and the reconciliation has no contradiction. No unsigned assignment among the current claims has every premise of its claim accepted, so the change has ended.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: proved by the calculator"]):::acc
  C["Capacity is 10,000: a revision"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again: not proved by the calculator"]):::off
  H["The fleet serves peak load"]:::off
  X(["the NOT of the three: no sign"]):::off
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

In the second case, the person's machine also proved "the fleet serves peak load" on the person's yes. The claim then stays accepted from t0 to t3, because no entry withdraws its accept. Every premise of the NOT is then accepted, so an agent runs the calculator on the NOT, the calculator proves the NOT, and the reconciliation has a contradiction.

```mermaid
flowchart LR
  N["The fleet has 10 nodes: the person's revision"]:::acc
  R["Each node serves 1,000 requests a second"]:::acc
  K1(["claim with premises: proved by the calculator"]):::acc
  C["Capacity is 10,000: a revision"]:::acc
  P["Peak load is 60,000"]:::acc
  K2(["built again: not proved by the calculator"]):::off
  H["The fleet serves peak load: proved by the person"]:::acc
  X(["the NOT of the three: proved by the calculator"]):::acc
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

### Before and after

| Claim | t0 | t3, a conclusion only | t3, also proved by the person |
|---|---|---|---|
| The fleet has 100 nodes | accepted | revised by its revision | revised by its revision |
| Capacity is 100,000 | accepted | revised by its revision | revised by its revision |
| The fleet serves peak load | accepted | not accepted | accepted, in a contradiction |

## The diff's provenance

The diff of the store at t0 and at t3 holds "the fleet serves peak load", and the claim's provenance leads from that claim down to the cause. In the second case, the provenance ends at four claims with accepts, and one of the four, "the fleet has 10 nodes", is the revision that the person made at t1.

```mermaid
flowchart TB
  Z["in the diff: The fleet serves peak load"]:::bad
  X(["the NOT of the three: proved by the calculator"]):::acc
  H["The fleet serves peak load: proved by the person"]:::acc
  P["Peak load is 60,000"]:::acc
  C["Capacity is 10,000: a conclusion"]:::acc
  K1(["claim with premises: proved by the calculator"]):::acc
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

Red is the claim of the diff, green is accepted, and yellow is the cause; each arrow runs from a claim down its provenance.

In the first case, the claim is no longer accepted at t3, so the claim's provenance is read at t0, where the claim was accepted. That provenance runs through the capacity down to "the fleet has 100 nodes", the claim that the person's revision revised, so the cause is the same revision.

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
