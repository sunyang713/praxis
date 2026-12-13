# The search for a NOT of three or more

A NOT, a claim with premises and no conclusion, states that its premises are not all true, and a NOT of two states that two claims are not both true. Some claims cannot all be true though every two of them can, such as "every deploy to production needs two approvals", "a rollback is a deploy to production", and "a rollback needs no approval", and only a NOT of the three states their conflict. The agent that searches writes one NOT over many claims. Where a machine proves that NOT, the agent halves the NOT's premises to a smaller NOT, then assigns that NOT under the person's key. The search is a narrowing: it writes fewer claims than a level, it writes NOTs only, and nothing checks what it left. [Levels and strategies](15-levels-and-strategies.md#narrowings) compares the two.

```mermaid
flowchart LR
  accTitle: The search, from one NOT over many claims to a smaller NOT
  A{{"NOT over every claim, under the search's key"}}
  H{{"NOTs of halves, under the search's key"}}
  M{{"the NOT found, under the person's key"}}
  P["the premises of the NOT found: in a contradiction"]:::contradiction
  A -->|"proved, so halved into"| H
  H -->|"halving ends at"| M
  P --> M
  classDef contradiction fill:#f8d7da,stroke:#c0392b,stroke-width:3px,color:#000
```

Each hexagon is a NOT. Once a machine proves the NOT found under the person's key, its premises, red with a thick border, are in a contradiction in the named view `what-if`. The diagram is drawn by hand.

SPEC states the halving's bound and its condition in [The agent's own choices](../SPEC.md#the-agents-own-choices): "Halving the premises of a NOT accepted there finds a smaller NOT in at most 2k·log₂(n/k) + 2k runs for n premises and a NOT found of k premises", and "No premise can be left out of the NOT found only where the machine proves every NOT that is true".

## The search's key

A NOT accepted with every premise accepted puts each of its premises in a contradiction. A proved NOT over every proposition of a document would put every proposition in a contradiction and hide the few propositions that conflict. Sign the search's assignments and `sign` actions, the actions that record each run's exit, with a key kept for the search, and trust that key in the named view `search` alone, as you trust a what-if's key only in the named view `what-if`. Create the key and the named view once, beside your named views in `~/.config/praxis/`, so that the key's private half stays out of every project folder and out of every repository:

```sh
mkdir -p ~/.config/praxis
ssh-keygen -q -t ed25519 -N '' -C 'praxis search' -f ~/.config/praxis/search-key
praxis trust --view search $PREFIX/libexec/praxis/what-if $PREFIX/libexec/praxis/entails $PREFIX/libexec/praxis/solver ~/.config/praxis/search-key.pub
```

A new named view trusts the person's key and the person's machine from the start, so the document is accepted in `search` as it is in `what-if`, and the search's NOTs count there as well.

## A check

To check a set of claims, write the claims' NOT under the search's key, assign `solver` and `entails` to the NOT, run the two machines, and read whether the NOT is accepted in the named view `search`:

```sh
praxis claim --key ~/.config/praxis/search-key --premise <x1> --premise <x2> ...
praxis assign --key ~/.config/praxis/search-key <the NOT> $PREFIX/libexec/praxis/solver
praxis assign --key ~/.config/praxis/search-key <the NOT> $PREFIX/libexec/praxis/entails
praxis work --key ~/.config/praxis/search-key --view search '"<the NOT>"'
praxis query --view search '(intersect accepted "<the NOT>")'
```

The check passes when the last command prints the NOT. When `solver` proves a NOT, `solver`'s trace lists the premises in `z3`'s unsat core, a set that `z3` reduced and that cannot all be true. Check exactly those premises first, and the halving starts from a few claims in place of all of them.

## Halving

Halving is Junker's QuickXplain [1]. With a checker that proves every NOT that is true, `find(B, C)` returns the claims of C that, with the claims B, make a NOT from which no claim can be left out:

1. If the caller added claims to B and the check of B passes, return no claims.
2. If C contains one claim, return that claim.
3. Split C into a first half C1 and a second half C2.
4. Let D2 be `find(B and C1, C2)`.
5. Let D1 be `find(B and D2, C1)`.
6. Return D1 and D2.

`find(no claims, the claims of the proved NOT)` returns a smaller NOT. Junker states the condition: "we assume that the consistency checker is complete" (p. 169), and with "a correct, but incomplete method ... it always returns a conflict, but not necessarily a minimal one" (p. 171). A Praxis machine is at best such a checker, since exit 1 states only that the machine did not prove the claim. A machine that does not prove the first check's NOT, with every premise, ends the search with nothing found, though it proves the NOT of two of them. Where the checker is complete, the NOT found is minimal, and a minimal NOT can still contain more claims than the smallest conflict among the same claims. Each call makes at most one check, so a NOT of k claims among n takes at most 2k·log₂(n/k) + 2k checks, compared with the n checks of leaving out one claim at a time.

## On the sample's document

The deploy policy in [`sample/`](../sample), with the two propositions added that the policy's completeness check names, states that every deploy to production needs two approvals (A), that a rollback is a deploy to production (R), and that a rollback needs no approval (N), among six other propositions. Every two of A, R, and N can be true together, and among the NOTs of pairs the machines prove only the NOT of the weekday rule and the Saturday deploy. The session that ran the search left out the weekday rule, one claim of that proved NOT, and checked the other eight propositions:

| Check | Claims | `entails` | `solver` | Passes |
|---|---|---|---|---|
| 1 | All eight | proved | not proved | yes |
| 2 | A, R, N, and the Saturday deploy | proved | not proved | yes |
| 3 | A and R, the pair's NOT, already run | not proved | not proved | no |
| 4 | A, R, and N | proved | not proved | yes |
| 5 | N alone | not proved | not proved | no |
| 6 | A and N, the pair's NOT, already run | not proved | not proved | no |
| 7 | R and N, the pair's NOT, already run | not proved | not proved | no |

Halving returned A, R, and N in seven checks. Three of the seven were NOTs of pairs that pairing the propositions had already run, so four checks were new runs. `solver` proved none of the seven NOTs. `solver`'s translation, which is faithful to the words, states each rule for every rollback, and `z3` satisfies all three rules in a world with no rollback. `entails` reads a policy for rollbacks as a policy under which rollbacks happen, and proved the NOT. So one trusted machine proved the NOT found and the other did not, and the NOT is contested, and [Two machines on one claim](19-two-machines.md) shows how to read a contested NOT.

## The next conflict

Assign the NOT found to `solver` and to `entails` under the person's key, with `praxis assign <the NOT> <solver>` and `praxis assign <the NOT> <entails>`, and run `praxis work --view what-if`. Where a machine proves the NOT, the NOT's claims are in a contradiction in the named view `what-if`. To find a next conflict, leave out one claim of that NOT and check the remaining claims. On the sample, the search without N found A, R, and the proposition that a rollback needs no approval because speed matters most when something is broken, in nine checks, seven of them new. Without that proposition as well, the check of the remaining claims did not pass, and the search ended. SPEC states what the search run again finds: "The search run again without one premise of each NOT found finds a next NOT, and not every one." Junker's own search branches on each constraint left out (p. 171), and with a machine that misses, a branch can miss too. A missed conflict leaves a NOT unwritten and makes no claim accepted, and only a level writes the NOT of every set of its size.

## A new claim against the whole store

The search also checks one new claim c against every claim in the store, as a person compares a new fact with everything the person knows at once and looks closer only where something seems wrong. Check the NOT of c and every current claim with no premises, other than a document, as [A check](#a-check) defines it. If the check does not pass, neither machine found a conflict, in two runs. If it passes, halve, with c in every half: `find(c, the store's claims)` returns the claims that make a smaller NOT with c, and the NOT of c and those claims is the conflict to assign under the person's key.

```vega
{
 "$schema": "https://vega.github.io/schema/vega/v5.json",
 "description": "The runs of one machine to check a new claim c against n claims, by pairing and by the search",
 "width": 480, "height": 280, "padding": 5,
 "data": [{"name": "table", "values": [
  {"n": 8, "way": "pairing", "runs": 24},
  {"n": 16, "way": "pairing", "runs": 48},
  {"n": 32, "way": "pairing", "runs": 96},
  {"n": 64, "way": "pairing", "runs": 192},
  {"n": 128, "way": "pairing", "runs": 384},
  {"n": 256, "way": "pairing", "runs": 768},
  {"n": 512, "way": "pairing", "runs": 1536},
  {"n": 1024, "way": "pairing", "runs": 3072},
  {"n": 8, "way": "search, a conflict found", "runs": 13},
  {"n": 16, "way": "search, a conflict found", "runs": 17},
  {"n": 32, "way": "search, a conflict found", "runs": 21},
  {"n": 64, "way": "search, a conflict found", "runs": 25},
  {"n": 128, "way": "search, a conflict found", "runs": 29},
  {"n": 256, "way": "search, a conflict found", "runs": 33},
  {"n": 512, "way": "search, a conflict found", "runs": 37},
  {"n": 1024, "way": "search, a conflict found", "runs": 41},
  {"n": 8, "way": "search, no conflict", "runs": 1},
  {"n": 16, "way": "search, no conflict", "runs": 1},
  {"n": 32, "way": "search, no conflict", "runs": 1},
  {"n": 64, "way": "search, no conflict", "runs": 1},
  {"n": 128, "way": "search, no conflict", "runs": 1},
  {"n": 256, "way": "search, no conflict", "runs": 1},
  {"n": 512, "way": "search, no conflict", "runs": 1},
  {"n": 1024, "way": "search, no conflict", "runs": 1}
 ]}],
 "scales": [
  {"name": "x", "type": "log", "domain": {"data": "table", "field": "n"}, "range": "width"},
  {"name": "y", "type": "log", "domain": {"data": "table", "field": "runs"}, "range": "height"},
  {"name": "color", "type": "ordinal", "domain": {"data": "table", "field": "way"}, "range": "category"}
 ],
 "axes": [
  {"orient": "bottom", "scale": "x", "title": "Claims in the store, n"},
  {"orient": "left", "scale": "y", "title": "Runs of one machine"}
 ],
 "legends": [{"stroke": "color"}],
 "marks": [{"type": "group", "from": {"facet": {"name": "series", "data": "table", "groupby": "way"}}, "marks": [
  {"type": "line", "from": {"data": "series"}, "encode": {"enter": {"x": {"scale": "x", "field": "n"}, "y": {"scale": "y", "field": "runs"}, "stroke": {"scale": "color", "field": "way"}}}},
  {"type": "symbol", "from": {"data": "series"}, "encode": {"enter": {"x": {"scale": "x", "field": "n"}, "y": {"scale": "y", "field": "runs"}, "fill": {"scale": "color", "field": "way"}}}}
 ]}]
}
```

The chart counts the runs of one machine on logarithmic axes. Pairing c with each of n claims writes three claims a pair, 3n runs. The search with no conflict is one run, and the search that finds a NOT of c and one claim is one run and at most 2k·log₂(n/k) + 2k runs of halving with k = 2, SPEC's bound: 41 runs for 1,024 claims, where pairing takes 3,072.

The check finds no claim that c implies or that implies c, which only [the three claims of each pair](14-joining.md) find, and a machine handed many premises can miss a conflict that it proves in a pair. The machine cases in [`machines/eval/`](../machines/eval) measure the second, each case run five times:

| Case | Premises | `entails`, right of 5 | `solver`, right of 5 |
|---|---|---|---|
| The paging conflict alone | 2 | 5 | 5 |
| The paging conflict among other statements | 8 | 5 | 5 |
| The paging conflict among other statements | 16 | 4 | 4, and 1 run with no `sign` |
| The paging conflict among other statements | 26 | 5 | 4, and 1 run with no `sign` |
| The approval conflict of three alone | 3 | 2 | 0 |
| The approval conflict among other statements | 27 | 5 | 5 |
| The same 24 other statements with two paging rules that do not conflict | 26 | 5, no NOT proved | 4, no NOT proved, and 1 run with no `sign` |

On these cases the one NOT found the planted conflicts at 26 and 27 premises as often as in a pair, and proved no NOT where nothing conflicts. The approval conflict alone did worse than among 27 statements, where its three premises come in another order. The order of a NOT's premises, which is the order of their ids, may change a machine's exit; a case that changes only the order would test it. Where a miss matters, write the pairs' claims as well, and run them later in the background, since a claim that no machine has run on stays work to do.

---

[1] [Junker, "QuickXplain: Preferred Explanations and Relaxations for Over-Constrained Problems"](https://cdn.aaai.org/AAAI/2004/AAAI04-027.pdf) (AAAI-04, pp. 169–171)
