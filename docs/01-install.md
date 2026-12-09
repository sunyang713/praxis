# Installing

Homebrew or `make install` builds Praxis from source, and an install changes no store and no tag.

## Homebrew

[Homebrew](https://brew.sh) builds Praxis from the formula in this repository, [`Formula/praxis.rb`](../Formula/praxis.rb):

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
```

`--HEAD` builds the repository's latest commit, which [the plugin](09-agents.md) also follows. The formula's release, `0.0.0`, is older than the plugin, and a session with the plugin reads replies that `0.0.0` does not give.

## From a clone

`make install` builds Praxis from a clone of this repository:

```sh
make install PREFIX="$HOME/.local"
```

## What an install holds

| Path | Holds |
|---|---|
| `$PREFIX/bin/praxis` | The `praxis` command, which serves the command line, the terminal interface, and the MCP server |
| `$PREFIX/libexec/praxis/` | The machines `entails`, `git`, `git-commit`, `oracle`, `solver`, and `what-if` |
| `$PREFIX/share/man/man1/praxis.1` | The manual page, which `man praxis` shows |
| `$PREFIX/share/praxis/git/reference-transaction` | [Git's hook](08-git.md#setting-up-a-repository), which a repository's `hooks/` folder takes a copy of |

With Homebrew, `$PREFIX` is the directory that `brew --prefix praxis` prints. Homebrew links `bin/praxis` onto `PATH` and leaves `libexec/` and `share/praxis/` under that directory alone.

## Upgrading

`brew upgrade --fetch-HEAD sunyang713/praxis/praxis` builds the latest commit again, as `make install` does in a clone. An upgrade replaces the files above and changes no store and no tag. A store keeps the bytes of each machine it was given, so the earlier machines keep their assignments and their `sign` actions, and the new files run on nothing until each is written as a revision. Before an upgrade, `shasum -a 256 $PREFIX/libexec/praxis/*` prints the hash of each installed machine, and [A changed machine](05-machines.md#a-changed-machine) gives the command that follows it.

## Requirements

| Requirement | Needed for |
|---|---|
| Rust 1.100.1, the version in [`rust-toolchain.toml`](../rust-toolchain.toml) | Building from a clone |
| An SSH key in `~/.ssh`: the first of `id_mldsa44_ed25519`, `id_ed25519`, `id_ecdsa`, and `id_rsa` | Signing every action |
| ssh-agent holding the key, after `ssh-add` | Signing with a key that has a passphrase |
| OpenSSH 10.6 or later first on `PATH` | Signing with an `ssh-mldsa44-ed25519` key |
| Claude Code's `claude` on `PATH` | The machines `entails`, `oracle`, and `solver`, and `git` on a claim with premises, which ask a model |
| `z3` on `PATH` | The machine `solver` |
| `git` on `PATH` | The machine `git` |
