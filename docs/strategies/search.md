# The search for a NOT of three or more

A NOT of two finds a pair of claims that cannot stand together. Claims that cannot all hold though every two of them can, such as "every deploy to production needs two approvals", "a rollback is a deploy to production", and "a rollback needs no approval", need a NOT of three, which no pair finds. The search writes one NOT over many claims, and where a machine proves it, halves its premises until no premise can be left out, then writes that smallest NOT under the person's key.

```mermaid
flowchart LR
  A["NOT over every claim, under the search's key"]
  H["halving: NOTs of halves, under the search's key"]
  M["the smallest NOT, assigned under the person's key"]
  C["a contradiction in the tag what-if"]
  A -->|"proved"| H
  H --> M
  M -->|"proved"| C
```

SPEC states it in [The agent's own choices](../../SPEC.md#the-agents-own-choices): "Halving the premises of a NOT accepted there finds a NOT from which no premise can be left out, in at most 2k·log₂(n/k) + 2k runs for n premises and a smallest NOT of k".

## The search's key

A NOT accepted with every premise accepted puts each of its premises in a contradiction. A NOT over every proposition of a document, once proved, would put every proposition in a contradiction and bury the few that conflict. So the search's assignments and `sign` actions are signed by a key kept for the search, and only the tag `search` trusts that key, as only the tag `what-if` trusts a what-if's key:

```sh
ssh-keygen -t ed25519 -N '' -f search-key
praxis trust --tag search $PREFIX/libexec/praxis/what-if $PREFIX/libexec/praxis/entails $PREFIX/libexec/praxis/solver search-key.pub
```

A new tag starts with the person's key and machine, so the tag `search` reads everything the tag `what-if` reads, and the search's NOTs besides.

## A check

A check of a set of claims writes their NOT under the search's key, assigns `solver` and `entails` to it, runs them, and reads whether the tag `search` accepts the NOT:

```sh
praxis claim --key search-key --premise <x1> --premise <x2> ...
praxis assign --key search-key <the NOT> $PREFIX/libexec/praxis/solver
praxis assign --key search-key <the NOT> $PREFIX/libexec/praxis/entails
praxis work --key search-key --tag search '"<the NOT>"'
praxis query --tag search '(intersect accepted "<the NOT>")'
```

The check passes when the last command prints the NOT. Where `solver` proves a NOT, its trace names the premises in the solver's unsat core, the smallest set it found that cannot all hold, and a check of exactly those starts the halving from a few claims in place of all of them.

## Halving

Halving follows Junker's QuickXplain [1]. `find(B, C)` returns the claims of C that, with the claims B, make a NOT from which no claim can be left out:

1. Where the caller added claims to B and the check of B passes, return no claims.
2. Where C holds one claim, return it.
3. Split C into a first half C1 and a second half C2.
4. Let D2 be `find(B and C1, C2)`.
5. Let D1 be `find(B and D2, C1)`.
6. Return D1 and D2.

The smallest NOT is `find(no claims, the claims of the NOT proved)`. Each call is at most one check, so a NOT of k claims among n takes at most 2k·log₂(n/k) + 2k checks, against the n checks of leaving out one claim at a time.

## On the sample's document

The deploy policy in [`sample/`](../../sample), with the two propositions that its completeness check names added, states that every deploy to production needs two approvals (A), that a rollback is a deploy to production (R), and that a rollback needs no approval (N), among six other propositions. No pair of A, R, and N conflicts, so setting the propositions against each other finds only the weekday rule against the Saturday deploy. The search left out the weekday rule, which that pair already holds, and checked the other eight:

| Check | Claims | `entails` | `solver` | Passes |
|---|---|---|---|---|
| 1 | All eight | proved | not proved | yes |
| 2 | A, R, N, and the Saturday deploy | proved | not proved | yes |
| 3 | A and R, the pair's NOT, already run | not proved | not proved | no |
| 4 | A, R, and N | proved | not proved | yes |
| 5 | N alone | not proved | not proved | no |
| 6 | A and N, the pair's NOT, already run | not proved | not proved | no |
| 7 | R and N, the pair's NOT, already run | not proved | not proved | no |

Halving returned A, R, and N in seven checks, three of them NOTs of pairs that the pairs step had already run, so four checks ran new. `solver` proved none of the checks: its translation states each rule over every rollback, and `z3` satisfies all three with no rollback at all, which is a faithful reading of the words, while `entails` reads a policy for rollbacks as one under which rollbacks happen. The smallest NOT is therefore contested, and [Two machines on one claim](two-machines.md) covers reading it.

## The next conflict

The smallest NOT is assigned under the person's key, `praxis assign <the NOT> <solver>` and `<entails>`, and `praxis work --tag what-if` puts its claims in a contradiction there. The search then leaves out one claim of that NOT and checks the rest, to find a conflict among them. On the sample, leaving out N found A, R, and the proposition that a rollback needs no approval because speed matters most when something is broken, in nine checks, seven of them new; with that proposition left out too, the check of the rest did not pass, and the search ended. A search that left out each claim of each conflict in turn, on a branch of its own, would find every conflict; leaving out one claim finds some conflicts and never all, and a conflict it misses is a NOT unwritten, never a false accept.

---

[1] [Junker, "QuickXplain: Preferred Explanations and Relaxations for Over-Constrained Problems"](https://cdn.aaai.org/AAAI/2004/AAAI04-027.pdf) (AAAI-04, pp. 170–171)
