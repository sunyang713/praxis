# Machines

A machine is any executable that reads a claim's context, the claim's statement or the statements of the claim's premises and conclusion, and exits 0 when it proves the claim, 1 when it does not, and 77 when the claim is not of a form that it checks; any other exit is a failed run and leaves nothing to sign. Praxis installs seven machines, and an agent can write others. A machine's `sign` actions count only in the view of an agent that trusts the machine and the key that signed each, and the machine order of the agent's named view decides which machine the loop of work runs on each claim.

## The machines that Praxis installs

Each machine of an install is a file in `$PREFIX/libexec/praxis/`, where `$PREFIX` is [the install's directory](02-install.md#what-an-install-contains):

| Machine | Runs on | By |
|---|---|---|
| `entails` | A claim with premises, and a NOT | Asking a model whether the premises imply the conclusion, or, for a NOT, whether the premises cannot all be true |
| `git-commit` | A git commit's claim, once the file's bytes end with the 64 hex digits of a key's id | Computing whether that key signed the commit; [Git](11-git.md#the-commits-machine) covers the machine |
| `git-entails` | A claim with premises, and a NOT, exactly one of whose premises is a git commit's claim, and whose other statements name a repository's folder | Asking a model that reads the files of the commit; [Git](11-git.md#claims-about-the-code) covers the machine |
| `oracle` | Any claim: a claim with no premises, a claim with premises, or a NOT | Asking a model whether the claim is true |
| `smt-decides` | A claim with premises, and a NOT, whose statements are SMT-LIB declarations and assertions | Computing: z3, which Praxis links into the machine, decides whether the premises and the denied conclusion can all be true; [SMT-LIB statements](35-smt-lib.md) gives the text that the machine reads |
| `solver` | A claim with premises, and a NOT | Asking a model to translate the statements into SMT-LIB, then asking z3, which Praxis links into the machine, whether the statements can all be true, with the conclusion denied where the claim has one |
| `what-if` | Any claim | Nothing: the machine reads nothing and proves every claim it runs on; [A what-if](17-what-if.md) covers the machine |

Each machine exits 77 on a claim that is not of the form in its row, and decides so from the context before it asks a model. Two failures are exits of 2: `git-commit` exits 2 on every claim while its file ends with no key's id, and `git-entails` exits 2 when no folder that the claim names is a repository that contains the commit. `entails` and `oracle` send the model the statements alone. `oracle`'s model answers proved only when the model is sure, so `oracle` exits 1 on a claim that the model cannot tell. `solver`'s trace lists `z3`'s unsat core, the statements that cannot all be true together, and an error in the translation is a failed run, which leaves nothing to sign. `smt-decides` asks no model: z3 runs in it with a fixed seed and a limit of 30 seconds, so the machine gives every agent the same exit on a claim that z3 decides within the limit, and its trace lists z3's unsat core as `solver`'s does.

## Trusting a machine

SPEC's eighth statement says "A `sign` counts when the agent trusts its machine and its key." Your named view names the machines and the keys that you trust, and a named view with no file trusts your key and your own machine, the machine that asks you, and no other machine. Before a machine's first use, trust the machine by its file:

```sh
praxis view trust $PREFIX/libexec/praxis/entails $PREFIX/libexec/praxis/git-entails
```

`praxis view trust` prints the named view's lines. Until you trust a machine in a named view, `praxis query accepted` with that named view counts none of the machine's `sign` actions, though `praxis work` and `praxis run` still run the machine and sign its exits.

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

The diagram shows one claim with a `sign` from each of two machines, in the view of an agent that trusts `sum` and your key, drawn by hand. The `sign` of `sum`'s exit under your key counts, so px-3 is accepted, in green. The `sign` of `oracle`'s exit under another agent's key counts only in the view of an agent that trusts both `oracle` and that key, and where that agent also trusts `sum` and your key, px-3 is contested. The rectangle is a claim with a statement, the double-sided boxes are machines, the circle is you, an agent, each plain line is a `sign` labeled with the run's result and the key that signed it, and the arrow labeled "trusts" points from you to the machine you trust.

## The machine order

The machine order of a named view is a sequence of machines, the most exact first. `praxis work` runs the machines of the order on each claim of the work left, in order, until one exits with a code other than 77, and that machine is the claim's machine. Set the order with `praxis view order`, naming each machine by its file:

```sh
praxis view order $PREFIX/libexec/praxis/git-entails $PREFIX/libexec/praxis/entails
```

`praxis view order` keeps each machine's bytes under `~/.local/share/praxis/machines/`, in a file named by the machine's hash, so `praxis work` runs that copy, and the copy remains when you move or delete the file. A named view with no order uses the installed `solver`, `git-entails`, and `entails`. To run a machine that is in no order, such as the what-if machine, name the claim and the machine with `praxis run px-3 <machine file>`. [Doing the work](07-working.md) describes the loop.

## A machine of your own

You write a machine of one line in [A first store](03-first-store.md), and [SPEC's section on machines](../SPEC.md#machines) states the whole contract: the context on stdin, the trace on stderr, and the exit code. Trust a machine of your own by its file, as for an installed machine, and run it on one claim or put it in your machine order:

```sh
praxis view trust ./mine
praxis run px-1 ./mine
praxis view order ./mine $PREFIX/libexec/praxis/entails
```

## A changed machine

Praxis names a machine by the SHA-256 of the machine's bytes, so an edited file, or a machine's file from a later release of Praxis, is another machine. Each `sign` of the earlier machine stays in the log and names the earlier machine. A machine order names its machines by hash, so `praxis work` runs the earlier machine's kept bytes until you set the order again. To use the new bytes, trust them and set the order again:

```sh
praxis view trust ./mine
praxis view order ./mine $PREFIX/libexec/praxis/entails
```

`shasum -a 256 <file>` prints a file's hash, and the lines that `praxis view trust` and `praxis view order` print name each machine that the named view trusts, and each machine of the order, by hash. Before an upgrade of Praxis, note the earlier machine's hash, because the upgrade replaces the installed files.

Which `sign` actions count depends on the machines that you trust. While you trust both machines, the `sign` actions of both count. After `praxis view trust --remove <the earlier machine's hash>`, only the new machine's count, so a claim that only the earlier machine proved, and that no accepted claims derive, is no longer accepted, and is work left again where your goals need it. After `praxis view trust --remove <the new machine's hash>`, only the earlier machine's count.
