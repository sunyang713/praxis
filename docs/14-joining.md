# Where a new claim joins

A new claim joins a store's claims through claims that a machine proves: as what a claim implies, as what implies a claim, or under a NOT with a claim, where a NOT is a claim with premises and no conclusion, which states that its premises are not all true. To find how a new claim c relates to a claim d, an agent pairs them: it writes three claims, and each machine assigned to them, a program that runs on a claim and proves the claim or does not, runs on them. The claims among them that a machine proves connect c to d. SPEC's section [Where a claim joins](../SPEC.md#where-a-claim-joins) states the rule.

```mermaid
flowchart BT
  accTitle: The three claims that pair a new claim with a claim of the store
  C["c, the new claim"]
  D["d, a claim in the store"]
  G1(["{d} ⇒ c"])
  G2(["{c} ⇒ d"])
  N{{"NOT {c, d}"}}
  D --> G1 --> C
  C --> G2 --> D
  C --> N
  D --> N
```

A rectangle is a claim with a statement, a rounded box is a claim with premises and a conclusion, and the hexagon is a NOT. Each arrow points from a premise to the claim that names it, or from a claim with premises to its conclusion. The diagram is drawn by hand.

| Claim | States | When a machine proves it |
|---|---|---|
| `{d} ⇒ c` | d implies c | c is derived wherever d is accepted |
| `{c} ⇒ d` | c implies d | d is derived wherever c is accepted; with the first, the two are equivalent |
| `NOT {c, d}` | c and d are not both true | where both are accepted, both are in a contradiction |

Where no machine proves any of the three, no machine has found a relation between c and d. A claim is written before any claim names it, so a claim that joins no claim of the store stays written, and the three claims that pair it with each claim of the store stay not accepted.

Writing the three claims for c and each claim of the store is the thorough check of where c joins, and the slow one. Written for every two current claims with no premises, it is level 2, the level of pairs. The fast check is [one NOT of c and the whole store](16-search.md#a-new-claim-against-the-whole-store), which finds whether c conflicts with the store's claims in two runs, is halved down to the claims that conflict, and finds no claim that c implies or that implies c. Which check an agent runs, and when, is the agent's choice, as SPEC's [The agent's own choices](../SPEC.md#the-agents-own-choices) states.

## The commands

Pair c with each current claim with no premises. The commands below also leave out a document, a claim assigned to the what-if machine, the machine that proves every claim it runs on. No claim has a type, so leaving the document out is a narrowing, the agent's choice, and the document's propositions are paired instead. List the claims to pair c with:

```sh
praxis query '(minus (minus current (image (converse premise) *)) (image (converse assignment) "<what-if hash>"))'
```

In place of `<what-if hash>`, put the what-if machine's hash, which `shasum -a 256 $PREFIX/libexec/praxis/what-if` prints.

For each claim d in that list, write the three claims, assign `entails` to each of them and `solver` to the NOT, and run the machines:

```sh
praxis claim --premise <d> --conclusion <c>
praxis claim --premise <c> --conclusion <d>
praxis claim --premise <c> --premise <d>
praxis assign <each of the three> $PREFIX/libexec/praxis/entails
praxis assign <the NOT> $PREFIX/libexec/praxis/solver
praxis work
```

One new claim in a store of n claims takes 3n claims and 4n runs, at about five seconds a run with the starter machines. Each of m new claims is also paired with each other new claim, so m new claims take three claims for each of m × n + m × (m − 1) / 2 pairs; write them with a shell loop, and run `praxis work` on them in the background. The skills `praxis-write` and `praxis-ingest` run the one NOT first, and write the pairs' claims where the person chooses the thorough check. A strategy for a level writes the same claims for every pair at once.

## Reading what joined

| To read | Query |
|---|---|
| What c implies, and what implies c | `(intersect accepted (union (image (converse premise) "<c>") (image (converse conclusion) "<c>")))` |
| What c cannot be true with | `contradiction`, once c and d are both accepted |
| Where `entails` and `solver` disagree on a NOT | `contested` |

A NOT of two states that two claims are not both true. Some claims cannot all be true though every two of them can, and [the search](16-search.md) finds such claims.
