# Setting a claim against the store

A new claim joins a store's claims only through claims a machine proves: as what a claim gives, as what gives a claim, or under a NOT with a claim. Setting a new claim c against a claim d writes three claims and assigns a machine to each, and those the machine proves are how c joins d. SPEC's section [Where a claim joins](../../SPEC.md#where-a-claim-joins) states the rule.

```mermaid
flowchart BT
  C["c, the new claim"]
  D["d, a claim the store holds"]
  G1(["{d} ⇒ c"])
  G2(["{c} ⇒ d"])
  N(["NOT {c, d}"])
  D --> G1 --> C
  C --> G2 --> D
  C --> N
  D --> N
```

| Claim | States | Proved, it means |
|---|---|---|
| `{d} ⇒ c` | d gives c | c follows wherever d is accepted |
| `{c} ⇒ d` | c gives d | d follows wherever c is accepted; with the first, the two are equivalent |
| `NOT {c, d}` | c and d are not both true | where both are accepted, both are in a contradiction |

Where no machine proves any of the three, c and d share nothing. A claim must be written before a claim can name it, so a claim that joins nothing stays written, and the three claims that set it against each other claim stay not accepted.

## The commands

The claims to set c against are the current claims with no premises, other than documents, which are the claims assigned to the what-if machine:

```sh
praxis query '(minus (minus current (image (converse premise) *)) (image (converse assignment) "<what-if hash>"))'
```

`shasum -a 256 $PREFIX/libexec/praxis/what-if` prints the what-if machine's hash.

For each claim d in that list:

```sh
praxis claim --premise <d> --conclusion <c>
praxis claim --premise <c> --conclusion <d>
praxis claim --premise <c> --premise <d>
praxis assign <each of the three> $PREFIX/libexec/praxis/entails
praxis assign <the NOT> $PREFIX/libexec/praxis/solver
praxis work
```

A store of n claims takes 3n claims and 4n runs for one new claim, and m new claims take three claims for each of m × n + m × (m − 1) / 2 pairs, so a shell loop writes them. The plugin's skill `write` sets each claim a session writes against the store, and the skill `ingest` sets each proposition of a document.

## Reading what joined

| To read | Query |
|---|---|
| What c gives, and what gives c | `(intersect accepted (union (image (converse premise) "<c>") (image (converse conclusion) "<c>")))` |
| What c cannot stand with | `contradiction`, once c and d are both accepted |
| Where `entails` and `solver` disagree on a NOT | `contested` |

A NOT of two finds a pair that cannot stand together. Claims that cannot all hold though every two of them can are found by [the search](search.md).
