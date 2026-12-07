# Praxis

Praxis keeps a graph of claims and a signed record of which programs judged each one. A claim is a statement that is true or false, and it can name other claims as its premises. A machine is any executable that reads a claim and exits 0 to accept it or 1 to reject it: a test suite, a calculator, a model, or a prompt that asks you. Every verdict is signed with an SSH key and kept forever, and whether a claim reads as accepted depends on which machines and keys you trust. A store is a `.praxis/` directory, found the way git finds `.git`.

```mermaid
flowchart LR
  you["You, a model's session, or a script"]
  store[(".praxis/: the log of signed actions")]
  worker["praxis work"]
  machine["A machine: a claim in, exit 0 or 1 out"]
  read["A reading with the machines and keys you trust"]
  you -- "claims and assignments" --> store
  store -- "claims waiting for a machine" --> worker
  worker -- "a claim on stdin" --> machine
  machine -- "its verdict" --> worker
  worker -- "the verdict, signed" --> store
  store --> read
```

## An example

A claim says that the tests of a repository pass, and its premise says that master has reached commit A. A machine that runs the tests at commit A accepts the claim, so it reads as accepted. When master moves to commit B, git's hook writes "master has reached commit B" as a revision of the premise. The claim no longer reads as accepted until the test machine accepts it again at commit B, and the earlier verdict stays on record as true of commit A.

A ticket tracker's ideas map onto the same graph:

| A ticket tracker | Praxis |
|---|---|
| A ticket | A claim |
| Blocked by | A premise |
| An assignee | A machine assigned to the claim, such as one that asks a person |
| To do, in progress, done | Read from the verdicts and never set: unsigned, leased, accepted |
| A board | A query |

## Install

Praxis builds from source:

```sh
make install PREFIX="$HOME/.local"
```

The command puts `praxis` in `$PREFIX/bin` and the machines `command`, `follows`, `git`, `oracle`, and `what-if` in `$PREFIX/libexec/praxis/`. A machine is its bytes, and the same source built with the same toolchain gives the same bytes. When an install replaces a machine with other bytes, each tag in `~/.config/praxis/tags/` that trusts the replaced machine also trusts the new one, so the replaced machine's verdicts keep counting, the claims assigned to it stay with it, and a new assignment goes to the new one.

| Requirement | Needed for |
|---|---|
| Rust 1.100.1, the version in [`rust-toolchain.toml`](rust-toolchain.toml) | Building |
| An SSH key in `~/.ssh`: the first of `id_mldsa44_ed25519`, `id_ed25519`, `id_ecdsa`, and `id_rsa`. Praxis never asks for a passphrase, so a key with one signs while ssh-agent holds it, after `ssh-add` | Signing every action |
| OpenSSH 10.6 or later first on `PATH` | Signing with an `ssh-mldsa44-ed25519` key |
| Claude Code's `claude` on `PATH` | `follows`, `oracle`, and `git` on a claim with premises, which ask a model |
| `git` and `sh` on `PATH` | `git` and `command` |

## Use

A command opens the nearest `.praxis/` above the directory it runs in, or `~/.praxis/` when there is none. `--store DIR` opens `DIR/.praxis/` and creates it on first use. A claim is named by its number in the store, such as `px-3`, or by its hash.

| Command | Does |
|---|---|
| `praxis tui` | Opens the terminal interface, where `?` shows the keys |
| `praxis claim "<statement>"` | Writes a claim |
| `praxis claim --premise <claim>... --conclusion <claim>` | Writes a claim that its premises give its conclusion |
| `praxis claim --premise <claim>...` | Writes a claim that its premises are not all true |
| `praxis revise ... --supersedes <claim>...` | Writes a revision of a claim or a machine |
| `praxis assign <claim> <machine>` | Assigns a machine to judge a claim |
| `praxis withdraw <assign action>...` | Removes those assignments |
| `praxis work [QUERY]` | Runs each trusted machine on the claims ready for it, and signs the verdicts with your key |
| `praxis query '<query>'` | Reads the store, such as `'(accepted *)'` |
| `praxis diff` | Shows what one reading has made worse than another |
| `praxis trust` and `praxis distrust` | Change which machines and keys a tag trusts |
| `praxis mcp` | Serves the store to a model's session over MCP |

`praxis` with no command prints every option. A tag is a file in `~/.config/praxis/tags/` that lists machines and keys. Without one, the tag `default` trusts your own key and the machine that asks you.

## A sample

[`sample/Makefile`](sample/Makefile) writes SPEC's fleet into an empty store, assigns the what-if machine to its statements and `follows` to its two claims with premises, and makes a tag that trusts both. The tag holds the what-if machine, so what it reads as accepted is supposed, not known.

```sh
make -C sample store STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis query --store /tmp/fleet --tag fleet accepted
make -C sample change STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis diff --store /tmp/fleet --tag fleet <revise action>
```

The change revises "The fleet has 100 nodes" to 10 nodes, `follows` rejects the claim built again from it, and the diff shows the capacity and the peak load no longer following, with the revision as the cause. The revise action is the one that the history of px-10 names, in `praxis tui --store /tmp/fleet`.

## Git's hook and a command machine

A repository enters a store as one claim, "<branch> of <repository> has reached commit <hash>", which git's machine judges, where the repository is the path that `git rev-parse --path-format=absolute --git-common-dir` prints. Git's hook is the file [`git/reference-transaction`](git/reference-transaction): copied into the repository's `hooks/` folder, with `git config praxis.store <store>` and `git config praxis.machine $PREFIX/libexec/praxis/git`, it revises that claim each time the branch moves, through `praxis query` and `praxis revise`.

A command machine is a copy of `$PREFIX/libexec/praxis/command` whose last line is `command: <command>`. It judges a claim whose one premise is a repository's commit claim by running the command in the files of that commit, and it accepts when the command exits 0.

## With Claude Code or Codex

```sh
claude mcp add praxis -- praxis mcp
codex mcp add praxis -- praxis mcp
```

The server offers two tools: `query` reads the store, and `mutate` writes to it. The folder [`plugin/`](plugin) is a Claude Code plugin that starts this server and whose skill `praxis:author` has a session write claims by SPEC's author's loop: `claude --plugin-dir plugin`.

## Further reading

| File | Holds |
|---|---|
| [SPEC.md](SPEC.md) | The design, derived from nine statements |
| [vectors/](vectors) | Claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes, and `key.pub`, the key that signed the actions |
| [AGENTS.md](AGENTS.md) | Instructions for a coding agent that works on Praxis |
| [CONTRIBUTING.md](CONTRIBUTING.md) | What an outside contribution needs |

## License

Licensed under AGPL-3.0-only. See [LICENSE](LICENSE).
