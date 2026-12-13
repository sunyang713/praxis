# Levels and strategies

A machine can find a contradiction only among claims that an agent has asked it about, and a level is a way to ask about every set of one size. A set of k claims has k + 1 claims with premises: for each member, the claim that the other members imply that member, and the NOT of all k, which states that they are not all true. A store is at level k when every set of k current claims with no premises has all of its k + 1 claims. The program `level` writes the claims that are missing and lists the sets that still lack one. Each agent chooses which levels to write, or none, and a narrowing writes fewer claims than a level at a lower cost. [SPEC's section A level](../SPEC.md#a-level) states the design.

```text
a ──┐
    ├──► ({a, b}, c) ──► c          a and b imply c
b ──┘

a ──┐
    ├──► ({a, c}, b) ──► b          a and c imply b
c ──┘

b ──┐
    ├──► ({b, c}, a) ──► a          b and c imply a
c ──┘

a ──┐
b ──┼──► ({a, b, c}, none)          a, b, and c are not all true
c ──┘
```

The drawing is the set {a, b, c} at level 3, as SPEC draws it: each letter is a claim with a statement, and each pair in parentheses is a claim with premises, written as its premises and its conclusion. The four claims with premises are the 3 + 1 claims of the set. The claims among them that a machine proves show which of the three claims imply each other, and whether all three can be true.

## The claims of one set

| Level k | The claims of one set | About this many for n claims |
|---|---|---|
| 1 | 1: ({c}, none), since a claim with a conclusion and no premises is refused | n |
| 2 | 3: the three claims of a pair, ({d}, c), ({c}, d), and ({c, d}, none) | 1.5n² |
| 3 | 4: the drawing above | ⅔n³ |
| k | k + 1 | (k + 1)nᵏ/k! |

Level 1 is the NOT of each claim alone, which a machine proves when it finds the claim untrue: SPEC's refutation. Level 2 is pairing, which [The four loops](13-four-loops.md#the-loop-of-claiming) draws, and [Where a new claim joins](14-joining.md) lists its commands. Every level asks a valid question, and an agent stops at a level because of cost: a strategy for level k writes about (k + 1)nᵏ/k! claims for n claims, and each claim written is work for each machine assigned to it.

```vega
{
 "$schema": "https://vega.github.io/schema/vega/v5.json",
 "description": "The claims that levels 1, 2, and 3 write for a store of n claims",
 "width": 480, "height": 280, "padding": 5,
 "data": [{"name": "table", "values": [
  {"n": 10, "level": "level 1", "claims": 10},
  {"n": 30, "level": "level 1", "claims": 30},
  {"n": 100, "level": "level 1", "claims": 100},
  {"n": 300, "level": "level 1", "claims": 300},
  {"n": 1000, "level": "level 1", "claims": 1000},
  {"n": 10, "level": "level 2", "claims": 135},
  {"n": 30, "level": "level 2", "claims": 1305},
  {"n": 100, "level": "level 2", "claims": 14850},
  {"n": 300, "level": "level 2", "claims": 134550},
  {"n": 1000, "level": "level 2", "claims": 1498500},
  {"n": 10, "level": "level 3", "claims": 480},
  {"n": 30, "level": "level 3", "claims": 16240},
  {"n": 100, "level": "level 3", "claims": 646800},
  {"n": 300, "level": "level 3", "claims": 17820400},
  {"n": 1000, "level": "level 3", "claims": 664668000}
 ]}],
 "scales": [
  {"name": "x", "type": "log", "domain": {"data": "table", "field": "n"}, "range": "width"},
  {"name": "y", "type": "log", "domain": {"data": "table", "field": "claims"}, "range": "height"},
  {"name": "color", "type": "ordinal", "domain": {"data": "table", "field": "level"}, "range": "category"}
 ],
 "axes": [
  {"orient": "bottom", "scale": "x", "title": "Claims in the store, n"},
  {"orient": "left", "scale": "y", "title": "Claims the level writes"}
 ],
 "legends": [{"stroke": "color"}],
 "marks": [{"type": "group", "from": {"facet": {"name": "series", "data": "table", "groupby": "level"}}, "marks": [
  {"type": "line", "from": {"data": "series"}, "encode": {"enter": {"x": {"scale": "x", "field": "n"}, "y": {"scale": "y", "field": "claims"}, "stroke": {"scale": "color", "field": "level"}}}},
  {"type": "symbol", "from": {"data": "series"}, "encode": {"enter": {"x": {"scale": "x", "field": "n"}, "y": {"scale": "y", "field": "claims"}, "fill": {"scale": "color", "field": "level"}}}}
 ]}]
}
```

The chart draws the exact count, n at level 1 and (k + 1) times the number of sets of k among n claims at levels 2 and 3, on logarithmic axes, with one line for each level. A store of 1,000 claims takes 1,000 claims at level 1, about 1.5 million at level 2, and about 665 million at level 3.

## A strategy for a level

A strategy for claiming that needs no model is a program outside the core that reads with `query` and writes with `claim`. Writing a claim that the store already contains returns the claim's id and adds nothing, so the program can write every claim that it wants each time it runs, and two such programs can run on one store. A strategy for a level takes these steps:

1. Read, in the agent's view, the current claims with no premises: the query `(minus current (image (converse premise) *))`.
2. For each set of exactly k of them, write the k + 1 claims of the set: for each member, the claim whose premises are the other members and whose conclusion is that member, and the NOT of all k.
3. Stop after writing the claims. Assigning machines to them is the loop of assigning, and running the machines is the loop of work.

The check of a level lists the sets of k current claims with no premises that lack one of their k + 1 claims. A claim with premises is its lines of ids, so a program can compute the ids of a set's claims from the ids of its members, and the check compares them with the claims of the store.

The program `level`, which `make install` puts in `$PREFIX/libexec/praxis/`, takes these steps for each level named. With `--check` it writes nothing, prints one line for each set that lacks a claim, and exits 1 when it prints a line. To write levels 1 and 2 in the named view `default` and then check them, run:

```sh
$PREFIX/libexec/praxis/level 1 2
$PREFIX/libexec/praxis/level --check 1 2
```

The check prints nothing and exits 0 until the current claims with no premises change, as when a statement arrives and the levels have new sets to write. [The command line](21-command-line.md#level) lists every option.

Which machines run on the claims of a level is a choice of the loop of assigning: any machine may be assigned to any claim. A wrong or incomplete strategy can leave a claim unwritten or not accepted, and it never makes a claim accepted.

## Narrowings

A narrowing writes fewer claims than a level, and which narrowing to use, if any, is also the agent's choice. Nothing checks what a narrowing left, so a narrowing finds some of what a level finds, at a lower cost. Each item names a narrowing, what it writes, and what it leaves unwritten:

- [Pairing one new claim](14-joining.md) with each current claim with no premises writes the three claims of each pair that contains the new claim. It leaves the pairs of two earlier claims.
- [One NOT of a new claim and the store](16-search.md#a-new-claim-against-the-whole-store) writes one NOT, for the search, under a key kept for the search. It leaves every claim that the new claim implies or that implies it, and a conflict that a machine misses among many premises.
- [Halving a NOT](16-search.md#halving) accepted under the search's key writes NOTs only, each smaller than the one before. It leaves each NOT that the search does not reach; running the search again without one premise of each NOT found finds another NOT, but not every one.
- Leaving a source's own claim out of pairing writes the pairs of the source's propositions. It leaves the pairs of the source's claim.

Two narrowings are sound by logic, and an agent may write fewer claims by them: once ({a, b}, none) is accepted, every NOT of a larger set that contains a and b is true and need not be written; and once ({a}, c) is accepted, ({a, x}, c) is true for every x.

## Propagation

Propagation is the strategy that writes a revision of each claim that names a revised claim. It is one strategy in two loops, and its two halves have only the store in common. For claiming, the program `propagate-claim` writes, for every claim that names a claim with a revision, as a premise or as its conclusion, and that no claim revises, a propagated revision: a new claim with the revision in that claim's place. For revising, the program `propagate-revise` writes a `revise` in which each propagated revision revises the claim that names the revised claim. [Revisions](08-revisions.md#the-work-a-revision-starts) states its properties, and [Giving up a claim](18-giving-up-a-claim.md) states the one case in which a revision does not propagate: a NOT that revises one of its own premises.

## Writing no level

An agent that writes no level writes claims, assigns machines, and runs the work, and Praxis reads its store as it reads any other. A claim is accepted only when a machine that the agent trusts proves it under a key the agent trusts, or when it is derived, so no strategy, and no lack of one, makes a claim accepted. What a missing level costs is a NOT unwritten: a conflict among accepted claims that no machine was asked about, and so no contradiction to show.

## What is true of a level

- A level is exact: level k is every set of exactly k claims. An agent can write any set of levels, such as level 2 alone, or levels 1, 2, and 3.
- A higher level does not replace a lower one. A NOT of two claims is true of every larger set that contains them, but a machine handed many premises can miss a conflict that it proves between two.
- A strategy for a level ends. It reads only claims with no premises and writes only claims with premises, so it never reads what it wrote, and it writes a fixed count of claims for the statements in the store.
- A level reads every claim that can be derived, since a conclusion has no premises.
- Each statement that arrives adds sets for a level to write. Dividing a claim is a series of statements that arrive, and no part of a level; it stops where a machine can prove each part from its context.
- Dividing and a NOT of many claims each write some of a set's claims: ({p₁ … pₖ}, g) is one of the k + 1 claims of the set of g and its premises, and the NOT of n claims is the NOT of the one set of n.
- No level writes a NOT of a claim with premises. A statement about what implies what, such as "a does not imply c", conflicts with the claim ({a}, c) and with no statement, and an agent writes that NOT by hand. A level that also read the claims whose premises are all statements would end too, and none does.
- The current claims are read in a view, so a level is true in a view, and each agent's strategy ends on that agent's own view.
- A level pairs a source's own claim as it pairs any claim, since no claim has a type. A strategy that leaves the source's claim out, and pairs only its propositions, is a narrowing.
