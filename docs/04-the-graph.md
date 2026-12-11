# Claims and the graph

A store's claims form a graph. A claim is either a statement, such as "2 + 2 = 4", or a claim with premises, which names other claims of the store: with a conclusion, it states that its premises give its conclusion, and with no conclusion it is a NOT, which states that its premises are not all true. A claim is accepted in your view when a machine that you trust proves the claim under a key that you trust, or when the claim follows: when it is the conclusion of an accepted claim whose premises are all accepted. A claim that is not accepted is work to do. [SPEC's section on premises and a conclusion](../SPEC.md#premises-and-a-conclusion) states the whole design.

```mermaid
flowchart LR
  accTitle: AND, OR, and NOT as claims
  subgraph and["AND: one claim with two premises"]
    a1["a"] --> k1(["{a, b} ⇒ c"])
    b1["b"] --> k1
    k1 --> c1["c"]
  end
  subgraph or["OR: two claims with one conclusion"]
    a2["a"] --> k2(["{a} ⇒ c"])
    b2["b"] --> k3(["{b} ⇒ c"])
    k2 --> c2["c"]
    k3 --> c2
  end
  subgraph not["NOT: premises and no conclusion"]
    a3["a"] --> k4{{"{a, b}, no conclusion"}}
    b3["b"] --> k4
  end
```

A rectangle is a claim with a statement, a rounded box is a claim with premises and a conclusion, and a hexagon is a NOT. Each arrow runs from a premise to the claim that names it, and from a claim with premises to its conclusion. The diagram is drawn by hand, and its claims have no color, since it shows shapes and no view.

## The shapes of a claim

A claim's premises and its conclusion are claims written before it, so a claim with premises names claims already in the store. The premises and the conclusion decide what a claim states:

| Premises | Conclusion | The claim states |
|---|---|---|
| None | None | Its statement |
| One or more | One | That its premises give its conclusion |
| One or more | None | That its premises are not all true: a NOT |
| None | One | Nothing, so `praxis claim` refuses it |

A claim with premises has no statement of its own, because its premises and its conclusion are all that it states. Its conclusion is a claim with no premises: write `{a} ⇒ ({b} ⇒ c)` as `{a, b} ⇒ c`. Write each shape with `praxis claim`, naming each claim by its number in the store:

```sh
praxis claim "Each node serves 1,000 requests a second"
praxis claim --premise px-1 --premise px-2 --conclusion px-3
praxis claim --premise px-1 --premise px-4
```

The first command writes a statement. The second writes the claim that px-1 and px-2 together give px-3, and the third writes the NOT of px-1 and px-4.

## AND and OR

A claim with premises groups its premises: its conclusion follows only when every premise is accepted, which is an AND. Two claims with one conclusion are an OR: the conclusion follows when either claim is accepted with all of its own premises. Two edges from a and b into c could mean either one, so Praxis writes the grouping as a claim.

A claim with premises is true or false apart from its premises, so a machine proves it as it proves any claim. `{12 is divisible by 3, 12 is divisible by 4} ⇒ 12 is divisible by 12` is true, because 3 and 4 share no factor. `{12 is divisible by 2, 12 is divisible by 4} ⇒ 12 is divisible by 8` is false while both of its premises are true. A machine proves the first claim and does not prove the second, and the premises of the second stay accepted.

## Follows

A claim follows when it is the conclusion of an accepted claim whose premises are all accepted. Praxis reads that step itself, and no machine runs for it. A claim that only follows, with no accept of its own, stops following when one of its premises is revised, while a claim with an accept stays accepted. A loop of claims, in which each claim's premises lead back to the claim, follows only from an accept of some claim on the loop.

## A NOT and a contradiction

A machine proves a NOT when the statements of the NOT's premises cannot all be true, as a calendar tells that one person is not in two cities at 3pm. A NOT gives no conclusion and takes no claim away. A contradiction is an accepted NOT whose premises are all accepted, and each of those premises is then in a contradiction. `praxis work` runs a NOT's machine only once every premise of the NOT is accepted, so a NOT written early waits, as a constraint, until its premises arrive.

A contradiction leaves every accept as it stands. A contradiction among the current claims ends when an accepted revision revises one of the NOT's premises, or the NOT, which [Revisions](09-revisions.md) covers. It ends in one agent's view when that agent ceases to trust a machine or a key behind one of the accepts. A second machine's reject of the NOT leaves the NOT contested, a claim with an accept and a reject, and a contested claim is still accepted, so the contradiction stands. [Giving up a claim](25-giving-up-a-claim.md) gives the ways to give up one of the premises.

## What a claim contains

A claim contains its statement, or its premises and its conclusion, and nothing else: no time, no key, and no machine. An assignment and a `sign` name a claim from outside the claim. A claim's id is the SHA-256 of its bytes, so the same statement is the same claim in every store, and writing it again gives the claim already in the store. A store also numbers its claims px-1, px-2, and on, in the order that it took them in, and only the id crosses from one store to another.
