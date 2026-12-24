# Git

A store represents a git commit by one claim, whose statement is the bytes that git hashes for the commit. The commit's machine contains the id of one key, and proves a commit's claim when that key signed the commit. Each time a branch moves, git's hook writes the claim of the commit at the branch's new tip. The machine `git-entails` proves a claim about the code at a commit, a claim with premises whose one commit premise is that commit. The store records no order between commits, so a claim about the code at one commit stays true of that commit after the branch moves on.

```mermaid
flowchart BT
  accTitle: A claim about the code at commit A, and the same claim written again at commit B
  A["commit A, master's earlier tip"]:::accepted
  B["commit B, master's tip"]:::accepted
  KA(["{commit A} ⇒ at A, open checks signatures"]):::accepted
  KB(["{commit B} ⇒ at B, open checks signatures"]):::notaccepted
  TA["at commit A, the function open checks each signature"]:::accepted
  TB["at commit B, the function open checks each signature"]:::notaccepted
  gc[["the commit's machine"]]
  ge[["git-entails"]]
  A --> KA
  KA --> TA
  B --> KB
  KB --> TB
  A ---|proved| gc
  B ---|proved| gc
  KA ---|proved| ge
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The diagram is a store after one commit, drawn by hand. Master moved from commit A to commit B, git's hook wrote B's claim, and the commit's machine proved both commits. `git-entails` proved the claim about the code at A, so "at commit A, the function open checks each signature" is derived. The same claim about the code at B is written and not yet run, so its conclusion is not derived. Green is accepted, gray is not accepted, and each plain line is a `sign` of a machine's exit, labeled with the run's result.

## The commit's claim

The statement of a commit's claim is the bytes git hashes for the commit: the word `commit`, a space, the commit's length in bytes, a zero byte, and the commit as `git cat-file commit` prints it. Write the claim for the commit at master's tip with `praxis claim`, which reads the statement from its standard input and signs with the private key that `--key` names, here the key that `praxis key me` made in the store's folder:

```sh
{ printf 'commit %s\0' "$(git cat-file -s master)"; git cat-file commit master; } | praxis claim --store <store> --key me
```

A claim's id is the SHA-256 of its statement, so `praxis claim` prints one of two ids, by the hash that the repository uses:

| The repository uses | The claim's id is |
|---|---|
| SHA-256 | The commit's hash, which `git rev-parse master` prints |
| SHA-1 | The SHA-256 of the same bytes, which differs from the commit's hash |

Writing a claim already in the store writes nothing and prints the claim's id, so the same command prints the id of a commit's claim that git's hook wrote.

## The commit's machine

The commit's machine is the bytes of the file `$PREFIX/libexec/praxis/git-commit` and then the id of one key of git's, a key that signs commits, where `$PREFIX` is [the install's directory](02-install.md#what-an-install-contains). The machine proves a commit that the key signed, and the machine decides from the statement alone whether the key signed the commit, so an agent trusts the machine once for every commit that the key signs.

A key's id is the SHA-256 of the public key's encoding in the SSH protocol, in 64 hex digits. Create the machine, in the file `commit-machine`, for the key that git signs your commits with, here `~/.ssh/id_ed25519.pub`:

```sh
{ cat $PREFIX/libexec/praxis/git-commit; awk '{printf "%s", $2}' ~/.ssh/id_ed25519.pub | base64 -d | shasum -a 256 | cut -c 1-64 | tr -d '\n'; } > commit-machine
chmod +x commit-machine
```

| The claim | The machine exits |
|---|---|
| A commit with an SSH signature of the key whose id the machine contains | 0: it proves the claim |
| A commit with no signature, with another key's signature, or with a signature that is not SSH's | 1: it does not prove the claim |
| Any other claim | 1: the claim is not of the form that the machine checks, and the machine does not prove it |

The installed file alone, with no key's id after its bytes, exits 1 on every claim, so it proves none. The checks that a repository runs before a commit exists, such as its tests and its lint, are the work of the agent that holds the key. Praxis records only their result, the signed commit.

## Claims about the code

The machine `git-entails` is the file `$PREFIX/libexec/praxis/git-entails`. It runs on a claim with premises, and on a NOT, exactly one of whose premises is a commit's claim, in three steps:

1. The machine finds the repository: it reads each absolute path between backticks in the conclusion and the other premises, and takes the first folder that is a repository containing the commit.
2. The machine puts the commit's files in a temporary directory.
3. The machine asks a model, which reads only those files, whether the conclusion is true of that code with the other premises taken as true, or, for a NOT, whether the other premises cannot all be true of that code, and proves the claim when the model says yes.

So name the repository's folder, as an absolute path between backticks, in the words of each claim about the code, and name the commit too, since a statement names each version on which its truth depends:

```text
At commit <hash> of the repository at `/home/you/app`, the function `open` checks each signature
```

Put the commit's hash, which `git rev-parse master` prints, in place of `<hash>`.

| The claim | `git-entails` exits |
|---|---|
| A statement, a claim with no commit premise or with more than one, or a claim that names no absolute path between backticks | 1: the claim is not of the form that the machine checks, and the machine does not prove it |
| A claim whose paths name no repository that contains the commit | 1: it does not prove the claim |
| Any other claim | 0 when the model proves the claim, and 1 when it does not |

The machine runs Claude Code's `claude` from `PATH`, so install Claude Code and log in to `claude`.

## Setting up a repository

Create `commit-machine` as the section on the commit's machine shows, then add it and `git-entails` to the store's named view `default`, trust and assign both, and copy the hook into the repository. Run these commands in the repository, with the store's directory in place of `<store>`, and with the key that each machine's line `machine KEY HASH` gives in place of `<the commit machine's key>` and `<the key of git-entails>`:

