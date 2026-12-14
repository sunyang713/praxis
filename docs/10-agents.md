# Claude Code and Codex

`praxis mcp` is a server of the Model Context Protocol (MCP) that lets a model's session read and write a store, a folder `.praxis` that contains claims and a log of the actions written to the store. An install of Praxis writes six skills, files of instructions that tell a session when to use the store and how, and a plugin in this repository starts the server. The plugin runs the `praxis` command from `PATH`.

```mermaid
flowchart LR
  accTitle: A session, the MCP server, the store, and the shell
  you(("you"))
  session(("a model's session"))
  server[/"praxis mcp: the tools query, mutate, and trust"/]
  shell[/"the session's shell: praxis work"/]
  terminal[/"your terminal: praxis work"/]
  store[("the store: .praxis")]
  named[/"your named views: ~/.config/praxis/views/"/]
  machines[["the machines you trust"]]
  you -->|asks| session
  session -->|calls| server
  server -->|reads, and writes actions signed with your key| store
  server -->|trust asks| you
  server -->|trust changes, when you agree| named
  session -->|runs| shell
  shell -->|praxis work runs| machines
  shell -->|praxis work signs each exit into| store
  you -->|answers your own machine in| terminal
  terminal -->|signs your answers into| store
```

The diagram shows which agents read and write the store, and through which programs, drawn by hand. You ask a session; the session reads and writes through the server's tools `query` and `mutate`, changes a named view only through the tool `trust`, which asks you first, and runs `praxis work` in its shell; and you answer your own machine's questions with `praxis work` in a terminal of your own. The circles are agents, the cylinder is the store, the double-sided box shows the machines, each parallelogram is a program, a folder, or a file outside the graph, named in its label, and each labeled arrow names what one part does to another.

## The skills

An install writes six skills to `$PREFIX/share/praxis/skills/`, where `$PREFIX` is [the install's directory](02-install.md#what-an-install-contains). Each skill is a folder that contains one file, `SKILL.md`, in the format of [Agent Skills](https://agentskills.io/specification), and names the moment a session uses the skill and what the session then does:

- `praxis-write`, when the session learns or decides something worth keeping: the session writes the claim and the premises that imply the claim, and pairs each new claim with the claims in the store, by SPEC's loop of claiming.
- `praxis-ingest`, when you hand the session a document: the session writes the document's bytes as one claim, checks each proposition that the document states against the document both ways, pairs each proposition with the store's claims, searches for claims that cannot all be true, and reads under a what-if where the document contradicts itself or the store.
- `praxis-read`, when you ask what is accepted and why, what is contested, or what is in a contradiction: the session answers from the store.
- `praxis-work`, when a session starts or when assigned machines have not yet run: the session checks your key, asks you to trust the starter machines, and runs `praxis work`.
- `praxis-what-if`, when you ask what would be derived from a claim: the session reads the claim as accepted in the named view `what-if` and leaves your own named view as it is.
- `praxis-revise`, when a thing that a claim of the store describes has changed, or when you correct a claim: the session writes the change as a revision.

A client reads skills from a folder in your home directory: Claude Code reads `~/.claude/skills/`, and Codex reads `~/.agents/skills/`. Link the installed skills into that folder once. The commands name the prefix of a Homebrew install, `$(brew --prefix praxis)`. If you installed with `make install`, write your prefix in its place. For Claude Code, run:

```sh
mkdir -p ~/.claude/skills
ln -s "$(brew --prefix praxis)"/share/praxis/skills/* ~/.claude/skills/
```

For Codex, run:

```sh
mkdir -p ~/.agents/skills
ln -s "$(brew --prefix praxis)"/share/praxis/skills/* ~/.agents/skills/
```

`ls ~/.claude/skills`, or `ls ~/.agents/skills`, then lists six links, from `praxis-ingest` to `praxis-write`, and a session that starts afterward lists the six skills by those names. Each link names a folder under `$PREFIX`, so after a later install a session reads the new files through the same links. If `ln` prints `File exists` for a name, the folder already contains a skill of that name, and `ln` leaves that skill as it was.

## The plugin

The folder [`plugin/`](../plugin) is a plugin for Claude Code and for Codex. It starts the server and contains no skill. In Claude Code, install the plugin:

```sh
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

In Codex, install the same plugin:

```sh
codex plugin marketplace add sunyang713/praxis
codex plugin add praxis@praxis
```

To load the plugin from a clone of this repository, run `claude --plugin-dir plugin` in the clone.

## The server alone

To add the server with no plugin, run the line for your client:

```sh
claude mcp add praxis -- praxis mcp
codex mcp add praxis -- praxis mcp
```

The server has three tools. `query` reads the store with a query in SPEC's grammar. `mutate` writes one claim, one revision of claims, or one assignment in each call. `trust` asks you whether to change what you trust in a named view, in a dialog that your client shows or that a hook you set up answers, and changes the named view only when you accept; a client that cannot ask you gets back the `praxis trust` command for you to run. The command line does the rest: `praxis work` runs machines, `--key` names a key, and `praxis withdraw` withdraws an assignment. A session accepts no claim through the tools, and what counts changes only when you accept the dialog, as SPEC's [An interface's own state](../SPEC.md#an-interfaces-own-state) states.

To let a session call the three tools with no permission prompt from Claude Code, add an allow rule to your Claude Code settings: `mcp__plugin_praxis_store__*` for the plugin's server, which Claude Code lists as `plugin:praxis:store`, or `mcp__praxis__*` for a server that you added with `claude mcp add`. [Claude Code's permissions](https://code.claude.com/docs/en/permissions) state the rule's form, and [Claude Code's page on MCP](https://code.claude.com/docs/en/mcp) lists the names of a plugin's tools. The tool `trust` still asks you before it changes a named view.

`mutate`'s reply lists each claim that the write created or named, with the claim's state, and under each claim that is not accepted, what the claim still needs. For a claim that no machine is assigned to and that is derived once two other claims are accepted, the reply reads:

```text
px-2 [not accepted] Capacity is 100,000
  no machine is assigned to px-2
  derived from px-3 once px-1, px-3 are accepted
```

At a session's start, the server also sends instructions of three paragraphs, which Claude Code and Codex pass to the model. The paragraphs state what Praxis is, that a session writes claims and assignments and that its writing accepts nothing, and what the three tools do.

## What a session does

SPEC says "An agent writes claims by a loop of its own, and its writing accepts nothing." A session with the skill `praxis-write` runs that loop, the loop of claiming, as you, and the loop of assigning beside it:

- It writes your own claim, in your words, and the premises that imply the claim; and it assigns each claim to a machine that can prove the claim.
- It signs with your key, because the session runs as you.
- It assigns your machine to each claim that only you can prove, by the hash that the first line of each of the server's replies names as your machine.
- With the skill `praxis-work`, it asks you through the tool `trust` to trust the starter machines, and runs `praxis work` in the session's shell, since no tool runs a machine.
- It leaves to you each claim assigned to your own machine, a machine that asks you at a terminal of your own.
- It reports to you in plain sentences: each claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and each machine by its name. It keeps the machines' traces in `/tmp/praxis-traces` and states a machine's reasons in a sentence of its own.

A claim that the session writes is accepted only when a machine assigned to the claim proves the claim under a key you trust, or when the claim is derived from accepted claims, so a wrong proposal stays not accepted. [Doing the work](07-working.md) covers `praxis work` and the claims assigned to your own machine, and [Machines](05-machines.md#trusting-a-machine) covers trust.
