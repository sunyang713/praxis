# A first session

To start with Praxis, install Praxis, its skills, and its plugin for Claude Code, make a store and a key in a new folder, and type three requests into a Claude Code session in that folder. The session runs Praxis's commands through Praxis's skills: it sets up your store, ingests a document of yours, and reports the document's contradictions: sets of statements that cannot all be true, within the document or together with claims already in the store. A claim is something true or false written to a store, such as one statement of your document, and a store is a folder `.praxis` that contains the claims and a log of every action written to the store.

## Install

Install Praxis with Homebrew, its skills with [`skills`](https://github.com/vercel-labs/skills), an installer of agent skills that needs Node.js 22.20 or later, and the plugin, which starts Praxis's two MCP servers, from this repository's marketplace:

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
npx skills add sunyang713/praxis -g
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

`skills` asks which skills to install and for which coding agents: choose the five skills and Claude Code. Homebrew builds Praxis from source, and with it the solver z3, which Praxis links into two of its machines. A machine is a program that runs on a claim and proves the claim or does not, and the starter machines ask Claude Haiku, at low effort, through Claude Code's `claude` command. Run `claude` once, and if `claude` asks you to log in, log in. [Installing](02-install.md) lists every requirement, and [Claude Code and Codex](10-agents.md#the-skills) describes the skills.

## A store

Praxis opens the nearest `.praxis` in the folder where a command or a session starts, or in a folder above it. If none of those folders contains a `.praxis`, every command other than `praxis init`, `praxis mcp`, and `praxis view mcp` exits 1 with a line that begins `no store in` and names `praxis init`. `praxis mcp` and `praxis view mcp`, the MCP servers that the plugin starts, keep running, and each of their tools but `init` answers with that line. Make a new folder and a store in it:

```sh
mkdir ~/praxis-first
cd ~/praxis-first
praxis init
```

`praxis init` prints `made a store in` and the store's folder, such as `/Users/you/praxis-first/.praxis`. Every command and every session that starts in `~/praxis-first` or in a folder below it then uses that store. To remove the trial's store, delete the folder.

## A key

Everything that you or your session writes to a store is recorded in the store's log as an action, and a key signs each action. Make your key in the store's folder, under the name `me`:

```sh
praxis key me
```

`praxis key me` writes the private key to the file `.praxis/keys/me`, which only you can read, and prints the key as 64 hexadecimal digits. The plugin starts two MCP servers, `praxis mcp --key me` and `praxis view mcp`, so your session signs each claim that it writes with that key. `praxis mcp` looks for the store and reads the key at each call of a tool, and at the first call that finds both, it makes your first named view, `default`, with that key trusted. A session that finds no store or no key named `me` makes each with the same two commands, and the session's next call of a tool finds both.

## The three requests

Copy a document of yours into `~/praxis-first` as `notes.md`, and start Claude Code in that folder with `claude`.

A named view is a file in the store's folder, in `.praxis/views/`, that names your choices: the keys that you trust, the claims that you set aside, your goals, and your assigned machines. A machine has a key of its own, which signs the exit of each of its runs, and your view of the store counts an exit only when you trust the key that signed it. Your first named view is `default`. Type the three requests in order:

1. Type `Set up praxis.` The skill `praxis-work` finds your store and your key, adds the machines `entails` and `git-entails` to your named view `default` and to the named view `what-if`, asks you to trust the two machines' keys in both named views, assigns both machines there, and runs `praxis work` in both. Claude Code shows each of the two questions as a dialog; accept both. The request takes seconds.
2. Type `Use praxis to ingest notes.md and show me its contradictions.` The skill `praxis-ingest` writes the file's bytes as one claim with the what-if key, a key that only the named view `what-if` trusts, and writing a claim signs exit 0 on it. It writes each proposition that the file states as a claim of its own with a key that no named view trusts, checks each proposition against the file and the propositions together against the file, asks you to trust the what-if key in the named view `what-if`, and makes the propositions goals of the named view `what-if`, where it runs the work. It then checks the propositions against the store's claims by one NOT, and asks you whether to check them pair by pair as well. Each run of a machine takes about five seconds, and the check pair by pair takes three runs for each pair of a proposition and a claim of the store.
3. Type `What does praxis say about the deploy policy?` The skill `praxis-read` answers from the store and names each claim that the answer depends on, whether the claim is accepted, and the machine that proved the claim. The request takes seconds.

The session reports each contradiction with the statements that cannot all be true and the machines that proved the contradiction. The session reads the document under a what-if: the named view `what-if` trusts the what-if key, with which the session wrote the document's own claim, so in `what-if` the document's propositions are derived and their contradictions appear. Your named view `default` does not trust the what-if key, so in `default` the document is not accepted and none of its contradictions appears. To list what the document makes worse, run `praxis diff --with what-if`.

## Further reading

- [Ingesting a document](09-ingest.md): what the session wrote, and the same steps on a sample without a session.
- [Claims and the graph](04-the-graph.md): the claims in a store, and how one claim is derived from others.
- [A first store](03-first-store.md): the command line, from a first claim to a machine of one line.
- [How Praxis reads a store](06-reading.md): accepted, contested, a contradiction, and named views.
