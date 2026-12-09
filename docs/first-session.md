# A first session

A first session installs Praxis and its plugin for Claude Code, makes an SSH key if there is none, and asks a session to ingest a document, so that what the document contradicts comes up. The session runs Praxis's commands through the plugin's skills, and a person types three requests.

```mermaid
flowchart LR
  I["Install Praxis and the plugin"]
  K["An SSH key in ~/.ssh"]
  S["Set up: trust the starter machines"]
  G["Ingest a document"]
  R["Read the contradictions"]
  I --> K --> S --> G --> R
```

## Install

Praxis builds from source with Homebrew, which also installs the solver `z3`. The plugin comes from this repository's marketplace:

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

The starter machines ask a model through Claude Code's own `claude` command, as Claude Haiku at low effort, so `claude` on `PATH` is logged in. [Installing](01-install.md) lists every requirement.

## A key

Praxis signs every action with an SSH key in `~/.ssh`, and a session makes none for you. Where `~/.ssh` holds no key, this command makes one:

```sh
ssh-keygen -t ed25519
```

## The three requests

Each line below is typed into a Claude Code session in the folder whose store you will use. With no store in that folder or above it, Praxis uses the store in your home directory, `~/.praxis`.

| You type | The session, with the skill | Takes |
|---|---|---|
| `Set up praxis.` | `work`: checks the key, trusts `entails`, `solver`, and `oracle` in your tag `default` and in the tag `what-if`, and runs `praxis work` | Seconds |
| `Use praxis to ingest notes.md and show me its contradictions.` | `ingest`: writes the file's bytes as one claim and the propositions it states, checks them against the file, sets each against the store, searches for claims that cannot all hold, and runs the machines | About 5 seconds a run: a page of seven propositions in an empty store takes about a hundred runs, and each proposition of a later page takes four runs for each claim the store holds |
| `What does praxis say about the deploy policy?` | `read`: answers from the store, naming each claim, how it reads, and the machine that proved it | Seconds |

The session reports each contradiction with the statements that cannot all hold and the machines that proved it. Nothing it reports is accepted in your own tag: the document is supposed in the tag `what-if`, and `praxis diff --with what-if` prints what the supposition makes worse.

## What to read next

| Page | For |
|---|---|
| [Ingesting a document](strategies/ingest.md) | What the session wrote, and the same steps on a sample, without a session |
| [Strategies](strategies/README.md) | Each pattern the skills follow, and writing your own |
| [A first store](02-first-store.md) | The command line, from a first claim and a machine of one line |
| [How Praxis reads a store](03-reading.md) | Accepted, contested, a contradiction, and tags |
