# Git

A store represents a repository by one claim, the commit at a branch's tip, whose statement is the bytes that git hashes for the commit. The commit's machine contains the id of one key, and proves that claim when that key signed the commit. Each time the branch moves, git's hook writes the commit at the new tip as a revision of the claim. The machine `git-entails` runs on claims about the code at a commit.

```mermaid
flowchart BT
  accTitle: Commit B revises commit A, and the claim about the code waits for git-entails at B
  A["commit A, master's earlier tip"]:::revised
  B["commit B, master's tip"]:::accepted
  KA(["{commit A} ⇒ run takes a lease"]):::accepted
  KB(["{commit B} ⇒ run takes a lease"]):::notaccepted
  T["the function run takes a lease"]:::notaccepted
  ge[["git-entails"]]
  A --> KA
  B --> KB
  KA --> T
  KB --> T
  A -.->|revised by| B
  KA -.->|revised by| KB
  KA ---|proved| ge
  KB ---|unsigned| ge
  classDef revised fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The diagram is the store after one commit, drawn by hand. Master moved from commit A to commit B, so git's hook wrote B as a revision of A, and the commit's machine proved B. Propagation wrote the claim about the code again with B as its premise, and the assignment of `git-entails` applies to it, unsigned. Until `git-entails` proves the claim at B, "the function run takes a lease" is not derived. Green is accepted, gray is not accepted, and gray with a dashed border is revised.

## The commit's claim

The statement of a commit's claim is the bytes git hashes for the commit: the word `commit`, a space, the commit's length in bytes, a zero byte, and the commit as `git cat-file commit` prints it. Write the claim for the commit at master's tip with `praxis claim`, which reads the statement from its standard input:

```sh
{ printf 'commit %s\0' "$(git cat-file -s master)"; git cat-file commit master; } | praxis claim --store <store>
```

A claim's id is the SHA-256 of its statement, so `praxis claim` prints one of two ids, by the hash that the repository uses:

| The repository uses | The claim's id is |
|---|---|
| SHA-256 | The commit's hash, which `git rev-parse master` prints |
| SHA-1 | The SHA-256 of the same bytes, which differs from the commit's hash |

## The commit's machine

The commit's machine is the bytes of the file `$PREFIX/libexec/praxis/git-commit` and then the id of one key, where `$PREFIX` is [the install's directory](02-install.md#what-an-install-contains). The machine proves a commit that the key signed, and the machine decides from the statement alone whether the key signed the commit. SPEC says the machine "stands for the agent that holds the key and lets a commit into the repository, as a person's machine stands for a person", so an agent trusts it once for every commit the key signs.

A key's id is the SHA-256 of the public key's encoding in the SSH protocol, in 64 hex digits. Create the machine, in the file `commit-machine`, for the key that git signs your commits with, here `~/.ssh/id_ed25519.pub`:

```sh
{ cat $PREFIX/libexec/praxis/git-commit; awk '{printf "%s", $2}' ~/.ssh/id_ed25519.pub | base64 -d | shasum -a 256 | cut -c 1-64 | tr -d '\n'; } > commit-machine
chmod +x commit-machine
```

| The claim's statement | The machine exits |
|---|---|
| A commit with an SSH signature of the key whose id the machine contains | 0: it proves the claim |
| A commit with no signature, with another key's signature, or with a signature that is not SSH's | 1: it does not prove the claim |
| Any other statement | 2, which leaves nothing to sign |

The installed file alone, with no key's id after its bytes, exits 2 on every claim and leaves nothing to sign. The checks that a repository runs before a commit exists, such as its tests and its lint, are the work of the agent that holds the key. Praxis records only their result, the signed commit.

## Claims about the code

The machine `git-entails` is the file `$PREFIX/libexec/praxis/git-entails`. It runs on a claim with premises, and on a NOT, exactly one of whose premises is a commit's claim, in three steps:

1. The machine finds the repository: it reads each absolute path between backticks in the conclusion and the other premises, and takes the first folder that is a repository containing the commit.
2. The machine puts the commit's files in a temporary directory.
3. The machine asks a model, which reads only those files, whether the conclusion is true of that code with the other premises taken as true, or, for a NOT, whether the other premises cannot all be true of that code, and proves the claim when the model says yes.

So name the repository's folder, as an absolute path between backticks, in the words of each claim about code, as the conclusion in the diagram does. The machine exits 2 and leaves nothing to sign when no premise or more than one is a commit, or when no path between backticks names a folder that contains the commit. The machine runs Claude Code's `claude` from `PATH`, so install Claude Code and log in to `claude`.

## Setting up a repository

The hook assigns no machine, and an assignment to a commit's claim also names the machine on each revision of that claim. So write the first commit's claim yourself and assign the commit's machine to it. Run these commands in the repository, with the store's directory in place of `<store>`, the id that `praxis claim` prints in place of `<the claim>`, and the file that you made earlier as `commit-machine`:

```sh
{ printf 'commit %s\0' "$(git cat-file -s master)"; git cat-file commit master; } | praxis claim --store <store>
praxis assign --store <store> <the claim> commit-machine
praxis trust commit-machine $PREFIX/libexec/praxis/git-entails
praxis work --store <store>
git config praxis.store <store>
git config praxis.branch master
cp $PREFIX/share/praxis/git/reference-transaction "$(git rev-parse --git-common-dir)/hooks/reference-transaction"
```

`praxis trust` adds both machines to the named view `default`, and `praxis work` then runs the commit's machine, which proves the commit. An install puts the hook file at `$PREFIX/share/praxis/git/reference-transaction`, a copy of [`machines/git/reference-transaction`](../machines/git/reference-transaction). Git runs the hook only when the file is executable. The installed file is executable, and `cp` copies the file with its mode.

| Setting | Value | Without it |
|---|---|---|
| `praxis.store` | The store's directory | The hook does nothing |
| `praxis.branch` | The name of the one branch the hook watches | The hook does nothing |

## What the hook does

Git runs the hook after each change to a branch. When the branch that `praxis.branch` names moves, the hook writes the commit at the new tip as a revision of the commit at the earlier tip. The hook reads only those two tips, never a parent or the history. A change to any other branch writes nothing.

Until `praxis work` runs, the new commit's claim is not accepted, and the earlier commit's claim is still current beside it. The revision propagates: propagation, a strategy that an agent runs outside the core, writes the propagated revision of each claim about the code, which names the new commit, and a propagated revision has no `sign`. After `praxis work`, the commit's machine has proved the new commit's claim, so the earlier one is revised, and `git-entails` has run on the propagated revision of each claim about the code.

The hook writes the revision and runs no machine. So after a commit, run [`propagate-claim` and `propagate-revise`](21-command-line.md#propagate-claim-and-propagate-revise), which write the propagated revision of each claim about the code and its `revise`, and then [`praxis work`](07-working.md), which runs the commit's machine and then `git-entails`:

```sh
$PREFIX/libexec/praxis/propagate-claim --store <store>
$PREFIX/libexec/praxis/propagate-revise --store <store>
praxis work --store <store>
```

The hook writes the earlier tip's claim and the new tip's claim with `praxis claim`, then the revision with `praxis revise`, and nothing else. `praxis claim` writes nothing for a claim already in the store. If the earlier tip's claim was not in the store, no machine is assigned to it, so the new tip's claim stays not accepted until you assign the commit's machine to either claim. After a branch moves back to a commit it was at before, both commits' claims are current in an agent's view, as SPEC states of [a restatement](../SPEC.md#revised-and-current).

[Revisions](08-revisions.md#a-claim-about-code-as-the-code-changes) shows what an agent sees as the branch moves.

## After an upgrade of Praxis

The commit's machine is a file made from the installed `git-commit`, and a store contains each machine's bytes as they were written, so an upgrade changes neither. To run a later release's machines, create `commit-machine` again and write each new file as a revision of the earlier machine. `praxis revise` also adds the new machine to each of your named views that trusts the earlier machine and your key:

```sh
praxis revise --store <store> --machine commit-machine --revises <the earlier machine's hash>
praxis revise --store <store> --machine $PREFIX/libexec/praxis/git-entails --revises <the earlier machine's hash>
```

[A changed machine](05-machines.md#a-changed-machine) shows how to find an earlier machine's hash and which `sign` actions then count in each named view.
