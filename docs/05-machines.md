# Machines

A machine is any executable that reads a claim's context, the claim's statement or the statements of the claim's premises and conclusion, and exits 0 when it proves the claim, 1 when it does not, and 77 when the claim is not of a form that it checks; any other exit is a failed run and leaves nothing to sign. Praxis installs seven machines, and an agent can write others. A machine's `sign` actions count only in the view of an agent that trusts the machine and the key that signed each, and the assigned machines of the agent's named view are the machines that the loop of work runs on each claim.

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

`praxis view trust` prints the named view's lines. Until you trust a machine in a named view, `praxis query accepted` with that named view counts none of the machine's `sign` actions, though `praxis work` still runs the machine and signs its exits.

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

## The assigned machines

The assigned machines of a named view are a set of machines. `praxis work` runs each assigned machine once on each claim that the goals need: a machine that has a `sign` on the claim that counts, or that your key signed, does not run on it again. Assign machines with `praxis view assign`, naming each machine by its file:

```sh
praxis view assign $PREFIX/libexec/praxis/git-entails $PREFIX/libexec/praxis/entails
```

The first time Praxis meets a machine by its file, it copies the machine's bytes to the store's folder, in `.praxis/machines/`, in a read-only file named by the machine's hash, and `praxis work` runs that copy, which remains when you move or delete the file. A machine exits 77 on a claim of a form that it does not check, and `praxis work` records that exit as a `sign` too, a decline, which accepts nothing and contests nothing. Two assigned machines that you trust and that exit 0 and 1 on one claim leave it contested. A named view with no assigned machine has no work left, so `praxis work` with no machine named runs nothing in it. Assigning a machine does not trust it. To run a machine on a claim that no goal needs, or a machine that is not assigned, such as the what-if machine, name both: `praxis work px-3 -- <machine file>`. [Doing the work](07-working.md) describes the loop.

## A machine of your own

You write a machine of one line in [A first store](03-first-store.md), and [SPEC's section on machines](../SPEC.md#machines) states the whole contract: the context on stdin, the trace on stderr, and the exit code. Trust a machine of your own by its file, as for an installed machine, and run it on one claim or assign it:

```sh
praxis view trust ./mine
praxis work px-1 -- ./mine
praxis view assign ./mine
```

## A changed machine

Praxis names a machine by the SHA-256 of the machine's bytes, so an edited file, or a machine's file from a later release of Praxis, is another machine. Each `sign` of the earlier machine stays in the log and names the earlier machine. A named view names its assigned machines by hash, so `praxis work` runs the earlier machine's kept bytes until you assign the new file. To use the new bytes, trust and assign them, and remove the earlier machine:

```sh
praxis view trust ./mine
praxis view assign ./mine
praxis view assign --remove <the earlier machine's hash>
```

`shasum -a 256 <file>` prints a file's hash, and the lines that `praxis view trust` and `praxis view assign` print name each machine that the named view trusts, and each assigned machine, by hash. Before an upgrade of Praxis, note the earlier machine's hash, because the upgrade replaces the installed files.

Which `sign` actions count depends on the machines that you trust. While you trust both machines, the `sign` actions of both count. After `praxis view trust --remove <the earlier machine's hash>`, only the new machine's count, so a claim that only the earlier machine proved, and that no accepted claims derive, is no longer accepted, and is work left again where your goals need it. After `praxis view trust --remove <the new machine's hash>`, only the earlier machine's count.
