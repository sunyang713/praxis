# Machines

A machine is any executable that reads a claim's context and exits 0 to accept, 1 to reject, or with another code for no verdict. An install holds five machines, a person writes others, and a store reads a machine's assignments and verdicts only in a tag that trusts the machine.

## The machines an install holds

Each is a file in `$PREFIX/libexec/praxis/`, where `$PREFIX` is [the install's directory](01-install.md#what-an-install-holds):

| Machine | Judges | By |
|---|---|---|
| `follows` | A claim with premises, and a NOT | Asking a model whether the premises give the conclusion, from the statements alone |
| `git` | A commit claim, and a claim with premises one of which is a commit claim | Asking git, and asking a model that reads the files of the commit; [Git](08-git.md) covers it |
| `command` | A claim with a conclusion whose one premise is a commit claim | Running one command in the files of the commit; [Git](08-git.md#a-command-machine) covers it |
| `oracle` | A claim with no premises | Asking a model, from the statement alone; it rejects what it cannot tell |
| `what-if` | Any claim | Nothing: it reads nothing and accepts; [A what-if](07-what-if.md) covers it |

## Trusting a machine

SPEC's eighth statement says "A signed verdict counts when the reader trusts both its machine and its key." A tag with no file trusts your key and the machine that asks you, and no other machine, so each machine above is trusted by its file before its first use:

```sh
praxis trust $PREFIX/libexec/praxis/follows $PREFIX/libexec/praxis/git
```

`praxis trust` prints the tag's machines and keys. Until a tag trusts a machine, a command that reads with that tag behaves as follows:

| Command | Without the machine in the tag |
|---|---|
| `praxis query unsigned` | Lists none of the machine's assignments |
| `praxis work` | Does not run the machine |
| `praxis query accepted` | Counts none of the machine's verdicts |

The what-if machine accepts every claim, so the tag a person acts on leaves it out.

## Assigning a machine

`praxis assign <claim> <machine>` writes a standing order that the machine judge the claim and each revision of it. The machine is named by its file, or by its hash once the store holds its bytes:

```sh
praxis assign px-3 $PREFIX/libexec/praxis/follows
```

A store keeps the bytes of each machine it is given, and a worker runs the store's copy. Moving or deleting the file afterward changes nothing in the store.

## A machine of your own

[A first store](02-first-store.md) writes a machine of one line, and [SPEC's section on machines](../SPEC.md#a-machine) states the whole contract: the context on stdin, the trace on stderr, and the exit code. A machine of your own is trusted and assigned by its file, as the installed ones are:

```sh
praxis trust ./mine
praxis assign px-1 ./mine
```

## A changed machine

Praxis names a machine by the SHA-256 of its bytes, so an edited file, or the same machine from a later release of Praxis, is another machine. The store still holds the earlier machine with its assignments and its verdicts, so after a change `praxis work` prints `nothing to work` and the new bytes judge nothing. A revision carries the earlier machine's assignments to the new one:

```sh
praxis revise --machine ./mine --supersedes <the earlier machine's hash>
```

SPEC says "An interface moves a person's tag along a machine's revisions", so the command also adds the new machine to each of your tags that trusts the earlier machine and your key. A tag that does not trust the earlier machine is left as it is.

`praxis query '(image assignment *)'` prints the hash of each machine that has an assignment, and `shasum -a 256 <file>` prints a file's hash. The earlier machine's hash is the one to note before an upgrade of Praxis, since the upgrade replaces the installed files.

SPEC says of a machine's revision that "Nothing is grandfathered", and what a tag trusts decides what is read:

| The tag trusts | Counts | Work to do |
|---|---|---|
| Both, as a revision leaves a tag | Both machines' verdicts | The new machine judges every claim assigned to the earlier one, and each such claim reads `unsigned` until it does |
| The earlier machine alone, after `praxis distrust <the new machine's hash>` | The earlier machine's verdicts | None |
| The new machine alone, after `praxis distrust <the earlier machine's hash>` | The new machine's verdicts | The same |

A machine that is to start with no history is assigned as a new machine and is no revision.
