# Machines

A machine is a program together with a key of its own, which signs the exits of the program's runs. The program is any executable that reads a claim's context, the claim's statement or the statements of the claim's premises and conclusion, and exits 0 when it proves the claim and with any other code when it does not. Praxis installs the programs of six machines, and an agent can write others. `praxis view machine` adds a program to a named view as a machine and makes the machine's key. A machine's `sign` actions count only in the view of an agent that trusts the machine's key, and the assigned machines of the agent's named view are the machines that the loop of work runs, each on the claims that its query selects.

## The machines that Praxis installs

The program of each machine of an install is a file in `$PREFIX/libexec/praxis/`, where `$PREFIX` is [the install's directory](02-install.md#what-an-install-contains):

| Machine | Runs on | By |
|---|---|---|
| `entails` | A claim with premises, and a NOT | Asking a model whether the premises imply the conclusion, or, for a NOT, whether the premises cannot all be true |
| `git-commit` | A git commit's claim, once the file's bytes end with the 64 hex digits of a key's id | Computing whether that key signed the commit; [Git](11-git.md#the-commits-machine) covers the machine |
| `git-entails` | A claim with premises, and a NOT, exactly one of whose premises is a git commit's claim, and whose other statements name a repository's folder | Asking a model that reads the files of the commit; [Git](11-git.md#claims-about-the-code) covers the machine |
| `oracle` | Any claim: a claim with no premises, a claim with premises, or a NOT | Asking a model whether the claim is true |
| `smt-decides` | A claim with premises, and a NOT, whose statements are SMT-LIB declarations and assertions | Computing: z3, which Praxis links into the machine, decides whether the premises and the denied conclusion can all be true; [SMT-LIB statements](35-smt-lib.md) gives the text that the machine reads |
| `solver` | A claim with premises, and a NOT | Asking a model to translate the statements into SMT-LIB, then asking z3, which Praxis links into the machine, whether the statements can all be true, with the conclusion denied where the claim has one |

Each machine exits 1 on a claim that is not of the form in its row, and decides so from the context before it asks a model, so assign each machine the claims of its form. A failure is an exit of 1 as well: `git-commit` exits 1 on every claim while its file ends with no key's id, and `git-entails` exits 1 when no folder that the claim names is a repository that contains the commit. `entails` and `oracle` send the model the statements alone. `oracle`'s model answers proved only when the model is sure, so `oracle` exits 1 on a claim that the model cannot tell. `solver`'s trace lists `z3`'s unsat core, the statements that cannot all be true together, and an error in the translation is an exit of 1. `smt-decides` asks no model: z3 runs in it with a fixed seed and a limit of 30 seconds, so the machine gives every agent the same exit on a claim that z3 decides within the limit, and its trace lists z3's unsat core as `solver`'s does.

## Trusting a machine

SPEC's eighth statement says "A `sign` counts when the agent trusts its key." Your named view names the keys that you trust, and a named view with no file trusts no key. Before a machine's first use, add the machine to your named view by its program's file, then trust the machine's key:

```sh
praxis view machine $PREFIX/libexec/praxis/entails
praxis view trust <the machine's key>
```

`praxis view machine` copies the program's bytes to the store's folder, in `.praxis/machines/`, in a read-only file named by the SHA-256 of the bytes, the program's hash, and makes the machine's private key in `.praxis/keys/` under that hash. It prints the named view's lines, among them the line `machine <key> <hash>`, which gives the machine's key beside the program's hash. `praxis view trust` takes that key and prints the named view's lines. Until you trust a machine's key in a named view, `praxis query accepted` with that named view counts none of the machine's `sign` actions, though `praxis work` still runs the machine and signs its exits.

```mermaid
flowchart LR
  accTitle: Which sign counts in your view
  claim["px-3: 2 + 2 = 4"]:::accepted
  sum[["sum"]]
  oracle[["oracle"]]
  you(("you: the key of sum trusted"))
  claim ---|proved, signed by the key of sum| sum
  claim ---|not proved, signed by the key of oracle| oracle
  you -->|trusts the key of| sum
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
```

The diagram shows one claim with a `sign` from each of two machines, in the view of an agent that trusts the key of `sum`, drawn by hand. The `sign` of `sum`'s exit, under the key of `sum`, counts, so px-3 is accepted, in green. The `sign` of `oracle`'s exit, under the key of `oracle`, counts only in the view of an agent that trusts that key, and where that agent also trusts the key of `sum`, px-3 is contested. The rectangle is a claim with a statement, the double-sided boxes are machines, the circle is you, an agent, each plain line is a `sign` labeled with the run's result and the key that signed it, and the arrow labeled "trusts the key of" points from you to the machine whose key you trust.

## The assigned machines

The assigned machines of a named view are a set of machines, each with a query. `praxis work` runs each assigned machine once on each claim that the goals need and that the machine's query selects: a machine whose key has a `sign` on the claim does not run on it again. Assign a machine with `praxis view assign`, naming the machine by the key that its `machine` line gives and its claims by a query:

```sh
praxis view assign <the key of entails> '(image (converse premise) *)'
praxis view assign <the key of git-entails> '(image (converse premise) (match "committer "))'
```

`praxis view assign` refuses a key with no `machine` line in the named view. `praxis work` runs the copy of the program in `.praxis/machines/`, after checking that its bytes have the hash of the machine's line, and the copy remains when you move or delete the file that you added. The first query selects the claims with premises, and the second the claims with a premise that is a commit, whose bytes contain the word `committer` and a space; the query `*` selects every claim. A machine exits 1 on a claim of a form that it does not check, and `praxis work` records that exit as a `sign` of exit 1, which contests the claim where another machine proves it, so assign each machine the claims of its form. Two assigned machines whose keys you trust and that exit 0 and 1 on one claim leave it contested. A named view with no assigned machine has no work left, so `praxis work` runs nothing in it. Assigning a machine does not trust its key. To run the assigned machines on a claim that no goal needs, name the claim: `praxis work px-3`. [Doing the work](07-working.md) describes the loop.

## A machine of your own

You write a machine of one line in [A first store](03-first-store.md), and [SPEC's section on machines](../SPEC.md#machines) states the whole contract: the context on stdin, the trace on stderr, and the exit code. Add a machine of your own by its program's file, as for an installed machine, trust and assign its key, and run the work on one claim or on the claims that your goals need:

```sh
praxis view machine ./mine
praxis view trust <the machine's key>
praxis view assign <the machine's key> '<a query of the claims that it checks>'
praxis work px-1
```

## A changed machine

Praxis names a program by the SHA-256 of the program's bytes, and a machine's key belongs to that hash, so an edited file, or a program's file from a later release of Praxis, is another machine with another key. Each `sign` of the earlier machine stays in the log under the earlier machine's key. A named view names its assigned machines by key, so `praxis work` runs the earlier machine's kept bytes until you assign the new machine. To use the new bytes, add them as a machine, trust and assign the new machine's key, and remove the earlier machine from the assigned machines:

```sh
praxis view machine ./mine
praxis view trust <the new machine's key>
praxis view assign <the new machine's key> '<the earlier machine's query>'
praxis view assign --remove <the earlier machine's key>
```

`shasum -a 256 <file>` prints a file's hash, and the `machine` lines that each `praxis view` command prints give each machine's key beside its program's hash. The earlier machine's program and private key stay in the store's folder after an upgrade of Praxis, which replaces only the installed files.

Which `sign` actions count depends on the keys that you trust. While you trust both machines' keys, the `sign` actions of both count. After `praxis view trust --remove <the earlier machine's key>`, only the new machine's count, so a claim that only the earlier machine proved, and that no accepted claims derive, is no longer accepted, and is work left for the new machine where your goals need it. After `praxis view trust --remove <the new machine's key>`, only the earlier machine's count.
