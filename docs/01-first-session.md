# A first session

To start with Praxis, install Praxis, its skills, and its plugin for Claude Code, make an SSH key if you have none, make a store in a new folder, and type three requests into a Claude Code session in that folder. The session runs Praxis's commands through Praxis's skills: it sets up your store, ingests a document of yours, and reports the document's contradictions: sets of statements that cannot all be true, within the document or together with claims already in the store. A claim is something true or false written to a store, such as one statement of your document, and a store is a folder `.praxis` that contains the claims and a log of every action written to the store.

## Install

Install Praxis with Homebrew, its skills with [`skills`](https://github.com/vercel-labs/skills), an installer of agent skills that needs Node.js 22.20 or later, and the plugin, which starts Praxis's MCP server, from this repository's marketplace:

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
npx skills add sunyang713/praxis -g
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

`skills` asks which skills to install and for which coding agents: choose the five skills and Claude Code. Homebrew builds Praxis from source, and with it the solver z3, which Praxis links into two of its machines. A machine is a program that runs on a claim and proves the claim or does not, and the starter machines ask Claude Haiku, at low effort, through Claude Code's `claude` command. Run `claude` once, and if `claude` asks you to log in, log in. [Installing](02-install.md) lists every requirement, and [Claude Code and Codex](10-agents.md#the-skills) describes the skills.

## A key

Everything that you or your session writes to a store is recorded in the store's log as an action, and Praxis signs each action with your SSH key. Praxis uses the first of `id_mldsa44_ed25519.pub`, `id_ed25519.pub`, `id_ecdsa.pub`, and `id_rsa.pub` in `~/.ssh`. If `ls ~/.ssh` lists none of the four, make a key, and press Enter when `ssh-keygen` asks for the file:

```sh
ssh-keygen -t ed25519
```

`ssh-keygen` writes the key to `~/.ssh/id_ed25519` and the key's public half to `~/.ssh/id_ed25519.pub`. If you set a passphrase on the key, add the key to the SSH agent with `ssh-add ~/.ssh/id_ed25519`, because Praxis signs with a key that has a passphrase only through the SSH agent.

## A store

Praxis opens the nearest `.praxis` in the folder where a command or a session starts, or in a folder above it. If none of those folders contains a `.praxis`, every command other than `praxis init` exits 1 with a line that begins `no store in` and names `praxis init`. Make a new folder and a store in it:

```sh
mkdir ~/praxis-first
cd ~/praxis-first
praxis init
```

`praxis init` prints `made a store in` and the store's folder, such as `/Users/you/praxis-first/.praxis`. Every command and every session that starts in `~/praxis-first` or in a folder below it then uses that store. To remove the trial's store, delete the folder.

## The three requests

Copy a document of yours into `~/praxis-first` as `notes.md`, and start Claude Code in that folder with `claude`.

A named view is a file in the store's folder, in `.praxis/views/`, that names your choices: the machines and the keys that you trust, the claims that you set aside, your goals, and your assigned machines. Your view of the store counts a machine's exit only when you trust both the machine and the key that signed the exit, and your first named view is `default`. Type the three requests in order:

1. Type `Set up praxis.` The skill `praxis-work` checks your key, asks you to trust the machines `entails`, `git-entails`, `solver`, and `oracle` in your named view `default` and in the named view `what-if`, assigns `git-entails` and `entails` to both named views, and runs `praxis work` in both. Claude Code shows each of the two questions as a dialog; accept both. The request takes seconds.
2. Type `Use praxis to ingest notes.md and show me its contradictions.` The skill `praxis-ingest` writes the file's bytes as one claim and each proposition that the file states as a claim of its own. It checks each proposition against the file and the propositions together against the file, signs exit 0 on the file's claim with the what-if key, a key that only the named view `what-if` trusts, asks you to trust that key there, and makes the propositions goals of the named view `what-if`, where it runs the work. It then checks the propositions against the store's claims by one NOT, and asks you whether to check them pair by pair as well. Each run of a machine takes about five seconds, and the check pair by pair takes three runs for each pair of a proposition and a claim of the store.
3. Type `What does praxis say about the deploy policy?` The skill `praxis-read` answers from the store and names each claim that the answer depends on, whether the claim is accepted, and the machine that proved the claim. The request takes seconds.

The session reports each contradiction with the statements that cannot all be true and the machines that proved the contradiction. The session reads the document under a what-if: the named view `what-if` trusts the what-if key, with which the session signed exit 0 on the document's own claim, so in `what-if` the document's propositions are derived and their contradictions appear. Your named view `default` does not trust the what-if key, so in `default` the document is not accepted and none of its contradictions appears. To list what the document makes worse, run `praxis diff --with what-if`.

## Further reading

- [Ingesting a document](09-ingest.md): what the session wrote, and the same steps on a sample without a session.
- [Claims and the graph](04-the-graph.md): the claims in a store, and how one claim is derived from others.
- [A first store](03-first-store.md): the command line, from a first claim to a machine of one line.
- [How Praxis reads a store](06-reading.md): accepted, contested, a contradiction, and named views.
