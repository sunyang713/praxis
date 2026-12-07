# Praxis

Praxis keeps a graph of claims and a signed record of which programs accepted or rejected each claim. A claim is a statement that is true or false, and a claim can name other claims as its premises. A program that judges claims is a machine: any executable that reads a claim on stdin and exits 0 to accept, 1 to reject, and any other code for no verdict. A test suite, a calculator, and a program that asks a model or a person can each be a machine. An assignment names a machine that is to judge a claim, and whoever runs the machine signs its verdict with an SSH key. A store is a `.praxis/` directory, found the way git finds `.git`, and the store keeps every claim, assignment, and signed verdict. A verdict counts for a reader who trusts both its machine and its key, and a tag, a file in `~/.config/praxis/tags/`, lists the machines and keys that one reading trusts. The `praxis` command writes claims, runs machines, and reads a store, and it serves a store to Claude Code and Codex. [SPEC.md](SPEC.md) holds the design.

```mermaid
flowchart LR
  author["An author: a person, a model's session, or a script"]
  store[(".praxis/: the log of signed actions")]
  worker["praxis work"]
  machine["A machine: a claim in, exit 0 or 1 out"]
  read["A reading with the machines and keys of a tag"]
  author -- "claims and assignments" --> store
  store -- "unsigned assignments" --> worker
  worker -- "a claim on stdin" --> machine
  machine -- "its verdict" --> worker
  worker -- "the verdict, signed" --> store
  store --> read
```

## Tests across two commits

The claim "the tests of praxis pass" is the conclusion of a claim with premises whose one premise is "master of praxis has reached commit A". A test machine runs the tests at commit A and accepts the claim with premises, git's machine accepts the premise, and the conclusion follows. When master moves to commit B, git's hook writes "master of praxis has reached commit B" as a revision of the premise, and the revision builds the claim with premises again with commit B in the premise's place. Once git's machine accepts the new premise, the conclusion no longer follows until the test machine accepts the new claim with premises. The verdict on commit A stays on record.

## A ticket tracker's notions

Each notion of a ticket tracker has a counterpart in the graph:

| A ticket tracker | Praxis |
|---|---|
| A ticket | A claim |
| Blocked by | A premise |
| An assignee | A machine assigned to the claim, such as one that asks a person |
| To do, in progress, done | Read from the verdicts and never set: unsigned, leased, accepted |
| A board | A query |

## Install

`make install` builds Praxis from source:

```sh
make install PREFIX="$HOME/.local"
```

The install puts `praxis` in `$PREFIX/bin` and the machines `command`, `follows`, `git`, `oracle`, and `what-if` in `$PREFIX/libexec/praxis/`. A machine is its bytes, and the same source built with the same toolchain gives the same bytes. An install changes no store and no tag. A machine with other bytes is another machine, and `praxis revise --machine <file> --supersedes <the earlier machine's hash>` writes it as a revision of the earlier one. A tag that trusts both then counts the earlier machine's verdicts, and reads the new machine as assigned to each claim the earlier one was assigned, with no verdict yet.

| Requirement | Needed for |
|---|---|
| Rust 1.100.1, the version in [`rust-toolchain.toml`](rust-toolchain.toml) | Building |
| An SSH key in `~/.ssh`: the first of `id_mldsa44_ed25519`, `id_ed25519`, `id_ecdsa`, and `id_rsa` | Signing every action |
| ssh-agent holding the key, after `ssh-add` | Signing with a key that has a passphrase |
| OpenSSH 10.6 or later first on `PATH` | Signing with an `ssh-mldsa44-ed25519` key |
| Claude Code's `claude` on `PATH` | The machines `follows` and `oracle`, and `git` on a claim with premises, which ask a model |
| `git` and `sh` on `PATH` | The machines `git` and `command` |

## Commands

Each command opens the nearest `.praxis/` above the directory it runs in, or `~/.praxis/` when there is none. `--store DIR` opens `DIR/.praxis/` and creates the directory on first use. Commands name a claim by its number in the store, such as `px-3`, or by its hash. `--tag TAG` reads with a tag's machines and keys, and a command that names no tag reads with the tag `default`. A tag with no file trusts the signing key in `~/.ssh` and the machine that asks the key's holder.

