# The fleet sample

The targets of [`sample/Makefile`](../sample/Makefile) write a fleet's claims into an empty store and then change the fleet's size, and `praxis diff` shows what the change broke. A store is a folder `.praxis` that contains claims and a log of the actions written to the store, and a claim is a statement in a store. [A change in the fleet](20-change.md) walks through the same change in SPEC's words, with the person's machine in place of the what-if machine that proves the sample's facts.

## The store

The `store` target writes nine claims, which the store numbers px-1 to px-9 in the order that the store takes them in:

| Claim | Statement, or premises and conclusion |
|---|---|
| px-1 | The fleet has 100 nodes |
| px-2 | Each node of the fleet has a capacity of 1,000 requests a second |
| px-3 | The fleet's capacity is the sum of the capacities of its nodes |
| px-4 | The fleet's capacity is 100,000 requests a second |
| px-5 | px-1, px-2, and px-3 give px-4 |
| px-6 | The fleet's peak load is 60,000 requests a second |
| px-7 | A fleet serves any load that does not exceed its capacity |
| px-8 | The fleet serves its peak load |
| px-9 | px-4, px-6, and px-7 give px-8 |

The target then assigns two machines, programs that run on a claim and prove the claim or do not, and makes the named view `fleet`, the name that the command line keeps for a set of machines and keys you trust, with both machines trusted:

| Machine | Assigned to | Does |
|---|---|---|
| The what-if machine | px-1, px-2, px-3, px-6, and px-7 | Reads nothing and proves every claim it runs on |
| The calculator, [`sample/calculator`](../sample/calculator) | px-5 and px-9 | Multiplies the fleet's nodes by each node's capacity and compares the product with the capacity that px-5 concludes, or compares the peak load with the capacity for px-9, and proves the claim when the numbers agree |

No machine is assigned to px-4 or px-8, so each of the two is accepted only when it follows, as the conclusion of an accepted claim whose premises are all accepted: px-4 from px-5, and px-8 from px-9.

The what-if machine proves every claim it runs on, so px-1, px-2, px-3, px-6, and px-7 are accepted in `fleet` without any check of a fleet. The calculator computes from its claim's context alone, so every run of the sample gives the same exits.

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
2. The first `praxis work` runs both machines. The calculator proves px-5 and px-9, and the query reads all nine claims as accepted.
3. `make change` writes the claim "The fleet has 10 nodes" as px-10, then a `revise` in which px-10 revises px-1, and runs [`propagate-claim` and then `propagate-revise`](18-command-line.md#propagate-claim-and-propagate-revise) in the named view `fleet`. The revision propagates: `propagate-claim` writes px-11, the propagated revision of px-5, with px-10 in the place of px-1, and `propagate-revise` writes a `revise` in which px-11 revises px-5.
4. The second `praxis work` runs the what-if machine on px-10 and the calculator on px-11. The calculator does not prove px-11, since 10 × 1,000 is 10,000.
5. `praxis diff` lists px-4 and px-8 as no longer following, and names the revision as the cause.

For `<revise action>`, give the id of the `revise` action in which px-10 revises px-1. The history of px-10 in `praxis tui --store /tmp/fleet` shows the id.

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
