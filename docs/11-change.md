# A change in the fleet

A person revises a fleet's size from 100 nodes to 10, and the store shows what the change breaks, step by step, in the words of [SPEC](../SPEC.md). [The fleet sample](10-fleet.md) runs the same change at the command line.

## The change

The fleet's graph has five statements and two claims with premises, which the diagrams draw as rounded boxes. Two machines run on its claims:

| Machine | Assigned to |
|---|---|
| The calculator, a machine that computes | Each claim with premises |
| The person's machine, which asks the person | The fleet's size |

The agent that reads trusts both machines, the person's key, and the key of a second agent. The second agent runs the calculator on each of the calculator's unsigned assignments whose premises are accepted, and signs each exit 0 or 1.

Each of t0 to t3 is the store after the actions its step names, and each reading is among the current claims.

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

The person writes "the fleet has 10 nodes" as a revision that revises "the fleet has 100 nodes", and proves it through their own machine. In the same write, the claim with premises that named the earlier claim is built again with the revision.

| Claim | Reads | Because |
|---|---|---|
| "The fleet has 100 nodes" | Revised | Its revision is accepted, so the revision counts |
| The claim with premises that named it | Current, and concludes nothing | Its own revision is not accepted yet, and its premise is revised |
| That claim, built again with "10 nodes" | Unsigned | The calculator's assignment applies to it, and it has no `sign` |
| "Capacity is 100,000" and "The fleet serves peak load" | Not accepted | No claim that concludes them has all its premises accepted |

Among every claim, each is accepted as before.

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

The calculator runs on the claim built again and does not prove it, since 10 × 1,000 is not 100,000.

A person or another agent then writes two claims: "capacity is 10,000", as a revision of the conclusion, and the claim with premises that concludes it, as a revision of the claim the calculator did not prove. The calculator proves that claim with premises.

The claim with premises accepted at t0 now has an accepted revision, through the one the calculator did not prove, and is revised. The next claim with premises named the earlier capacity, so it is built again, and its assignment is unsigned.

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

The calculator runs on that claim and does not prove it, since 10,000 is below 60,000. A person or another agent writes the NOT of the capacity, the peak load, and "the fleet serves peak load", since the three are not all true, and assigns the calculator to it.

The reading then depends on whether a machine ever proved "the fleet serves peak load" itself. The first case is that it was only ever a conclusion. It is no longer accepted, so no agent runs the calculator on the NOT: the NOT has no `sign`, and the reconciliation has no contradiction. No unsigned assignment has every premise accepted, and the change has ended.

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

The second case is that the person has also proved "the fleet serves peak load" through their own machine. It then stays accepted from t0 to t3. Every premise of the NOT is then accepted, so an agent runs the calculator on the NOT, the calculator proves it, and the reconciliation has a contradiction.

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

The diff of the store at t0 and at t3 holds "the fleet serves peak load", and the claim's provenance leads from it down to the cause. With the claim also proved by the person, the provenance ends at four claims, and "the fleet has 10 nodes" is the revision the person made at t1.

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

When that claim was only ever a conclusion, its provenance at t0 runs through the capacity to "the fleet has 100 nodes", the claim the person's revision revised, so the cause is the same.

## What an interface shows

An agent writes to an interface in plain language and is shown what a change makes worse. The three screens below are illustrations.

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

The fleet has 10 nodes        proved by: the scaling crew
Each node serves 8,000        not proved by: the load test
```
