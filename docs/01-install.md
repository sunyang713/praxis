# Installing

Homebrew or `make install` builds Praxis from source, and an install changes no store and no tag.

## Homebrew

[Homebrew](https://brew.sh) builds Praxis from the formula in this repository, [`Formula/praxis.rb`](../Formula/praxis.rb):

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install sunyang713/praxis/praxis
```

## From a clone

`make install` builds Praxis from a clone of this repository:

```sh
make install PREFIX="$HOME/.local"
```

## What an install holds

| Path | Holds |
|---|---|
| `$PREFIX/bin/praxis` | The `praxis` command, which serves the command line, the terminal interface, and the MCP server |
| `$PREFIX/libexec/praxis/` | The machines `command`, `follows`, `git`, `oracle`, and `what-if` |

With Homebrew, `$PREFIX` is the directory that `brew --prefix praxis` prints.

## Upgrading

An upgrade replaces the files above and changes no store and no tag. A store keeps the bytes of each machine it was given, so the earlier machines keep their assignments and their verdicts, and the new files judge nothing until each is written as a revision. Before an upgrade, `shasum -a 256 $PREFIX/libexec/praxis/*` prints the hash of each installed machine, and [A changed machine](05-machines.md#a-changed-machine) gives the two commands that follow it.

## Requirements

| Requirement | Needed for |
|---|---|
| Rust 1.100.1, the version in [`rust-toolchain.toml`](../rust-toolchain.toml) | Building from a clone |
| An SSH key in `~/.ssh`: the first of `id_mldsa44_ed25519`, `id_ed25519`, `id_ecdsa`, and `id_rsa` | Signing every action |
| ssh-agent holding the key, after `ssh-add` | Signing with a key that has a passphrase |
| OpenSSH 10.6 or later first on `PATH` | Signing with an `ssh-mldsa44-ed25519` key |
| Claude Code's `claude` on `PATH` | The machines `follows` and `oracle`, and `git` on a claim with premises, which ask a model |
| `git` and `sh` on `PATH` | The machines `git` and `command` |
