# A first session

To start with Praxis, install Praxis and its plugin for Claude Code, make an SSH key if you have none, and type three requests into a Claude Code session. The session runs Praxis's commands through the plugin's skills: it sets up your store, ingests a document of yours, and reports the document's contradictions, the statements that cannot all hold, among themselves or with the claims that the store already holds. A claim is one statement in a store, and a store is a folder `.praxis` that holds claims and a log of the actions written to the store.

```mermaid
flowchart LR
  accTitle: The steps of a first session
  I[/"Install Praxis and the plugin"/]
  K[/"An SSH key in ~/.ssh"/]
  S[/"Set up: trust the starter machines"/]
  G[/"Ingest a document"/]
  R[/"Read the contradictions"/]
  I -->|then| K -->|then| S -->|then| G -->|then| R
```

Each parallelogram is a step of this page, in order; the diagram is drawn by hand.

## Install

Install Praxis with Homebrew, and the plugin from this repository's marketplace for Claude Code:

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

Homebrew builds Praxis from source and installs `z3`, the solver that one of Praxis's starter machines runs. A machine is a program that runs on a claim and proves the claim or does not, and the starter machines ask Claude Haiku, at low effort, through Claude Code's `claude` command. Run `claude` once, and if `claude` asks you to log in, log in. [Installing](02-install.md) lists every requirement.

## A key

Everything that you or your session writes to a store enters the store's log as an action, and your SSH key signs each action. Praxis reads the first of `id_mldsa44_ed25519.pub`, `id_ed25519.pub`, `id_ecdsa.pub`, and `id_rsa.pub` in `~/.ssh`. If `~/.ssh` holds none of the four, make a key, and press Enter when `ssh-keygen` asks for the file:

```sh
ssh-keygen -t ed25519
```

`ssh-keygen` writes the key to `~/.ssh/id_ed25519` and the key's public half to `~/.ssh/id_ed25519.pub`. If you gave the key a passphrase, add the key to the SSH agent with `ssh-add ~/.ssh/id_ed25519`, because a key with a passphrase signs through the agent.

## The three requests

Start Claude Code in the folder whose store you will use. Praxis opens the nearest `.praxis` in that folder or a folder above it. If none of those folders holds one, Praxis opens `~/.praxis` in your home directory.

A machine's result counts for you through a tag, a named set of the machines and the keys you trust. Your own tag is `default`. Type the three requests in order:

| You type | The session, with the skill | Takes |
|---|---|---|
| `Set up praxis.` | The skill `work` checks your key, trusts the machines `entails`, `solver`, and `oracle` in your tag `default` and in the tag `what-if`, and runs `praxis work`, which runs each trusted machine on the claims assigned to it | Seconds |
| `Use praxis to ingest notes.md and show me its contradictions.` | The skill `ingest` writes the file's bytes as one claim, writes each proposition that the file states as a claim of its own, checks each proposition against the file, sets each proposition against the store's claims, searches for sets of claims that cannot all hold, and runs the machines | About 5 seconds for each run of a machine. In an empty store, a page of seven propositions takes about a hundred runs, and each proposition of a later page takes four runs for each claim that the store holds |
| `What does praxis say about the deploy policy?` | The skill `read` answers from the store and names each claim that the answer rests on, whether the claim is accepted, and the machine that proved the claim | Seconds |

The session reports each contradiction with the statements that cannot all hold and the machines that proved the contradiction. The session reads the document under a what-if: the tag `what-if` trusts the what-if machine, which proves the document's own claim, so in `what-if` the document's propositions follow and their contradictions appear. Your tag `default` leaves the what-if machine out, so in `default` the document is not accepted and no contradiction of the document's appears. To list what the document makes worse, run `praxis diff --with what-if`.

## What to read next

| Page | For |
|---|---|
| [Ingesting a document](11-ingest.md) | What the session wrote, and the same steps on a sample, without a session |
| [Claims and the graph](04-the-graph.md) | The claims a store holds, and how one claim follows from others |
| [A first store](03-first-store.md) | The command line, from a first claim and a machine of one line |
| [How Praxis reads a store](06-reading.md) | Accepted, contested, a contradiction, and tags |