```sh
praxis view machine --store <store> commit-machine
praxis view machine --store <store> $PREFIX/libexec/praxis/git-entails
praxis view trust --store <store> <the commit machine's key> <the key of git-entails>
praxis view assign --store <store> <the commit machine's key> '(match "committer ")'
praxis view assign --store <store> <the key of git-entails> '(image (converse premise) (match "committer "))'
git config praxis.store <store>
git config praxis.branch master
cp $PREFIX/share/praxis/git/reference-transaction "$(git rev-parse --git-common-dir)/hooks/reference-transaction"
```

`praxis view machine` copies a program into the store's folder, makes the machine's key there, and prints the named view's lines, among them the machine's line beside the hash of the program, which `shasum -a 256` prints. `praxis view trust` adds both keys to those that the named view `default` trusts. `praxis view assign` gives each machine the claims of its form: the first query selects the statements that are commits, by the word `committer` and the space after it that every commit contains, and the second the claims with such a premise. `praxis work` runs each machine on the claims that the goals need and that its query selects, so the commit's machine proves the commits and `git-entails` the claims about the code. An install puts the hook file at `$PREFIX/share/praxis/git/reference-transaction`, a copy of [`machines/git/reference-transaction`](../machines/git/reference-transaction). Git runs the hook only when the file is executable. The installed file is executable, and `cp` copies the file with its mode.

| Setting | Value | Without it |
|---|---|---|
| `praxis.store` | The store's directory | The hook does nothing |
| `praxis.branch` | The name of the one branch the hook watches | The hook does nothing |

The hook runs only when the branch moves, so write the claim of the commit at the branch's tip now, with the command of the section on the commit's claim.

## What the hook does

Git runs the hook after each change to a branch. When the branch that `praxis.branch` names moves to a commit, the hook gives the statement of the commit at the new tip to `praxis work -`, which runs each assigned machine of the store's named view `default` whose query selects that statement's claim on it, and signs each exit with the machine's key. The hook has no key of its own. The commit's claim enters the store with the first `sign` of a run's exit, so the commit's machine writes the claim that it proves, and a store whose named view assigns no machine receives no claim. The hook reads only the new tip, never a parent or the history. A change to any other branch, or the deletion of the branch, writes nothing. If `praxis work` fails, the hook exits 1.

## Proving a claim about the code

Write the claim about the code, write the claim that the commit implies it, make the claim about the code a goal, and run the work:

```sh
{ printf 'commit %s\0' "$(git cat-file -s master)"; git cat-file commit master; } | praxis claim --store <store> --key me
praxis claim --store <store> --key me 'At commit <hash> of the repository at `/home/you/app`, the function `open` checks each signature'
praxis claim --store <store> --key me --premise <the commit's claim> --conclusion <the claim about the code>
praxis view goal --store <store> <the claim about the code>
praxis work --store <store>
```

The first command prints the id of the commit's claim, the second and the third each print the id of the claim that they write, and each later command takes a claim by its number or its id. The goal needs the claim with premises and its premise, the commit's claim, so `praxis work` runs each machine on the claim of its form: the commit's machine proves the commit, and `git-entails` the claim with premises. Neither runs on the claim about the code, a statement, which is accepted once it is derived.

After the branch moves to a later commit, the claim about the earlier commit stays true and accepted. To check the same property of the later commit, write the claim again with the later commit in its words and as its premise, make it a goal, and take the earlier claim out of the goals with `praxis view goal --remove`. [Corrections](08-revisions.md#what-stays) states why both claims stay in the store.

## After an upgrade of Praxis

`commit-machine` is a file made from the installed `git-commit`, and Praxis keeps the bytes of each assigned machine in the store's folder, in `.praxis/machines/`, so an upgrade changes neither, and `praxis work` runs the earlier machines until you assign the new ones. To run a later release's machines, create `commit-machine` again, then add it and the new `git-entails`, trust and assign the two new keys, and remove the earlier two:

```sh
praxis view machine --store <store> commit-machine
praxis view machine --store <store> $PREFIX/libexec/praxis/git-entails
praxis view trust --store <store> <the two new machines' keys>
praxis view assign --store <store> <the new commit machine's key> '(match "committer ")'
praxis view assign --store <store> <the new key of git-entails> '(image (converse premise) (match "committer "))'
praxis view assign --store <store> --remove <the earlier two machines' keys>
```

[A changed machine](05-machines.md#a-changed-machine) shows which `sign` actions then count in each named view.
