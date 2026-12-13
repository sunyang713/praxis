# Revisions

A claim never changes once it is written, because its id is the hash of its bytes. A change is a revision: a new claim, and a `revise` action that names the new claim and each claim that it revises. The `revise` is one action, and the revision starts work. The revision then propagates: propagation, a strategy that an agent runs outside the core, gives each claim that names the revised claim a revision of its own, which names the revision in the revised claim's place, and every assignment of that claim applies to its propagated revision. `praxis diff` then prints what the change made worse: the claims no longer accepted, and the claims newly in a contradiction. [SPEC's section on truth over time](../SPEC.md#truth-over-time) states the whole design.

```mermaid
flowchart LR
  accTitle: Before the revision
  px1["px-1: The fleet has 100 nodes"]:::accepted
  px2["px-2: Each node of the fleet has a capacity of 1,000 requests a second"]:::accepted
  px3["px-3: The fleet's capacity is the sum of the capacities of its nodes"]:::accepted
  px4["px-4: The fleet's capacity is 100,000 requests a second"]:::accepted
  px5(["px-5"]):::accepted
  whatif[["what-if"]]
  calculator[["calculator"]]
  px1 --> px5
  px2 --> px5
  px3 --> px5
  px5 --> px4
  px1 ---|proved| whatif
  px2 ---|proved| whatif
  px3 ---|proved| whatif
  px5 ---|proved| calculator
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
```

```mermaid
flowchart LR
  accTitle: After the revision and its work
  px1["px-1: The fleet has 100 nodes"]:::revised
  px2["px-2: Each node of the fleet has a capacity of 1,000 requests a second"]:::accepted
  px3["px-3: The fleet's capacity is the sum of the capacities of its nodes"]:::accepted
  px4["px-4: The fleet's capacity is 100,000 requests a second"]:::notaccepted
  px5(["px-5"]):::accepted
  px10["px-10: The fleet has 10 nodes"]:::accepted
  px11(["px-11"]):::notaccepted
  whatif[["what-if"]]
  calculator[["calculator"]]
  px1 --> px5
  px2 --> px5
  px3 --> px5
  px5 --> px4
  px2 --> px11
  px3 --> px11
  px10 --> px11
  px11 --> px4
  px1 -. revised by .-> px10
  px1 ---|proved| whatif
  px2 ---|proved| whatif
  px3 ---|proved| whatif
  px5 ---|proved| calculator
  px10 ---|proved| whatif
  px11 ---|not proved| calculator
  classDef revised fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The two diagrams are the capacity claims of [the fleet sample](24-fleet.md) before and after "The fleet has 10 nodes" revises "The fleet has 100 nodes", drawn by a test from the sample's store. Propagation writes px-11, the propagated revision of px-5, with the new fleet size in the place of px-1, and the calculator does not prove px-11. The calculator's proof of px-5 still counts, but px-5's premise px-1 is revised, so px-5 no longer gives px-4, and the fleet's capacity is no longer derived. Green is accepted, gray is not accepted, gray with a dashed border is revised, and a dotted arrow points from a revised claim to the claim that revises it.

## Writing a revision

A revision is a claim already in the store. Write the claim with `praxis claim`, which prints its id, then write the `revise` with `praxis revise`: name the revision by its id or its number, and each claim that it revises after `--revises`. In the fleet sample, the new claim is px-10:

```sh
praxis claim "The fleet has 10 nodes"
praxis revise px-10 --revises px-1
```

`praxis revise` writes one `revise` action, and refuses a revision that is not a claim in the store. A revision that is a claim with premises, or a NOT, is written first with `praxis claim --premise`, as any claim with premises is. A machine's revision, by which the earlier machine's assignments apply to the new machine, is described in [Machines](05-machines.md#a-changed-machine).

## Revised and current

A claim that a revision revises is revised, and a claim that is not revised is current. What `praxis query` and the TUI show is accepted among the current claims.

- If the earlier claim is not accepted, it is revised as soon as the revision is written.
- If the earlier claim is accepted, it stays current until the revision is accepted, and until then the revision is a candidate beside the earlier claim.
- If two agents each write a revision of one claim without seeing the other's, both revisions are current, and a later claim that revises both merges them.

Writing an earlier claim's bytes again returns that earlier claim, because the same bytes are the same claim, so a restatement leaves the later claim current. To return to the earlier value so that the later claim is revised, write a new claim that names its own version, such as "the fleet has 100 nodes under scaling order 12".

Every `sign` on the earlier claim stays in the log and still counts. Accepted among every claim, `(accepted *)`, reads no revision, so it never shrinks as actions are added, while accepted among the current claims changes with the revisions.

## The work a revision starts

The core's `revise` writes one action and nothing else. A revision propagates: when a claim has a revision, each claim that names it, as a premise or as its conclusion, gets a revision of its own. That new claim is a propagated revision. It names the revision in the place of the revised claim, with every such name replaced together and nothing else changed. A propagated revision is a revision, so it propagates in turn.

Propagation is a strategy, which an agent runs outside the core, and it keeps two properties of the store, each by its own loop:

| Loop | Property that propagation keeps | Writes |
|---|---|---|
| Claiming | Every claim that names a claim with a revision, and that no claim revises, has the claim that names the revision in that place | `claim` |
| Revising | The claim that names the revision in that place revises the claim that names the revised claim | `revise` |

Propagation reads the `revise` actions, in `revises`, and not which claims are revised, so a candidate's propagated revisions are written before the candidate is accepted. Every assignment of the claim that a propagated revision revises applies to the propagated revision by that `revise`, and the propagated revision has no `sign` yet, so `praxis work` runs each of those machines on it.

Two programs, which `make install` puts in `$PREFIX/libexec/praxis/`, run the strategy, one for each loop: `propagate-claim` writes the propagated revisions, and then `propagate-revise` writes their `revise` actions. [The command line](21-command-line.md#propagate-claim-and-propagate-revise) gives their options:

```sh
praxis claim "The fleet has 10 nodes"
praxis revise px-10 --revises px-1
$PREFIX/libexec/praxis/propagate-claim
$PREFIX/libexec/praxis/propagate-revise
praxis work
```

Until propagation runs, a claim that was derived through the revised claim is no longer derived and is not accepted. So a strategy that has not run leaves work to do, and never a false acceptance.

A propagated revision with the revision as its conclusion states that the same premises give the revision, and a machine proves that or does not. Where a machine does not prove a propagated revision, an agent writes a revision of its conclusion, as "capacity is 10,000" revises "capacity is 100,000" in [The fleet sample](24-fleet.md#the-change-step-by-step), and the change continues to the next claim. The change has ended when no unsigned assignment among the current claims has every premise of its claim accepted.

## A claim about code as the code changes

A claim about code has as its premise the commit at which a machine proved the claim, so a new commit makes the claim work to do again. The claim "In the repository at `/path/to/praxis`, the function `run` takes a lease" is the conclusion of a claim with premises whose one premise is commit A, stated as the bytes that git hashes for the commit. The commit's machine, which proves a commit that one key signed, runs on the premise, and `git-entails` runs on the claim with premises. [Git](11-git.md) covers both machines.

| Event | Actions written | Is the claim about `run` derived? |
|---|---|---|
| The commit's machine proves the premise, and `git-entails` proves the claim with premises | Two `sign` actions | Yes |
| Master moves to commit B, git's hook writes commit B as a revision of commit A, and propagation writes the propagated revision of the claim with premises, with the new premise | A `claim` and a `revise` for the premise; a `claim` and a `revise` for the propagated revision | Yes, from commit A, until the new premise is accepted |
| The commit's machine proves the new premise | A `sign` action | No: commit A's claim is revised, and the new claim with premises has no `sign` |
| `git-entails` proves the new claim with premises | A `sign` action | Yes |

The `sign` actions on commit A stay in the log.

## What a change made worse

SPEC's diff is "the claims that are worse in one view than in another: claims no longer accepted, and claims newly in a contradiction". `praxis diff` prints each such claim with its reason, its cause, and its provenance, and exits 1 when it prints any. Give it the last action before the change, and it compares the store at that action with the store now:

```sh
praxis diff <action>
```

```text
Capacity is 100,000
  no longer derived
  cause: The fleet has 10 nodes
  provenance: The fleet has 100 nodes (accepted by 09049738) · px-3 (accepted by 09049738)
```

The provenance lists each claim under the one printed, down to the claims that have a `sign` of exit 0 that counts in your view, and names the machine of each such `sign`. A claim with premises appears as its number in the store. When nothing is made worse, `praxis diff` prints `nothing made worse` and exits 0. [The command line](21-command-line.md#reading) lists the forms of `praxis diff`, and [the fleet sample](24-fleet.md) shows one from start to end.
