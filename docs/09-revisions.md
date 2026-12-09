# Revisions

A claim never changes once it is written, because its id is the hash of its bytes. A change is a revision: a new claim, and a `revise` action that names the new claim and each claim that it revises. The revision starts work. Each claim that names a revised claim as a premise is built again with the revision in that premise's place, and the machines assigned to the earlier claim run on the claim built again. `praxis diff` then prints what the change made worse: the claims no longer accepted, and the claims newly in a contradiction. [SPEC's section on truth over time](../SPEC.md#truth-over-time) states the whole design.

```mermaid
flowchart LR
  subgraph before["Before the revision"]
    n1["The fleet has 100 nodes"] --> k1(["{fleet size, load per node} ⇒ capacity"])
    p1["Each node serves 1,000 requests a second"] --> k1
    k1 --> c1["Capacity is 100,000"]
  end
  subgraph after["After the revision and its work"]
    n2["The fleet has 10 nodes"] --> k2(["built again: not proved"])
    p2["Each node serves 1,000 requests a second"] --> k2
    k2 -.-> c2["Capacity is 100,000: no longer follows"]
  end
  n1 -. "revised by" .-> n2
```

The two halves show one store before and after "the fleet has 10 nodes" revises "the fleet has 100 nodes". The claim with premises is built again with the new fleet size, a calculator does not prove the claim built again, and the capacity no longer follows. A dashed arrow is a revision or a conclusion that does not follow.

## Writing a revision

Write a revision with `praxis revise`, and name each claim that it revises after `--revises`:

```sh
praxis revise "The fleet has 10 nodes" --revises px-1
```

A revision of a claim with premises takes `--premise` and `--conclusion` as `praxis claim` does. A machine's revision, which carries the earlier machine's assignments to the new machine, is in [Machines](05-machines.md#a-changed-machine).

## Revised and current

A claim that a revision revises is revised, and a claim that is not revised is current. The reading that `praxis query` and the TUI show is among the current claims.

| Case | Reading |
|---|---|
| The earlier claim is not accepted | The earlier claim reads revised as soon as the revision is written |
| The earlier claim is accepted | The earlier claim stays current until the revision is accepted, and until then the revision is a candidate beside the earlier claim |
| Two revisions of one claim, written apart | Both revisions are current, and a later claim that revises both joins them |

Restating an earlier claim gives that earlier claim, because the same bytes are the same claim, so a restatement leaves the later claim current. To go back so that the later claim reads revised, write a new claim that names its own version, such as "the fleet has 100 nodes under scaling order 12".

The earlier claim keeps every accept it had. Accepted among every claim, `(accepted *)`, reads no revision, so that reading never shrinks as actions are added, while the reading among the current claims follows the revisions.

## The work a revision starts

In the write of a revision, each claim that names a revised claim as a premise, and that no claim revises, is built again: a new claim with the revision in that premise's place, the same conclusion, and a `revise` action in which the new claim revises the claim it was built from. Every assignment of the claim it was built from applies to the claim built again, which has no `sign` yet, so `praxis work` runs each of those machines on it.

A revision of a conclusion starts the same work one claim further on. Write that revision when a machine does not prove a claim built again, as "capacity is 10,000" revises "capacity is 100,000" in [A change in the fleet](20-change.md). The change has ended when no unsigned assignment among the current claims has every premise of its claim accepted.

## A claim about code as the code changes

A claim about code has as its premise the commit at which a machine proved the claim, so a new commit makes the claim work to do again. The claim "In the repository at `/path/to/praxis`, the function `run` takes a lease" is the conclusion of a claim with premises whose one premise is commit A, stated as the bytes that git hashes for the commit. The commit's machine, which proves a commit that one key signed, runs on the premise, and `git-entails` runs on the claim with premises. [Git](13-git.md) covers both machines.

| Event | Actions written | Does the claim about `run` follow? |
|---|---|---|
| The commit's machine proves the premise, and `git-entails` proves the claim with premises | Two `sign` actions | Yes |
| Master moves to commit B, and git's hook writes commit B as a revision of commit A | `revise` actions for the premise and for the claim with premises, which is built again with the new premise | Yes, from commit A, until the new premise is accepted |
| The commit's machine proves the new premise | A `sign` action | No: commit A's claim is revised, and the new claim with premises has no `sign` |
| `git-entails` proves the new claim with premises | A `sign` action | Yes |

The `sign` actions on commit A stay in the log.

## What a change made worse

SPEC's diff is "the claims that one reconciliation reads worse than another: claims no longer accepted, and claims newly in a contradiction." `praxis diff` prints each such claim with its reason, its cause, and its provenance, and exits 1 when it prints any. Give it the last action before the change, and it compares the store at that action with the store now:

```sh
praxis diff <action>
```

```text
Capacity is 100,000
  no longer follows
  cause: The fleet has 10 nodes
  provenance: The fleet has 100 nodes (accepted by 09049738) · px-3 (accepted by 09049738)
```

The provenance lists each claim under the one printed, down to the claims with an accept, a `sign` of exit 0 that counts in the tag, and names the machine of each accept. A claim with premises appears as its number in the store. When nothing is made worse, `praxis diff` prints `nothing made worse` and exits 0. [The command line](18-command-line.md#reading) lists the forms of `praxis diff`, and [the fleet sample](19-fleet.md) shows one from start to end.
