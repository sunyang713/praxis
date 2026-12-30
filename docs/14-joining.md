# Where a new claim joins

A new claim joins a store's claims through claims that a machine proves: as what a claim implies, as what implies a claim, or under a NOT with a claim, where a NOT is a claim with premises and no conclusion, which states that its premises are not all true. To find how a new claim c relates to a claim d, an agent pairs them: it writes three claims, makes them goals, and runs the loop of work, which runs the agent's assigned machines on each. The claims among them that a machine proves connect c to d. Pairing is a strategy of the loop of claiming, as [The two loops](13-four-loops.md#the-loop-of-claiming) describes.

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

Where no machine proves any of the three, no machine has found a relation between c and d. The three claims stay in the store, and c stays in the store whether or not it joins any claim.

Writing the three claims for c and each claim of the store is the thorough check of where c joins, and the slow one. Written for every two claims with no premises, it is level 2, the level of pairs. The fast check is [one NOT of c and the whole store](16-search.md#a-new-claim-against-the-whole-store), which finds whether c conflicts with the store's claims in one check, is halved down to the claims that conflict, and finds no claim that c implies or that implies c. Which check an agent runs, and when, is the agent's choice.

## The commands

Pair c with each claim with no premises that your named view does not set aside. List those claims:

```sh
praxis query '(minus (minus * (image (converse premise) *)) aside)'
```

A document on which the what-if key signed exit 0 can be left out, so that the document's propositions are paired in its place. The named view `what-if` trusts the what-if key, so list the claims there, and put the what-if key, the 64 digits that `praxis key --public what-if` prints, in place of `<the what-if key>`:

```sh
praxis query --view what-if '(minus (minus (minus * (image (converse premise) *)) aside) (image (converse accept) "<the what-if key>"))'
```

For each claim d in the list, write the three claims with your key, make them goals, run the work, and run `solver` on the NOT as a second check. Writing a claim signs exit 0 on it, so each of the three is accepted at once in every view that trusts your key. Before any machine runs, your own named view reads d as implying c, c as implying d, and, where it accepts both c and d, the two as in a contradiction. A machine that does not prove one of the three leaves that claim contested in your view and still accepted. A view that does not trust your key, such as the named view `search`, which trusts the key of `solver` alone, accepts each of the three only on a machine's proof:

```sh
praxis claim --key me --premise <d> --conclusion <c>
praxis claim --key me --premise <c> --conclusion <d>
praxis claim --key me --premise <c> --premise <d>
praxis view goal <each of the three>
praxis work
praxis work --view search <the NOT>
```

`praxis work` runs each of your assigned machines on each of the three claims, and `praxis work --view search <the NOT>` runs `solver`, the assigned machine of the named view `search` that [the search](16-search.md#the-searchs-named-view) sets up, on the NOT and signs its exit with the key of `solver`. Of the machines `git-entails` and `entails`, which the skill `praxis-work` assigns, `entails` checks each of the three claims, and `git-entails` runs on none of them, since its query selects the claims with a commit among their premises. One new claim in a store of n claims takes 3n claims and 4n runs of a machine that asks a model, at about five seconds a run with the starter machines. Each of m new claims is also paired with each other new claim, so m new claims take three claims for each of m × n + m × (m − 1) / 2 pairs; write them with a shell loop, and run `praxis work` on them in the background. The skill `praxis-ingest` runs the one NOT first, and writes the pairs' claims where the person chooses the thorough check. The program `level` writes the same claims for every pair at once.

## Reading what joined

| To read | Query |
|---|---|
| What c implies, and what implies c | `(intersect accepted (union (image (converse premise) "<c>") (image (converse conclusion) "<c>")))` |
| What c cannot be true with | `contradiction`, once c and d are both accepted |
| Where two machines disagree on a NOT | `contested`, in a named view that trusts both machines' keys |

A NOT of two states that two claims are not both true. Some claims cannot all be true though every two of them can, and [the search](16-search.md) finds such claims.
