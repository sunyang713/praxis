# Claims and the graph

A store's claims form a graph. A claim is either a statement, such as "2 + 2 = 4", or a claim with premises, which names other claims of the store: with a conclusion, it states that its premises imply its conclusion, and with no conclusion it is a NOT, which states that its premises are not all true. A claim is accepted in your view when a key that you trust signs exit 0 on the claim, as the key of a machine does when the machine proves the claim, or when the claim is derived: when it is the conclusion of an accepted claim whose premises are all accepted. A claim that is not accepted is work to do. [SPEC's section on claims with premises](../SPEC.md#claims-with-premises) states the whole design.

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

A rectangle is a claim with a statement, a rounded box is a claim with premises and a conclusion, and a hexagon is a NOT. Each arrow points from a premise to the claim that names it, and from a claim with premises to its conclusion. The diagram is drawn by hand, and its claims have no color, since it shows shapes and no view.

## The shapes of a claim

A claim's premises and its conclusion are claims written before it, so a claim with premises names claims already in the store. The premises and the conclusion decide what a claim states:

| Premises | Conclusion | The claim states |
|---|---|---|
| None | None | Its statement |
| One or more | One | That its premises imply its conclusion |
| One or more | None | That its premises are not all true: a NOT |
| None | One | Nothing, so `praxis claim` refuses it |

A claim with premises has no statement of its own, because its premises and its conclusion are all that it states. Each of its premises and its conclusion is a statement, a claim with no premises, and `praxis claim` refuses a claim with premises in either place: write `{a} ⇒ ({b} ⇒ c)` as `{a, b} ⇒ c`. Write each shape with `praxis claim`, naming each claim by its number in the store and the private key that signs the claim, here the key that `praxis key me` made:

```sh
praxis claim --key me "Each node serves 1,000 requests a second"
praxis claim --key me --premise px-1 --premise px-2 --conclusion px-3
praxis claim --key me --premise px-1 --premise px-4
```

The first command writes a statement. The second writes the claim that px-1 and px-2 together imply px-3, and the third writes the NOT of px-1 and px-4.

## AND and OR

A claim with premises groups its premises: its conclusion is derived only when every premise is accepted, which is an AND. Two claims with one conclusion are an OR: the conclusion is derived when either claim is accepted with all of its own premises. Two edges from a and b into c could mean either one, so Praxis writes the grouping as a claim.

A claim with premises is true or false apart from its premises, so a machine proves it as it proves any claim. `{12 is divisible by 3, 12 is divisible by 4} ⇒ 12 is divisible by 12` is true, because 3 and 4 share no factor. `{12 is divisible by 2, 12 is divisible by 4} ⇒ 12 is divisible by 8` is false while both of its premises are true. A machine proves the first claim and does not prove the second, and the premises of the second stay accepted.

## Derived

A claim is derived when it is the conclusion of an accepted claim whose premises are all accepted. Praxis computes that step itself, and no machine runs for it. A machine such as `entails` proves the claim with premises, that its premises imply its conclusion, whether or not the premises are accepted; derivation is the later step that accepts the conclusion once that claim and all of its premises are accepted. A claim that is only derived, with no `sign` of its own that counts, stops being derived in your view when you set aside a claim that every derivation of it depends on. A claim on which a key that you trust signed exit 0 stays accepted unless you set the claim itself aside. In a cycle of claims, where tracing the premises returns to the claim you started from, no claim is accepted through the cycle alone: a claim of the cycle is derived only if some claim of the cycle is accepted from outside the cycle.

## A NOT and a contradiction

A machine proves a NOT when the statements of the NOT's premises cannot all be true, as a calendar tells that one person is not in two cities at 3pm. A machine reads only the statements, so it can prove a NOT before any of the NOT's premises is accepted. A NOT has no conclusion and removes no claim. A contradiction is an accepted NOT whose premises are all accepted, and each of those premises is then in a contradiction.

A contradiction changes no `sign`, and every claim in it stays accepted. It ends in an agent's view when the agent sets aside the NOT or one of its premises, as [Corrections](08-revisions.md) describes, or stops trusting a key on which one of them depends. If a second machine whose key the agent trusts does not prove the NOT, the NOT is contested: one trusted key signed exit 0 on it and another signed exit 1. A contested claim is still accepted, so the contradiction remains. [Giving up a claim](18-giving-up-a-claim.md) gives the ways to give up one of the premises.

## What a claim contains

A claim contains its statement, or its premises and its conclusion, and nothing else: no time, no key, and no machine. A `sign` names a claim from outside the claim. A claim's id is the SHA-256 of its encoding, which for a statement is the statement's bytes, so the same statement is the same claim in every store, and writing it again with the same key prints the id of the claim already in the store and adds no action. A store also numbers its claims px-1, px-2, and on, in the order that they were written to it, and only the id is the same in every store.
