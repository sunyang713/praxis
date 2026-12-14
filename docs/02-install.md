# Installing

Homebrew or `make install` builds Praxis from source. An install writes files under one directory, `$PREFIX`, and leaves every store and every named view as it was. A store is a folder `.praxis` that contains claims and a log of the actions written to the store, and a named view is a name for a set of machines and keys that you trust.

## Homebrew

Install Praxis with [Homebrew](https://brew.sh), which builds Praxis from the formula in this repository, [`Formula/praxis.rb`](../Formula/praxis.rb):

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
```

With `--HEAD`, Homebrew builds the repository's latest commit. Keep `--HEAD`: the formula's release, `0.0.0`, is an earlier commit, which installs no skills.

The formula depends on `rustup`, to build, and on `z3`, which the machine `solver` runs. It runs `rustup toolchain install`, which installs the toolchain that [`rust-toolchain.toml`](../rust-toolchain.toml) names, stable Rust and its target `wasm32-unknown-unknown`, and then `make install`. So each install downloads that toolchain and builds Praxis, which takes minutes.

## From a clone

In a clone of this repository, build and install Praxis with `make install`:

```sh
make install prefix="$HOME/.local"
```

## What an install contains

| Path | Contains |
|---|---|
| `$PREFIX/bin/praxis` | The `praxis` command, which serves the command line, the terminal interface, and the MCP server |
| `$PREFIX/libexec/praxis/` | The machines `entails`, `git-commit`, `git-entails`, `oracle`, `solver`, and `what-if`: programs that each run on a claim and prove the claim (exit 0) or do not (exit 1); and the strategy programs [`level`, `propagate-claim`, and `propagate-revise`](21-command-line.md#the-strategy-programs) |
| `$PREFIX/share/man/man1/praxis.1` | The manual page, which `man praxis` shows |
| `$PREFIX/share/praxis/git/reference-transaction` | [Git's hook](11-git.md#setting-up-a-repository), which you copy into a repository's `hooks/` folder |
| `$PREFIX/share/praxis/skills/` | The six [skills](10-agents.md#the-skills), `praxis-ingest`, `praxis-read`, `praxis-revise`, `praxis-what-if`, `praxis-work`, and `praxis-write`, which you link into the skills folder of Claude Code or Codex |

With Homebrew, `$PREFIX` is the directory that `brew --prefix praxis` prints. Homebrew links `bin/praxis` onto `PATH`, and `libexec/` and `share/praxis/` stay under `$PREFIX`.

```mermaid
flowchart LR
  accTitle: What an install writes under PREFIX and what runs each part
  you(("you"))
  session(("a model's session"))
  git[/"git"/]
  subgraph prefix["$PREFIX"]
    praxis[/"bin/praxis: the command line, the terminal interface, and the MCP server"/]
    machines[/"libexec/praxis/: the machines entails, git-commit, git-entails, oracle, solver, and what-if"/]
    manual[/"share/man/man1/praxis.1: the manual page"/]
    hook[/"share/praxis/git/reference-transaction: git's hook"/]
    skills[/"share/praxis/skills/: the six skills"/]
  end
  claude[/"claude"/]
  z3[/"z3"/]
  you -->|runs| praxis
  session -->|runs| praxis
  session -->|reads, through links that you make| skills
  praxis -->|praxis work runs| machines
  git -->|runs a copy in a repository's hooks/| hook
  hook -->|runs praxis claim and praxis revise| praxis
  machines -->|entails, git-entails, oracle, and solver run| claude
  machines -->|solver runs| z3
```

The diagram shows the files that an install writes under `$PREFIX` and what runs each of them, drawn by hand: you and a model's session run the command, a session reads the skills through links that you make, `praxis work` runs the machines, and git runs its copy of the hook, which writes each new commit as a claim and then as a revision through the command. Each circle is an agent, each parallelogram is a file, a folder, or a program outside the graph, named in its label, and each labeled arrow names what runs what.

## Upgrading

Before you upgrade, print the hash of each installed machine with `shasum -a 256 $PREFIX/libexec/praxis/*`, because the upgrade replaces the files. [A changed machine](05-machines.md#a-changed-machine) lists the command that uses each earlier hash. To upgrade with Homebrew, run `brew update` and then `brew upgrade --fetch-HEAD sunyang713/praxis/praxis`, which builds the latest commit again. Homebrew builds with its own copy of the formula, which changes only when Homebrew updates, so a later commit built with an earlier formula can fail. In a clone, run `make install` again. An upgrade replaces the installed files and leaves every store and every named view as it was.

A store is a SQLite database, and each version of Praxis creates the database's tables with one fixed layout. When an upgrade changes those tables, the new version refuses a store that an earlier version made: the command stops before it reads or writes the store, and prints the store's folder and the step to take. Move that folder aside, as with `mv ~/.praxis ~/.praxis.old`, and the next command makes a new store there. Praxis converts no store from one version's tables to another's.

Praxis names a machine by the hash of its bytes, so a file whose bytes the upgrade changed is a new machine. A store contains the bytes of each machine written to it, and the earlier machine's assignments, which ask that it run on claims, and its `sign` actions, which record its runs' exits, still name the earlier machine. Write each new machine as a revision of the earlier one: by the revision, every assignment of the earlier machine applies to the new machine, and the command line adds the new machine to each of your named views that trusts the earlier one and your key. Until you write the revision, the new machine runs on no claim.

## Requirements

| Requirement | Needed for |
|---|---|
| Stable Rust and its target `wasm32-unknown-unknown`, as [`rust-toolchain.toml`](../rust-toolchain.toml) names them | Building from a clone |
| `cargo-nextest` and `cargo-deny` | `make check`, which runs the tests and the license check; `make install` builds and copies with no test |
| An SSH key: the first of `id_mldsa44_ed25519`, `id_ed25519`, `id_ecdsa`, and `id_rsa` in `~/.ssh`, each with its `.pub` file, or the key that `--key FILE` names | Signing each action that you write |
| The key added to ssh-agent with `ssh-add` | Signing with a key that has a passphrase |
| OpenSSH 10.6 or later first on `PATH` | Signing with an `ssh-mldsa44-ed25519` key |
| Claude Code's `claude` on `PATH` | The machines `entails`, `git-entails`, `oracle`, and `solver`, which ask a model |
| `z3` on `PATH` | The machine `solver` |
| `git` on `PATH` | The machine `git-entails` |
