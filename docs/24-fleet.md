# The fleet sample

The targets of [`sample/Makefile`](../sample/Makefile) write a fleet's claims into an empty store and then correct the fleet's size from 100 nodes to 10, and the store then shows what the correction costs: the fleet's capacity and the claim that the fleet serves its peak load are no longer accepted. A store is a folder `.praxis` that contains claims and a log of the actions written to the store, and a claim is something true or false written to a store.

The fleet and every figure of it are invented for the sample.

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

The target makes the store and two keys in it with `praxis init` and `praxis key`: the key named `writer`, which writes the nine claims and which no named view trusts, and your key, named `me`. The target then signs exit 0 on the five facts with your key, which states your own judgement of each, and writes the named view `fleet`, a file in the store's folder that names your choices. A machine is a program with a key of its own: the program runs on a claim and proves the claim or does not, and the machine's key, which `praxis view machine` makes, signs the exit.

| Choice of `fleet` | Value |
|---|---|
| Trust | The calculator's key and your key |
| Goals | px-8 |
| Assigned machines | The calculator, with the query `(image (converse premise) *)`, which selects the claims with premises |

| Machine | Runs on | Does |
|---|---|---|
| The calculator, [`sample/calculator`](../sample/calculator) | Each claim with premises that the goal needs, by `praxis work` | Multiplies the fleet's nodes by each node's capacity and compares the product with the capacity that px-5 concludes, or compares the peak load with the capacity for px-9; it exits 0 when the numbers agree, and 1 when they differ and on any other claim |

A `sign` of your judgement runs no machine, so px-1, px-2, px-3, px-6, and px-7 are accepted in `fleet` without any check of a fleet. The calculator computes from its claim's context alone, so every run of the sample returns the same exits.

## The run

```sh
make -C sample store STORE=/tmp/fleet VIEW=fleet
praxis work --store /tmp/fleet --view fleet
praxis query --store /tmp/fleet --view fleet accepted
make -C sample change STORE=/tmp/fleet VIEW=fleet
praxis work --store /tmp/fleet --view fleet
praxis query --store /tmp/fleet --view fleet '(minus (minus needed accepted) aside)'
```

1. `make store` writes the nine claims, signs exit 0 on the five facts with your key, and writes the named view.
2. The first `praxis work` runs the calculator on each claim with premises that the goal needs. The goal px-8 needs px-9, which concludes it, px-9's premises px-4, px-6, and px-7, px-5, which concludes px-4, and px-5's premises. The calculator proves px-5 and px-9, the two claims with premises among them, px-4 and px-8 are derived, and the query lists all nine claims as accepted.
3. `make change` corrects the fleet's size. It writes the claim "The fleet has 10 nodes" as px-10 and signs exit 0 on it with your key, writes px-11, the claim that px-10, px-2, and px-3 imply px-4, and sets px-1 aside in `fleet`.
4. The second `praxis work` runs the calculator on px-11, which the goal now needs because px-11 concludes px-4. The calculator does not prove px-11, since 10 × 1,000 is 10,000.
5. The last query lists the claims that the goal needs, that are not set aside, and that are not accepted: px-4, px-8, and px-11. The calculator has run on px-11, the one claim with premises among them, so `praxis query work-left` lists none.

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
  key(("your key"))
  calculator[["calculator"]]
  px1 --> px5
  px2 --> px5
  px3 --> px5
  px5 --> px4
  px4 --> px9
  px6 --> px9
  px7 --> px9
  px9 --> px8
  px1 ---|exit 0| key
  px2 ---|exit 0| key
  px3 ---|exit 0| key
  px5 ---|proved| calculator
  px6 ---|exit 0| key
  px7 ---|exit 0| key
  px9 ---|proved| calculator
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
```

```mermaid
flowchart LR
  accTitle: The fleet after the change
  px1["px-1: The fleet has 100 nodes"]:::aside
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
  key(("your key"))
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
  px1 ---|exit 0| key
  px2 ---|exit 0| key
  px3 ---|exit 0| key
  px5 ---|proved| calculator
  px6 ---|exit 0| key
  px7 ---|exit 0| key
  px9 ---|proved| calculator
  px10 ---|exit 0| key
  px11 ---|not proved| calculator
  classDef aside fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The two diagrams are the store in the named view `fleet` after the first `praxis work` and after the second, drawn from the store that the commands of this page make. Green is accepted, gray is not accepted, and gray with a dashed border is set aside. A rounded box is a claim with premises, a box with doubled sides is a machine, and each line from a claim to a machine is a `sign` of exit 0 or 1 that counts, labeled proved or not proved; the circle is your key, and each line from a claim to it is your `sign` of exit 0.

## What the correction costs

A correction is a new claim and the setting aside of the old one. px-1 is set aside in `fleet`, so it is not accepted there, though your `sign` on it stays in the log. The calculator's proof of px-5 still counts, and px-5 stays accepted, but its premise px-1 is not accepted, so px-5 no longer derives px-4. The calculator did not prove px-11, so px-11 does not derive px-4 either, and px-4 and px-8 are not accepted.

The two claims need a change that the loop of work cannot make. The capacity that follows from 10 nodes is a different claim, "The fleet's capacity is 10,000 requests a second", and the calculator proves the claim that px-10, px-2, and px-3 imply it. That capacity is below the peak load, so no claim that the calculator proves concludes px-8, and the goal stays not accepted until the fleet or the goal changes.

To read the cost of setting a claim aside before you do it, set the claim aside in a second named view and compare the two with `praxis diff`:

```sh
praxis view aside --store /tmp/fleet --view trial px-1
praxis diff --store /tmp/fleet --view fleet --with trial
```

`praxis diff --with trial` reads the store a second time with the choices of `trial` added to those of `fleet`, and prints each claim that the second reading no longer accepts, with the claim set aside as its cause. Removing px-1 from the claims set aside, with `praxis view aside --remove px-1`, restores it.
