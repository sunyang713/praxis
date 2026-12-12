# A first session

To start with Praxis, install Praxis and its plugin for Claude Code, make an SSH key if you have none, make a store in a new folder, and type three requests into a Claude Code session in that folder. The session runs Praxis's commands through the plugin's skills: it sets up your store, ingests a document of yours, and reports the document's contradictions: sets of statements that cannot all be true, within the document or together with claims already in the store. A claim is something true or false written to a store, such as one statement of your document, and a store is a folder `.praxis` that contains the claims and a log of every action written to the store.

```mermaid
flowchart LR
  accTitle: The steps of a first session
  I[/"Install Praxis and the plugin"/]
  K[/"An SSH key in ~/.ssh"/]
  F[/"A store in a new folder: praxis init"/]
  S[/"Set up: trust the starter machines"/]
  G[/"Ingest a document"/]
  R[/"Read the contradictions"/]
  I -->|then| K -->|then| F -->|then| S -->|then| G -->|then| R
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

Everything that you or your session writes to a store is recorded in the store's log as an action, and Praxis signs each action with your SSH key. Praxis uses the first of `id_mldsa44_ed25519.pub`, `id_ed25519.pub`, `id_ecdsa.pub`, and `id_rsa.pub` in `~/.ssh`. If `ls ~/.ssh` lists none of the four, make a key, and press Enter when `ssh-keygen` asks for the file:

```sh
ssh-keygen -t ed25519
```

`ssh-keygen` writes the key to `~/.ssh/id_ed25519` and the key's public half to `~/.ssh/id_ed25519.pub`. If you gave the key a passphrase, add the key to the SSH agent with `ssh-add ~/.ssh/id_ed25519`, because Praxis signs with a key that has a passphrase only through the SSH agent.

## A store

Praxis opens the nearest `.praxis` in the folder where a command or a session starts, or in a folder above it. If none of those folders contains a `.praxis`, Praxis opens `~/.praxis`, your home store. To try Praxis apart from your home store, make a new folder and a store in it:

```sh
mkdir ~/praxis-first
cd ~/praxis-first
praxis init
```

`praxis init` prints `made a store in` and the store's folder, such as `/Users/you/praxis-first/.praxis`. Every command and every session that starts in `~/praxis-first` then uses that store, and `~/.praxis` stays as it was. To remove the trial's store, delete the folder.

## The three requests

Copy a document of yours into `~/praxis-first` as `notes.md`, and start Claude Code in that folder with `claude`.

Your view of the store counts a machine's exit only when you trust both the machine and the key that signed the exit. A named view is a name for a set of machines and keys that you trust, and your first named view is `default`. Type the three requests in order:

1. Type `Set up praxis.` The skill `work` checks your key, asks you to trust the machines `entails`, `solver`, and `oracle` in your named view `default` and in the named view `what-if`, and runs `praxis work`, which runs each trusted machine on the claims assigned to it. Claude Code shows each of the two questions as a dialog; accept both. The request takes seconds.
2. Type `Use praxis to ingest notes.md and show me its contradictions.` The skill `ingest` writes the file's bytes as one claim and each proposition that the file states as a claim of its own. It checks each proposition against the file, compares each proposition with the store's claims, searches for sets of claims that cannot all be true, and runs the machines. Each run of a machine takes about 5 seconds: in an empty store, a page of seven propositions takes about a hundred runs, and each proposition of a later page takes four runs for each claim in the store.
3. Type `What does praxis say about the deploy policy?` The skill `read` answers from the store and names each claim that the answer depends on, whether the claim is accepted, and the machine that proved the claim. The request takes seconds.

The session reports each contradiction with the statements that cannot all be true and the machines that proved the contradiction. The session reads the document under a what-if: the named view `what-if` trusts the what-if machine, which proves the document's own claim, so in `what-if` the document's propositions are derived and their contradictions appear. Your named view `default` does not trust the what-if machine, so in `default` the document is not accepted and none of its contradictions appears. To list what the document makes worse, run `praxis diff --with what-if`.

## What to read next

- [Ingesting a document](10-ingest.md): what the session wrote, and the same steps on a sample without a session.
- [Claims and the graph](04-the-graph.md): the claims in a store, and how one claim is derived from others.
- [A first store](03-first-store.md): the command line, from a first claim to a machine of one line.
- [How Praxis reads a store](06-reading.md): accepted, contested, a contradiction, and named views.
