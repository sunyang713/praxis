# Git

Git's hook keeps a repository's commit claim current in a store, and a command machine judges claims about that commit by running a command in its files.

## The commit claim

A repository enters a store as one claim, "<branch> of <repository> has reached commit <hash>", and git's machine judges that claim. The repository in the statement is the path that `git rev-parse --path-format=absolute --git-common-dir` prints.

Git's hook, the file [`machines/git/reference-transaction`](../machines/git/reference-transaction), revises the claim through `praxis query` and `praxis revise` each time the branch moves. [Truth over time](reading.md#truth-over-time) shows what a reader sees as the branch moves.

## Installing the hook

Three steps install the hook in a repository, where `$PREFIX` is [the install's directory](install.md#what-an-install-holds):

1. Copy `machines/git/reference-transaction` into the repository's `hooks/` folder.
2. Run `git config praxis.store <store>`.
3. Run `git config praxis.machine $PREFIX/libexec/praxis/git`.

## A command machine

A command machine is a copy of `$PREFIX/libexec/praxis/command` whose last line is `command: <command>`. It judges a claim whose one premise is a repository's commit claim: it runs the command in the files of that commit and accepts when the command exits 0.
