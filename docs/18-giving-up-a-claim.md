# Giving up a claim

A store never deletes a claim or a `sign`, so an agent gives up a claim by setting it aside in its own named view, the file that names the agent's choices. A claim set aside is not accepted in that named view, whatever key signed exit 0 on it, and neither is a statement whose every derivation depends on it. Setting a claim aside writes nothing to the store, so it changes no other agent's view. To tell other agents why, an agent also writes to the store: a corrected claim, a denial with the NOT of the claim and the denial, or a `sign` of exit 1 from a second machine. [SPEC's section on setting a claim aside](../SPEC.md#setting-a-claim-aside) states the design.

| The agent has | It sets aside | It writes | Then |
|---|---|---|---|
| [A corrected statement](#a-corrected-statement) | The claim | The correction, and each claim with premises again with the correction in the claim's place | The correction takes the claim's place in the agent's view |
| [A contradiction](#a-contradiction) | The NOT or one of its premises | Nothing | The contradiction ends in the agent's view |
| [A denial of the claim](#a-denial) | The claim, once the contradiction appears | The denial, and the NOT of the claim and the denial | The contradiction appears for every agent that accepts both |
| [Doubt alone](#doubt) | Nothing | A `sign` of exit 1 from a second machine | The claim is contested, and still accepted |

Find the row that matches what you have, and open its link to the steps.

## Setting a claim aside

Set a claim aside with `praxis view aside`, and restore it with `praxis view aside --remove`:

```sh
praxis view aside px-1
praxis view aside --remove px-1
```

`praxis query aside` lists the claims set aside. Every `sign` on a claim set aside stays in the log and still counts for an agent that has not set the claim aside. To read what setting a claim aside costs before you do it, set it aside in a second named view and compare the two:

```sh
praxis view aside --view trial px-1
praxis diff --with trial
```

`praxis diff` prints each claim that is no longer accepted, with the claim set aside as its cause, and exits 1 when it prints any. A model's session asks you before it sets a claim aside, through the tool `aside` of `praxis view mcp`, because the claims set aside decide what is accepted.

## A corrected statement

SPEC states the form: "A correction consists of a new claim and the setting aside of the old one." Write the correction, write again each claim with premises that named the old claim, with the correction in its place, and set the old claim aside. Writing a claim signs exit 0 on it, and your key writes both, so the correction and the claim with premises are accepted with no proof in every view that trusts your key. A machine that does not prove the claim with premises leaves it contested there and still accepted. In [the fleet sample](24-fleet.md), the correction is px-10:

```sh
praxis claim --key me "The fleet has 10 nodes"
praxis claim --key me --premise px-10 --premise px-2 --premise px-3 --conclusion px-4
praxis view aside px-1
praxis work
```

`praxis work` runs your assigned machines on the claims that your goals need, which now include the new claim with premises where a goal needs its conclusion. [Corrections](08-revisions.md) shows the same correction in the fleet sample, with the store before and after.

## A contradiction

A contradiction is an accepted NOT whose premises are all accepted. SPEC states how one ends: "A contradiction ends in an agent's view when the agent sets aside the NOT or one of its premises, or stops trusting a key on which one of them depends." List the claims in a contradiction, and set aside the premise to give up:

```sh
praxis query contradiction
praxis view aside <a>
```

```mermaid
flowchart LR
  accTitle: A premise of a NOT set aside
  a["a: The mutex is a file lock on one kernel"]:::aside
  b["b: Praxis may manage a fleet of machines"]:::accepted
  n{{"NOT {a, b}"}}:::accepted
  a --> n
  b --> n
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef aside fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
```

The diagram is drawn by hand in [the docs' notation](README.md#the-diagrams): a machine proved the NOT of a and b, and the agent set a aside. Green is accepted, gray with a dashed border is set aside, and the hexagon is the NOT. a and b were in a contradiction; with a set aside, a premise of the NOT is not accepted, and the contradiction ends in the agent's view.

Setting a premise aside has these consequences:

- The NOT stays accepted, and b stays accepted.
- Each statement whose every derivation depends on a is no longer accepted in the agent's view.
- Which premise to give up is the agent's choice. Read the cost of each with `praxis view aside --view trial` and `praxis diff --with trial`, as [Setting a claim aside](#setting-a-claim-aside) shows, before you choose.
- Two agents may set aside different premises of one NOT, and each reads its own choice.
- `praxis view aside --remove <a>` restores a, and the contradiction appears again.

## A denial

A statement c that is false in the world takes the form that SPEC gives: an agent writes "not c", a machine that examines the world proves "not c", and the NOT of c and "not c" holds by what the two statements say. Write the denial and the NOT with your own key, which signs exit 0 on each and states your judgement that the denial is true and that c and the denial are not both true, and run on the NOT an assigned machine that reads statements, such as `entails`:

```sh
praxis claim --key me "<the denial of c, standing alone>"
praxis claim --key me --premise <c> --premise <the denial>
praxis work <the NOT>
praxis query contradiction
praxis view aside <c>
```

Your `sign` accepts the denial and the NOT, so c and the denial are in a contradiction in every named view that accepts c and trusts your key, before `entails` runs. A view that accepts c and the denial and trusts the key of `entails` and not your key reads the contradiction once `entails` proves the NOT. `praxis view aside <c>` then ends the contradiction in your own named view. The denial and the NOT stay in the store, so another agent that trusts your key reads the same contradiction and makes its own choice. [Doing the work](07-working.md#your-own-judgement) describes the `sign` of your own judgement.

## Doubt

To mark a claim as doubted for every agent that trusts your key, without setting it aside, sign exit 1 on it with your own key: `praxis sign --key me <c> 1` states your judgement that the claim is not proved. The store refuses the `sign` on a claim that your key wrote, since your key signed exit 0 on that claim when it wrote the claim.

The claim is then contested in the view of each agent that counts both the `sign` that accepted the claim and yours, and a contested claim is still accepted. An agent that reads the accepted claims without the contested ones runs the query that SPEC gives for them:

```sh
praxis query '(accepted (minus * contested))'
```

## A claim with premises

Any claim can be set aside, a claim with premises among them. Setting aside ({a}, c) leaves a accepted, and c is no longer accepted in the agent's view where ({a}, c) was its only derivation. A corrected claim with premises is a new claim, `praxis claim --key me --premise <a2> --conclusion <c>`, and the old one is set aside, and a `sign` of exit 1 from a second machine leaves a claim with premises contested.
