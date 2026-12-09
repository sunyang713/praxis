# Git

A repository enters a store as one claim: the commit at a branch's tip, stated as the bytes git hashes for it. The commit's machine proves that claim when the key it carries signed the commit, git's hook revises the claim each time the branch moves, and the machine `git-entails` runs on claims about the code at that commit.

```mermaid
flowchart BT
  C["The commit at master's tip, as git's bytes"]
  G(["⇒"])
  T["In the repository at `/path/to/repository`, the function `run` takes a lease"]
  C --> G --> T
```

The box at the bottom is the commit's claim, which the commit's machine runs on. The ⇒ is a claim with premises, which `git-entails` runs on by reading the files of that commit.

## The commit's claim

The statement of a commit's claim is the bytes git hashes for the commit: the word `commit`, a space, the commit's length in bytes, a zero byte, and the commit as `git cat-file commit` prints it. This command writes the claim for the commit at master's tip:

```sh
{ printf 'commit %s\0' "$(git cat-file -s master)"; git cat-file commit master; } | praxis claim --store <store>
```

A claim's id is the SHA-256 of its statement, so the command prints one of two ids:

| The repository uses | The claim's id is |
|---|---|
| SHA-256 | The commit's hash, which `git rev-parse master` prints |
| SHA-1 | The SHA-256 of the same bytes, which differs from the commit's hash |

## The commit's machine

The commit's machine is the file `$PREFIX/libexec/praxis/git-commit` followed by the id of one key, where `$PREFIX` is [the install's directory](01-install.md#what-an-install-holds). It proves a commit that the key signed, and it tells that from the statement alone. SPEC says the machine "stands for the agent that holds the key and lets a commit into the repository, as a person's machine stands for a person", so a tag trusts it once for every commit the key signs.

A key's id is the SHA-256 of the public key, in hex. These commands make the machine for the key that git signs commits with, here `~/.ssh/id_ed25519.pub`:

```sh
{ cat $PREFIX/libexec/praxis/git-commit; awk '{printf "%s", $2}' ~/.ssh/id_ed25519.pub | base64 -d | shasum -a 256 | cut -c 1-64 | tr -d '\n'; } > commit-machine
chmod +x commit-machine
```

| The claim's statement | The machine exits |
|---|---|
| A commit with an SSH signature of the key the machine carries | 0: it proves the claim |
| A commit with no signature, with another key's signature, or with a signature that is not SSH's | 1: it does not prove the claim |
| Any other statement | Neither 0 nor 1, so there is nothing to sign |

The file as installed carries no key and gives nothing to sign. The checks a repository runs before a commit exists, such as its tests and its lint, are the work of the agent that holds the key, and Praxis records none of them: the signed commit is their result.

## Claims about the code

The machine `git-entails` is the file `$PREFIX/libexec/praxis/git-entails`. It runs on a claim with premises, one of which is a commit's claim:

| Step | What the machine does |
|---|---|
| Finds the repository | Reads each absolute path between backticks in the conclusion and the other premises, and takes the first folder that is a repository holding the commit |
| Reads the code | Puts the commit's files in a temporary directory |
| Asks a model | Asks a model, which may read those files and nothing else, whether the conclusion holds of that code, taking the other premises as true, and proves the claim when the model says yes |

A claim about code therefore names its repository's folder in its own words, as the conclusion in the diagram does. The machine gives nothing to sign on a claim with no commit among its premises, or one whose words name no folder that holds the commit. It needs Claude Code's `claude` on `PATH`.

## Setting up a repository

The hook revises a commit's claim that the store already holds, so the first one is written by hand. Run these in the repository, with the store's directory for `<store>` and the file made above for `commit-machine`:

```sh
{ printf 'commit %s\0' "$(git cat-file -s master)"; git cat-file commit master; } | praxis claim --store <store>
praxis assign --store <store> <the claim> commit-machine
praxis trust commit-machine $PREFIX/libexec/praxis/git-entails
praxis work --store <store>
git config praxis.store <store>
git config praxis.branch master
cp $PREFIX/share/praxis/git/reference-transaction "$(git rev-parse --git-common-dir)/hooks/reference-transaction"
```

`<the claim>` is the id that `praxis claim` printed. `praxis trust` adds both machines to the tag `default`, and `praxis work` runs the commit's machine, which proves the commit. An install holds the hook file at `$PREFIX/share/praxis/git/reference-transaction`, a copy of [`machines/git/reference-transaction`](../machines/git/reference-transaction), and git runs it only when it is executable.

| Setting | Holds | Without it |
|---|---|---|
| `praxis.store` | The store's directory | The hook does nothing |
| `praxis.branch` | The name of the one branch the hook follows | The hook does nothing |

## What the hook does

Git runs the hook after each change to a branch. When the branch that `praxis.branch` names moves, the hook writes the commit at the new tip as a revision of the commit at the earlier tip. It reads no parent and walks no history, and a change to any other branch writes nothing.

| After the hook | Reading |
|---|---|
| Before `praxis work` runs | The new commit's claim is not accepted, and the earlier commit's claim is still current beside it |
| After `praxis work` | The commit's machine has proved the new commit's claim, the earlier one is revised, and each claim about the code is built again with the new commit and has no `sign` |

The hook writes revisions and runs no machine, so [`praxis work`](06-working.md) does both runs. The hook writes no first claim: where the store does not hold the earlier tip's claim, `praxis revise` refuses, the hook prints the refusal, and the commit stands. A branch moved back to a commit it was at before reads both commits' claims as current, as SPEC states of [a restatement](../SPEC.md#revised-and-current).

[Truth over time](03-reading.md#truth-over-time) shows what an agent sees as the branch moves.

## After an upgrade of Praxis

The commit's machine is a file made from the installed `git-commit`, and a store keeps the bytes it was given, so an upgrade changes neither. To run a later release's machines, make `commit-machine` again and write each new file as a revision of the earlier machine, which each tag that trusts the earlier one then trusts too:

```sh
praxis revise --store <store> --machine commit-machine --revises <the earlier machine's hash>
praxis revise --store <store> --machine $PREFIX/libexec/praxis/git-entails --revises <the earlier machine's hash>
```

[A changed machine](05-machines.md#a-changed-machine) shows how to find an earlier machine's hash and what each tag then reads.
