# Git

A repository enters a store as one claim about a branch's commit. Git's machine judges that claim, git's hook revises it each time the branch moves, and a command machine judges claims about the code at that commit.

```mermaid
flowchart BT
  C["master of /path/to/repository has reached commit A"]
  G(["⇒"])
  T["The tests of the repository pass"]
  C --> G --> T
```

The box at the bottom is the commit claim, which git's machine judges. The ⇒ is a claim with premises, which a command machine judges by running the tests in the files of commit A.

## The commit claim

The commit claim's statement has one form, and the machines read it:

```text
<branch> of <repository> has reached commit <hash>
```

| Part | Holds |
|---|---|
| `<branch>` | The branch's name, with no spaces |
| `<repository>` | The path that `git rev-parse --path-format=absolute --git-common-dir` prints in the repository |
| `<hash>` | The commit's full hash, 40 or 64 hex digits |

## Git's machine

Git's machine is `$PREFIX/libexec/praxis/git`, where `$PREFIX` is [the install's directory](01-install.md#what-an-install-holds). It judges two kinds of claim:

| Claim | The machine | Accepts when |
|---|---|---|
| A commit claim | Runs `git merge-base --is-ancestor <hash> refs/heads/<branch>` in the repository | The commit is in the branch's history |
| A claim with premises, one of which is a commit claim | Puts the commit's files in a temporary directory and asks a model, which may read the files and nothing else | The model is sure that the conclusion holds of that code, taking the other premises as true |

It gives no verdict on any other claim. The second kind needs Claude Code's `claude` on `PATH`.

## Setting up a repository

The hook revises a commit claim that the store already holds, so the first commit claim is written by hand. Run these in the repository, with the store's directory for `<store>`:

```sh
praxis claim --store <store> "master of $(git rev-parse --path-format=absolute --git-common-dir) has reached commit $(git rev-parse master)"
praxis assign --store <store> <the claim> $PREFIX/libexec/praxis/git
praxis trust $PREFIX/libexec/praxis/git
git config praxis.store <store>
git config praxis.machine $PREFIX/libexec/praxis/git
cp $PREFIX/share/praxis/git/reference-transaction "$(git rev-parse --git-common-dir)/hooks/reference-transaction"
```

`<the claim>` is the commit claim's number in the store, such as `px-1`. `praxis trust` adds git's machine to the tag `default`; a tag that does not trust the machine reads none of its assignments, so the hook finds no claim to revise and `praxis work` judges none. With `praxis.tag` set, the same command takes `--tag` and that tag's name. An install holds the hook file at `$PREFIX/share/praxis/git/reference-transaction`, a copy of [`machines/git/reference-transaction`](../machines/git/reference-transaction), and git runs it only when it is executable.

| Setting | Holds | Without it |
|---|---|---|
| `praxis.store` | The store's directory | The hook does nothing |
| `praxis.machine` | The file of git's machine | The hook fails |
| `praxis.tag` | The tag the hook reads the store with | The tag `default` |

## What the hook does

Git runs the hook after each change to a branch. For each branch that moved, the hook finds the current commit claims of that branch that are assigned to git's machine, and it writes one revision that supersedes them: the same statement with the new commit's hash.

The hook writes no first claim and no assignment. A branch with no commit claim in the store, or with one that is not assigned to git's machine, is left alone.

[Truth over time](03-reading.md#truth-over-time) shows what a reader sees as the branch moves.

The hook writes revisions and starts no worker. After a commit, each claim about the code is built again and has no verdict, and [`praxis work`](06-working.md) judges it.

## After an upgrade of Praxis

The hook finds a repository's commit claims by the hash of the file that `praxis.machine` names. A later release of Praxis installs git's machine with other bytes, so the hook finds no claim and writes nothing until the new machine is a revision of the earlier one, which each tag that trusts the earlier one then trusts too:

```sh
praxis revise --store <store> --machine $PREFIX/libexec/praxis/git --supersedes <the earlier machine's hash>
```

[A changed machine](05-machines.md#a-changed-machine) shows how to find the earlier machine's hash and what each tag then reads.

## A command machine

A command machine runs one shell command in the files of a commit, and accepts when the command exits 0. It is a copy of `$PREFIX/libexec/praxis/command` whose last line is `command: <command>`:

```sh
cp $PREFIX/libexec/praxis/command tests-pass
printf '\ncommand: make test\n' >> tests-pass
```

The command is part of the machine's bytes, so a machine with another command is another machine with another hash.

A command machine judges one shape of claim: a claim with a conclusion whose one premise is a commit claim. It gives no verdict on any other claim.

| The command | Verdict |
|---|---|
| Exits 0 | Accept |
| Exits with any other code | Reject |

The machine sends the command's output to its trace.
