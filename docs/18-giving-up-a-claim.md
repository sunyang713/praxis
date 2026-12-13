# Giving up a claim

A store never deletes a claim or a `sign`, so to give up a claim, an agent writes something new: a revision of the claim, or a `sign` of exit 1 by a second machine. This page lists the four ways as recipes. A revision counts once it is accepted, or at once when the claim that it revises is not accepted, and the claim is then revised and no longer among the current claims. A `sign` of exit 1 leaves the claim contested, and a contested claim is still accepted. [SPEC's section of the same name](../SPEC.md#giving-up-a-claim) states the design.

| The agent has | It writes | Then |
|---|---|---|
| [A corrected statement](#a-corrected-statement) | The correction, as a revision of the claim | The claim is revised once the correction is accepted |
| [An accepted NOT that names the claim among its premises](#a-not-that-revises-one-of-its-premises) | A `revise` in which the NOT revises that premise | The claim is revised, and nothing takes its place |
| [A denial of the claim, or doubt alone](#a-denial-or-doubt-alone) | A statement of the denial or of the doubt, as a revision of the claim | The claim is revised once that statement is accepted |
| [Doubt, and no wish to decide for other agents](#doubt-with-no-decision-for-other-agents) | A `sign` of exit 1 on the claim, by another machine | The claim is contested, and still accepted |

Find the row that matches what you have, and open its link to the steps.

## A corrected statement

Write the correction as a claim with `praxis claim`, which prints the correction's id, then a `revise` in which the correction revises the claim, and run the work:

```sh
praxis claim "The fleet has 10 nodes"
praxis revise <the correction> --revises px-1
praxis work
```

Every assignment of the claim applies to the correction, so `praxis work` runs the same machines on it. Once a machine that you trust proves the correction, the claim is revised. The correction then propagates to each claim that named the claim, as [Revisions](08-revisions.md#the-work-a-revision-starts) describes: the programs [`propagate-claim` and `propagate-revise`](21-command-line.md#propagate-claim-and-propagate-revise) write each propagated revision with the correction in the claim's place, and the machines of the claim that it revises run on it.

## A NOT that revises one of its premises

If a NOT of the claim and other claims is accepted, as it is in a contradiction, write a `revise` in which the NOT revises the premise to give up. The NOT is the revision, so name the NOT first, and the premise after `--revises`:

```sh
praxis revise <the NOT> --revises <a>
```

```mermaid
flowchart LR
  accTitle: A NOT that revises one of its own premises
  a["a: The mutex is a file lock on one kernel"]:::revised
  b["b: Praxis may manage a fleet of machines"]:::accepted
  n{{"NOT {a, b}"}}:::accepted
  a --> n
  b --> n
  a -. revised by .-> n
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef revised fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
```

The diagram is drawn by hand in [the docs' notation](README.md#the-diagrams): a machine proved the NOT of a and b, and the agent whose key signs the `revise` chose a as the premise to give up. Green is accepted, gray with a dashed border is revised, the hexagon is the NOT, and the dotted arrow points from the revised claim to the claim that revises it. a and b were in a contradiction; with a revised, the NOT has a premise outside the current claims, and the contradiction among the current claims ends.

The NOT is already in the store, so the command writes the `revise` alone, and `propagate-claim` writes no propagated revision for it. The usual rule for a revision applies: the revision counts once the NOT is in `(accepted *)`, so a machine proves the NOT first, and which premise is given up is the choice of the agent whose key signs the `revise`. Where a revision is a NOT that names the revised claim among its premises, the revision does not propagate, since nothing takes the premise's place, and the claims that named the premise conclude nothing.

A NOT with one premise, c, is SPEC's refutation of c: the claim whose only premise is c and which has no conclusion. To give up c by its refutation, write the refutation, assign a machine that can find the claim untrue, run the work, and once the machine proves it, write the `revise`:

```sh
praxis claim --premise <c>
praxis assign <the NOT> <machine>
praxis work
praxis revise <the NOT> --revises <c>
```

A NOT that revises one of its premises has these consequences:

- The assignments of the premise apply to the NOT, as they do to any revision. So a machine that proved the premise runs on the NOT, and where that machine does not prove the NOT, the NOT is contested.
- A later correction of the premise propagates to the NOT as to any claim that names the premise, and the NOT's machines run on the NOT's propagated revision.
- The choice stands until an agent undoes it. When another premise of the NOT is revised and its revision no longer conflicts, the premise given up stays revised. A `revise` in which that premise revises the NOT makes each a revision of the other, and both are current again.
- Two agents may give up different premises of one NOT, and an agent that trusts both keys reads both premises as revised.
- An agent may give up a premise of an accepted NOT before the NOT's other premises are accepted.
- `(accepted *)` reads no revision, so it is unchanged, and so is a merge of two stores.

To undo the choice, write a `revise` in which the premise given up revises the NOT. The premise is already in the store, so name it as the revision:

```sh
praxis revise <a> --revises <the NOT>
```

## A denial, or doubt alone

Write a statement of the denial, or of the doubt, as a claim, then a `revise` in which the statement revises the claim, and have a machine that you trust prove it, such as your own machine, which asks you:

```sh
praxis claim "<the denial or the doubt, standing alone>"
praxis revise <the statement> --revises <c>
praxis work
```

A statement of denial, such as "c is not so", is a separate claim from the NOT of c, since the graph does not read statements. Written as a revision of c, the statement propagates to each claim that named c: the propagated revision names the statement in c's place, and the claim's machines run on it. The assignments of c apply to the statement too, so each machine that proved c runs on the denial, and where you trust that machine, its exit on the denial counts. [Doing the work](07-working.md#proving-a-claim-yourself) lists the steps to assign your own machine to a claim.

## Doubt, with no decision for other agents

To mark a claim without giving it up for any agent that trusts your key, assign a second machine to the claim, such as your own machine, and sign exit 1 on it: answer `no` when `praxis work` asks.

The claim is then contested in the view of each agent that trusts both machines and both keys, and a contested claim is still accepted. An agent that wants to set aside every contested claim reads the accepted claims among the current claims that are not contested:

```sh
praxis query '(accepted (minus current contested))'
```

## A claim with premises

A claim with premises, such as ({a}, c), is given up in the same ways except the second:

- A corrected claim with premises revises it: `praxis claim --premise <a2> --conclusion <c>`, then `praxis revise <the corrected claim> --revises <the claim>`.
- A statement of denial or of doubt revises it. Where no claim names it as a premise, as no claim of a level does, the revision propagates to no claim.
- A `sign` of exit 1 by a second machine leaves it contested.

No level writes a NOT of a claim with premises, and a machine run on such a NOT would read no statement for that premise, since a claim with premises has no statement. [Levels and strategies](15-levels-and-strategies.md#what-is-true-of-a-level) states the case of a statement about what implies what.
