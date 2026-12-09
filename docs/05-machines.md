# Machines

A machine is any executable that reads a claim's context and exits 0 when it proves the claim, 1 when it does not, or with another code for nothing to sign. An install holds six machines, an agent writes others, and a store reads a machine's assignments and `sign` actions only in a tag that trusts the machine.

## The machines an install holds

Each is a file in `$PREFIX/libexec/praxis/`, where `$PREFIX` is [the install's directory](01-install.md#what-an-install-holds):

| Machine | Runs on | By |
|---|---|---|
| `entails` | A claim with premises, and a NOT | Asking a model whether the premises give the conclusion, from the statements alone |
| `git-commit` | A git commit's claim, once the id of a key is added to the file | Computing whether that key signed the commit; [Git](08-git.md#the-commits-machine) covers it |
| `git-entails` | A claim with premises one of which is a git commit's claim | Asking a model that reads the files of the commit; [Git](08-git.md#claims-about-the-code) covers it |
| `oracle` | A claim with no premises | Asking a model, from the statement alone; it does not prove what it cannot tell |
| `solver` | A claim with premises, and a NOT | Asking a model to translate the statements into SMT-LIB, then asking the solver `z3` whether they can all hold, with the conclusion denied where there is one; its trace names the smallest set of statements that cannot all hold, and an error in the translation gives nothing to sign |
| `what-if` | Any claim | Nothing: it reads nothing and proves; [A what-if](07-what-if.md) covers it |

## Trusting a machine

SPEC's eighth statement says "A `sign` counts when the agent trusts both its machine and its key." A tag with no file trusts your key and the machine that asks you, and no other machine, so each machine above is trusted by its file before its first use:

```sh
praxis trust $PREFIX/libexec/praxis/entails $PREFIX/libexec/praxis/git-entails
```

`praxis trust` prints the tag's machines and keys. Until a tag trusts a machine, a command that reads with that tag behaves as follows:

| Command | Without the machine in the tag |
|---|---|
| `praxis query unsigned` | Lists none of the machine's assignments |
| `praxis work` | Does not run the machine |
| `praxis query accepted` | Counts none of the machine's `sign` actions |

The what-if machine proves every claim, so the tag an agent relies on leaves it out.

## Assigning a machine

`praxis assign <claim> <machine>` writes an assignment, which asks that the machine run on the claim and each revision of it until a `withdraw` ends it. The machine is named by its file, or by its hash once the store holds its bytes:

```sh
praxis assign px-3 $PREFIX/libexec/praxis/entails
```

A store keeps the bytes of each machine it is given, and `praxis work` runs the store's copy. Moving or deleting the file afterward changes nothing in the store.

## A machine of your own

[A first store](02-first-store.md) writes a machine of one line, and [SPEC's section on machines](../SPEC.md#a-machine) states the whole contract: the context on stdin, the trace on stderr, and the exit code. A machine of your own is trusted and assigned by its file, as the installed ones are:

```sh
praxis trust ./mine
praxis assign px-1 ./mine
```

## A changed machine

Praxis names a machine by the SHA-256 of its bytes, so an edited file, or the same machine from a later release of Praxis, is another machine. The store still holds the earlier machine with its assignments and its `sign` actions, so after a change `praxis work` prints `nothing to work` and the new bytes run on nothing. A revision carries the earlier machine's assignments to the new one:

```sh
praxis revise --machine ./mine --revises <the earlier machine's hash>
```

SPEC says "An interface moves an agent's tag along a machine's revisions", so the command also adds the new machine to each of your tags that trusts the earlier machine and your key. A tag that does not trust the earlier machine is left as it is.

`praxis query '(image assignment *)'` prints the hash of each machine that has an assignment, and `shasum -a 256 <file>` prints a file's hash. The earlier machine's hash is the one to note before an upgrade of Praxis, since the upgrade replaces the installed files.

SPEC says of a machine's revision that "Nothing is grandfathered", and what a tag trusts decides what is read:

| The tag trusts | Counts | Work to do |
|---|---|---|
| Both, as a revision leaves a tag | Both machines' `sign` actions | The new machine runs on every claim assigned to the earlier one, and each such claim reads `unsigned` until it does |
| The earlier machine alone, after `praxis distrust <the new machine's hash>` | The earlier machine's `sign` actions | None |
| The new machine alone, after `praxis distrust <the earlier machine's hash>` | The new machine's `sign` actions | The same |

A machine that is to start with no history is assigned as a new machine and is no revision.