| Command | Does |
|---|---|
| `praxis tui` | Opens the terminal interface, where `?` lists the keyboard shortcuts |
| `praxis claim "<statement>"` | Writes a claim |
| `praxis claim --premise <claim>... --conclusion <claim>` | Writes a claim that its premises give its conclusion |
| `praxis claim --premise <claim>...` | Writes a claim that its premises are not all true |
| `praxis revise ... --supersedes <claim>...` | Writes a revision of a claim or a machine |
| `praxis assign <claim> <machine>` | Assigns a machine to judge a claim |
| `praxis withdraw <assign action>...` | Ends the assignments that the named `assign` actions made |
| `praxis work [QUERY]` | Runs each trusted machine on its ready claims, and signs each verdict with the key in `~/.ssh` |
| `praxis query '<query>'` | Reads the store with a query, an s-expression such as `'(accepted *)'` |
| `praxis diff` | Lists the claims that one reading reads worse than another: no longer accepted, or newly in a contradiction |
| `praxis trust` and `praxis distrust` | Add machines and keys to a tag, or remove them |
| `praxis mcp` | Serves the store to a model's session over MCP, the Model Context Protocol |

`praxis` with no command prints every option.

## The fleet sample

[`sample/Makefile`](sample/Makefile) writes SPEC's example fleet into an empty store: seven statements about the fleet's nodes, capacity, and peak load, and two claims with premises. The Makefile assigns the what-if machine to the seven statements and `follows` to the two claims with premises, and makes a tag that trusts both machines. `follows` asks a model whether a claim's premises give its conclusion. The what-if machine reads nothing and accepts, so the claims the tag reads as accepted are supposed rather than known.

```sh
make -C sample store STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis query --store /tmp/fleet --tag fleet accepted
make -C sample change STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis diff --store /tmp/fleet --tag fleet <revise action>
```

The `change` target revises "The fleet has 100 nodes" to "The fleet has 10 nodes". The revision builds the claim with premises about the fleet's capacity again, and `follows` rejects the new claim. The diff lists "The fleet's capacity is 100,000 requests a second" and "The fleet serves its peak load" as no longer following, and it names the revision as the cause. The `<revise action>` argument is the id of that revision's `revise` action, which the history of px-10 shows in `praxis tui --store /tmp/fleet`.

## Git's hook and a command machine

Git's hook keeps a repository's commit claim current in a store, and a command machine judges claims about that commit by running a command in its files. A repository enters a store as one claim, "<branch> of <repository> has reached commit <hash>", and git's machine judges that claim. The repository in the statement is the path that `git rev-parse --path-format=absolute --git-common-dir` prints. Git's hook, the file [`git/reference-transaction`](git/reference-transaction), revises the claim through `praxis query` and `praxis revise` each time the branch moves. Three steps install the hook in a repository:

1. Copy `git/reference-transaction` into the repository's `hooks/` folder.
2. Run `git config praxis.store <store>`.
3. Run `git config praxis.machine $PREFIX/libexec/praxis/git`.

A command machine is a copy of `$PREFIX/libexec/praxis/command` whose last line is `command: <command>`. It judges a claim whose one premise is a repository's commit claim: it runs the command in the files of that commit and accepts when the command exits 0.

## Claude Code and Codex

`praxis mcp` serves a store to Claude Code and to Codex:

```sh
claude mcp add praxis -- praxis mcp
codex mcp add praxis -- praxis mcp
```

The server has two tools: `query` reads the store, and `mutate` writes actions to the store. The folder [`plugin/`](plugin) is a Claude Code plugin that starts the server. The plugin's skill `praxis:author` has a session write claims by the author's loop in SPEC, and `claude --plugin-dir plugin` loads the plugin.

## Other files

| File | Holds |
|---|---|
| [SPEC.md](SPEC.md) | The design, derived from nine statements |
| [vectors/](vectors) | Claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes; the folder's `key.pub` is the key that signed the actions |
| [AGENTS.md](AGENTS.md) | Instructions for a coding agent that works on Praxis |
| [CONTRIBUTING.md](CONTRIBUTING.md) | What an outside contribution needs |

## License

Praxis's license is AGPL-3.0-only, and [LICENSE](LICENSE) holds the license's text.
