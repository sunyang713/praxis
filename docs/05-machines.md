# Machines

A machine is any executable that reads a claim's context, the claim's statement or the statements of the claim's premises and conclusion, and exits 0 when it proves the claim and 1 when it does not; any other exit leaves nothing to sign. Praxis installs six machines, and an agent can write others. A machine's `sign` actions count only in the view of an agent that trusts the machine, and the key that signed each.

## The machines that Praxis installs

Each machine of an install is a file in `$PREFIX/libexec/praxis/`, where `$PREFIX` is [the install's directory](02-install.md#what-an-install-contains):

| Machine | Runs on | By |
|---|---|---|
| `entails` | A claim with premises, and a NOT | Asking a model whether the premises imply the conclusion, or, for a NOT, whether the premises cannot all be true |
| `git-commit` | A git commit's claim, once the file's bytes end with the 64 hex digits of a key's id | Computing whether that key signed the commit; [Git](11-git.md#the-commits-machine) covers the machine |
| `git-entails` | A claim with premises, and a NOT, exactly one of whose premises is a git commit's claim | Asking a model that reads the files of the commit; [Git](11-git.md#claims-about-the-code) covers the machine |
| `oracle` | Any claim: a claim with no premises, a claim with premises, or a NOT | Asking a model whether the claim is true |
| `solver` | A claim with premises, and a NOT | Asking a model to translate the statements into SMT-LIB, then asking the solver `z3` whether the statements can all be true, with the conclusion denied where the claim has one |
| `what-if` | Any claim | Nothing: the machine reads nothing and proves every claim it runs on; [A what-if](17-what-if.md) covers the machine |

`entails` and `oracle` send the model the statements alone. `oracle`'s model answers proved only when the model is sure, so `oracle` exits 1 on a claim that the model cannot tell. `solver`'s trace lists `z3`'s unsat core, the statements that cannot all be true together, and an error in the translation leaves nothing to sign.

## Trusting a machine

SPEC's eighth statement says "An agent's view includes a `sign` when the agent trusts the machine that the `sign` names and the key that signed it, and that `sign` counts." The command line saves a named view for each set of machines and keys that you trust, and a named view that you have not changed trusts your key and your own machine, the machine that asks you, and no other machine. Before a machine's first use, trust the machine by its file:

```sh
praxis trust $PREFIX/libexec/praxis/entails $PREFIX/libexec/praxis/git-entails
```

`praxis trust` prints the named view's machines and keys. Until you trust a machine in a named view, each command that reads with that named view ignores the machine:

- `praxis query unsigned` lists none of the machine's assignments.
- `praxis work` does not run the machine.
- `praxis query accepted` counts none of the machine's `sign` actions.

The what-if machine proves every claim it runs on, so trust the what-if machine only in a named view for a what-if, such as `what-if`, and never in the named view that you rely on.

```mermaid
flowchart LR
  accTitle: Which sign counts in your view
  claim["px-3: 2 + 2 = 4"]:::accepted
  sum[["sum"]]
  oracle[["oracle"]]
  you(("you: sum and your key trusted"))
  claim ---|proved, signed by your key| sum
  claim ---|not proved, signed by another agent's key| oracle
  you -->|trusts| sum
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
```

The diagram shows one claim assigned to two machines, in the view of an agent that trusts `sum` and your key, drawn by hand. The `sign` of `sum`'s exit under your key counts, so px-3 is accepted, in green. The `sign` of `oracle`'s exit under another agent's key counts only in the view of an agent that trusts both `oracle` and that key, and where that agent also trusts `sum` and your key, px-3 is contested. The rectangle is a claim with a statement, the double-sided boxes are machines, the circle is you, an agent, each plain line is an assignment labeled with the run's result and the key that signed it, and the arrow labeled "trusts" points from you to the machine you trust.

## Assigning a machine

`praxis assign <claim> <machine>` writes an assignment, which asks that the machine run on the claim and on each revision of the claim until a `withdraw` ends the assignment. Name the machine by its file, or by its hash when the machine is your own machine or the machine's bytes are already in the store:

```sh
praxis assign px-3 $PREFIX/libexec/praxis/entails
```

The store contains a copy of the bytes of each machine that a command names by its file, so `praxis work` runs the store's copy, and the copy remains when you move or delete the file.

## A machine of your own

You write a machine of one line in [A first store](03-first-store.md), and [SPEC's section on machines](../SPEC.md#a-machine) states the whole contract: the context on stdin, the trace on stderr, and the exit code. Trust and assign a machine of your own by its file, as for an installed machine:

```sh
praxis trust ./mine
praxis assign px-1 ./mine
```

## A changed machine

Praxis names a machine by the SHA-256 of the machine's bytes, so an edited file, or a machine's file from a later release of Praxis, is another machine. The store still contains the earlier machine, and the log still contains the earlier machine's assignments and `sign` actions. The new bytes have no assignment, so `praxis work` runs them on no claim, and prints `nothing to work` when no other assignment is ready. To make the earlier machine's assignments apply to the new bytes, write a revision:

```sh
praxis revise --machine ./mine --revises <the earlier machine's hash>
```

The command also adds the new machine to each of your named views that trusts both the earlier machine and your key, as SPEC's "An interface moves the machines of an agent's named view along a machine's revisions" asks. Every other named view stays as it is.

`praxis query '(image assignment *)'` prints the hash of each machine that has an assignment, and `shasum -a 256 <file>` prints a file's hash. Before an upgrade of Praxis, note the earlier machine's hash, because the upgrade replaces the installed files.

SPEC says of a machine's revision that "Nothing is grandfathered": which `sign` actions count, and which claims are work to do, depend on the machines that you trust.

| You trust | Counts | Work to do |
|---|---|---|
| Both, as a revision leaves each named view that trusted the earlier machine | Both machines' `sign` actions | The new machine is to run on every claim assigned to the earlier machine, and each such assignment is `unsigned` until the new machine's run on the claim is signed |
| The earlier machine alone, after `praxis distrust <the new machine's hash>` | The earlier machine's `sign` actions | None |
| The new machine alone, after `praxis distrust <the earlier machine's hash>` | The new machine's `sign` actions | The new machine on every claim assigned to the earlier machine |

To start a machine with no history, assign the machine as a new machine and write no revision.
