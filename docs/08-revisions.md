# Corrections

A claim never changes once it is written, because its id is the hash of its bytes, and the log only grows. A correction is therefore two acts: writing a new claim, and setting the old claim aside in your named view, the file that names your choices. A claim set aside is not accepted in your view, whatever key signed exit 0 on it, and neither is a statement whose every derivation depends on it. The store records neither the correction nor which claim is the later one: [SPEC](../SPEC.md#setting-a-claim-aside) keeps both out of the log, so that two agents can read one log differently.

```mermaid
flowchart LR
  accTitle: Before the correction
  px1["px-1: The fleet has 100 nodes"]:::accepted
  px2["px-2: Each node of the fleet has a capacity of 1,000 requests a second"]:::accepted
  px3["px-3: The fleet's capacity is the sum of the capacities of its nodes"]:::accepted
  px4["px-4: The fleet's capacity is 100,000 requests a second"]:::accepted
  px5(["px-5"]):::accepted
  key(("your key"))
  calculator[["calculator"]]
  px1 --> px5
  px2 --> px5
  px3 --> px5
  px5 --> px4
  px1 ---|exit 0| key
  px2 ---|exit 0| key
  px3 ---|exit 0| key
  px4 ---|exit 0| key
  px5 ---|exit 0| key
  px5 ---|proved| calculator
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
```

```mermaid
flowchart LR
  accTitle: After the correction
  px1["px-1: The fleet has 100 nodes"]:::aside
  px2["px-2: Each node of the fleet has a capacity of 1,000 requests a second"]:::accepted
  px3["px-3: The fleet's capacity is the sum of the capacities of its nodes"]:::accepted
  px4["px-4: The fleet's capacity is 100,000 requests a second"]:::accepted
  px5(["px-5"]):::accepted
  px10["px-10: The fleet has 10 nodes"]:::accepted
  px11(["px-11"]):::contested
  key(("your key"))
  calculator[["calculator"]]
  px1 --> px5
  px2 --> px5
  px3 --> px5
  px5 --> px4
  px2 --> px11
  px3 --> px11
  px10 --> px11
  px11 --> px4
  px1 ---|exit 0| key
  px2 ---|exit 0| key
  px3 ---|exit 0| key
  px4 ---|exit 0| key
  px5 ---|exit 0| key
  px5 ---|proved| calculator
  px10 ---|exit 0| key
  px11 ---|exit 0| key
  px11 ---|not proved| calculator
  classDef aside fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef contested fill:#fff3cd,stroke:#b58900,color:#000
```

The two diagrams are the capacity claims of [the fleet sample](24-fleet.md) before and after "The fleet has 10 nodes" corrects "The fleet has 100 nodes", drawn from the sample's store. px-1 is set aside. px-11 states that the new fleet size, with px-2 and px-3, implies the capacity px-4, and the calculator does not prove px-11. Your key wrote px-11, which signed exit 0 on it, so px-11 is contested and still accepted. The calculator's proof of px-5 still counts, but px-5's premise px-1 is not accepted, so px-5 no longer derives the fleet's capacity. px-4 stays accepted, because your key wrote it and because px-11 concludes it. Green is accepted, yellow is contested, and gray with a dashed border is set aside. The circle is your key, and each line from a claim to it is your `sign` of exit 0 on the claim.

## Writing a correction

Write the new claim with `praxis claim`, write again each claim with premises that named the old claim, with the new claim in its place, and set the old claim aside with `praxis view aside`. Writing a claim signs exit 0 on it, so each claim that your key writes is accepted with no proof in every view that trusts your key: your key states your judgement of the new fact and of the claim with premises alike. A machine that runs on the claim with premises and does not prove it leaves the claim contested in your view and still accepted. A reader who looks at the claim in a view that does not trust your key believes it on a machine's proof alone. In the fleet sample, the new claim is px-10:

```sh
praxis claim --key me "The fleet has 10 nodes"
praxis claim --key me --premise px-10 --premise px-2 --premise px-3 --conclusion px-4
praxis view aside px-1
praxis work
```

`praxis view aside` changes your named view and writes nothing to the store. `praxis work` then runs your assigned machines on the claims that your goals need and that you do not set aside, which now include the new claim with premises.

A model's session writes the claims and asks you before it sets a claim aside: the claims set aside decide what is accepted, so they change only with your consent.

## What stays

Every `sign` on the old claim stays in the log and still counts for an agent that has not set the claim aside. `praxis view aside --remove px-1` restores the claim in your view. Writing the old claim's bytes again prints the old claim's id, because the same bytes are the same claim.

A statement names each time and each version on which its truth depends, so a statement about an earlier version stays true when a later version exists. "At commit A, the function `run` takes a lease" and the same statement about commit B are two statements, and the store does not record which commit is the later one. A claim about the code at commit B is written with commit B as its premise, and a machine proves it or does not. [Git](11-git.md) covers the commit's machine and `git-entails`.

## What a correction costs

SPEC's diff lists what is worse in a second view than in a first: each claim that is accepted in the first and not in the second, and each claim newly in a contradiction. To read what setting a claim aside costs before you do it, set the claim aside in a second named view, and pass that named view to `praxis diff --with`:

```sh
praxis view aside --view trial px-1
praxis diff --with trial
```

`praxis diff` prints each such claim with its reason, its cause, and its provenance, and exits 1 when it prints any. The cause of a claim that is no longer accepted is the claim set aside. When nothing is made worse, `praxis diff` prints `nothing made worse` and exits 0. [The command line](21-command-line.md#reading) lists the forms of `praxis diff`, and [the fleet sample](24-fleet.md) shows a correction from start to end.
