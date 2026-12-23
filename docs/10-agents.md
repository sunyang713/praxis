# Claude Code and Codex

`praxis mcp` is a server of the Model Context Protocol (MCP) that lets a model's session read and write a store, a folder `.praxis` that contains claims and a log of the actions written to the store. Praxis has five skills, files of instructions that tell a session when to use the store and how, and a plugin in this repository starts the server. The plugin runs the `praxis` command from `PATH`.

```mermaid
flowchart LR
  accTitle: A session, the MCP server, the store, and the shell
  you(("you"))
  session(("a model's session"))
  server[/"praxis mcp: the tools query, mutate, work, and trust"/]
  shell[/"the session's shell: praxis work"/]
  store[("the store: .praxis")]
  named[/"your named views: .praxis/views/"/]
  machines[["the assigned machines"]]
  you -->|asks| session
  session -->|calls| server
  server -->|reads, and writes claims signed with your key| store
  server -->|mutate changes the goals and the assigned machines of| named
  server -->|work runs| machines
  server -->|trust asks| you
  server -->|trust changes, when you agree| named
  session -->|runs| shell
  shell -->|praxis work runs| machines
  shell -->|praxis work signs each exit into| store
  you -->|states your own judgement of a claim to| session
  shell -->|praxis sign signs your stated judgement into| store
```

The diagram shows which agents read and write the store, and through which programs, drawn by hand. You ask a session; the session reads and writes through the server's tools `query` and `mutate`, changes what a named view trusts and sets aside only through the tool `trust`, which asks you first, and runs machines through the tool `work` or with `praxis work` in its shell; and when you state your own judgement of a claim, the session, which acts for you, signs it with your key by `praxis sign --key me <claim> 0` or `praxis sign --key me <claim> 1` in its shell. The circles are agents, the cylinder is the store, the double-sided box shows the machines, each parallelogram is a program, a folder, or a file outside the graph, named in its label, and each labeled arrow names what one part does to another.

## The skills

Praxis's five skills are in this repository's [`skills/`](../skills) folder. Each skill is a folder that contains one file, `SKILL.md`, in the format of [Agent Skills](https://agentskills.io/specification), and names the moment a session uses the skill and what the session then does:

- `praxis-write`, when the session learns or decides something worth keeping, or when you correct a claim: the session writes the claim and the premises that imply the claim, makes the claim a goal, and pairs each new claim with the claims in the store, by SPEC's loop of claiming. For a correction, it writes the new claim and asks you to set the earlier claim aside.
- `praxis-ingest`, when you hand the session a document: the session writes the document's bytes as one claim, checks each proposition that the document states against the document both ways, pairs each proposition with the store's claims, searches for claims that cannot all be true, and reads under a what-if where the document contradicts itself or the store.
- `praxis-read`, when you ask what is accepted and why, what is contested, or what is in a contradiction: the session answers from the store.
- `praxis-work`, when a session starts or when goals have work left: the session makes the store and your key where they are absent, adds the starter machines to your named view, asks you to trust the machines' keys, assigns the machines, and runs `praxis work`.
- `praxis-what-if`, when you ask what would be derived from a claim: the session reads the claim as accepted in the named view `what-if` and leaves your own named view as it is.

A client reads skills from a folder in your home directory: Claude Code reads `~/.claude/skills/`, and Codex reads `~/.agents/skills/`. To put the five skills there, run [`skills`](https://github.com/vercel-labs/skills), an installer of agent skills that needs Node.js 22.20 or later:

```sh
npx skills add sunyang713/praxis -g
```

`skills` reads the five skills from this repository and asks which skills to install and for which clients. Choose the five skills and each client that you use. With `-g`, `skills` writes them under your home directory, where every session of that client reads them, and a session that starts afterward lists the five skills by their names. To take the skills of a later commit, run `npx skills update`.

## The plugin

The folder [`plugin/`](../plugin) is a plugin for Claude Code and for Codex. It starts the server as `praxis mcp --key me`, so a session signs each claim that it writes with the private key named `me` in the store's folder, which `praxis key me` makes. It contains no skill. In Claude Code, install the plugin:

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
claude mcp add praxis -- praxis mcp --key me
codex mcp add praxis -- praxis mcp --key me
```

`--key` names the private key that signs the session's claims, here the key that `praxis key me` made in the store's folder. Praxis has no default key, and a server started without `--key` writes no claim. The server starts in any folder: at each call of a tool it looks for the store and reads the key. Where no store is found, the tool answers with a line that names `praxis init`, and where the store has no key of that name, a tool that writes a claim answers with a line that names `praxis key`.

The server has four tools.

- `query` reads the store with a query in SPEC's grammar.
- `mutate` does one thing in each call: it writes one claim, or adds claims to a named view's goals and drops claims from them, or adds machines to a named view's assigned machines.
- `work` runs the assigned machines of a named view on claims and signs each exit with the machine's own key, as `praxis work` does: on the claims that the queries of `q` select, or on the claims that the goals need. It states no judgement of yours: `praxis sign --key me` in a shell signs your judgement of a claim.
- `trust` asks you whether to change the keys that a named view trusts, or the claims that it sets aside, in a dialog that your client shows or that a hook you set up answers. It changes the named view only when you accept; a client that cannot ask you gets back the `praxis view trust` or `praxis view aside` command for you to run.

The command line does the rest, such as `praxis view machine`, which adds a machine to a named view and makes the machine's key. A `sign` that `work` writes counts in a named view only when the named view trusts the machine's key. A goal and the assigned machines decide what is worked on and by which machines, and leave what is accepted unchanged; what is accepted in a named view changes only when you accept the dialog of `trust`, as SPEC's [Authority over a named view](../SPEC.md#authority-over-a-named-view) states.

To let a session call the four tools with no permission prompt from Claude Code, add an allow rule to your Claude Code settings: `mcp__plugin_praxis_store__*` for the plugin's server, which Claude Code lists as `plugin:praxis:store`, or `mcp__praxis__*` for a server that you added with `claude mcp add`. [Claude Code's permissions](https://code.claude.com/docs/en/permissions) state the rule's form, and [Claude Code's page on MCP](https://code.claude.com/docs/en/mcp) lists the names of a plugin's tools. The tool `trust` still asks you before it changes a named view.

`mutate`'s reply to a write lists each claim that the write created or named, with the claim's state, and under each claim that is not accepted, what the claim still needs: the `sign` actions that the claim has, whether the named view sets the claim aside, the claims whose acceptance would derive it, and whether a goal needs it.

At a session's start, the server also sends instructions of three paragraphs, which Claude Code and Codex pass to the model. The paragraphs state what Praxis is, that a session writes claims signed with the key that `--key` named, and what the four tools do.

## What a session does

SPEC says "Writing a claim accepts it only for an agent that trusts the writer's key." A session with the skill `praxis-write` runs SPEC's loop of claiming for you:

- It writes your own claim, in your words, and the premises that imply the claim, and makes the claim a goal of your named view.
- It signs with your key, the key named `me`, because the session acts for you, so a claim that it writes is accepted in your named view, which trusts that key.
- With the skill `praxis-work`, it adds the starter machines with `praxis view machine`, asks you through the tool `trust` to trust the machines' keys, assigns the machines, and runs `praxis work` in the session's shell, which keeps the machines' traces in a file.
- It names each statement that only you can judge, asks for your judgement, and signs the judgement that you state with `praxis sign --key me <claim> 0` or `praxis sign --key me <claim> 1`. A machine that asks a model differs: it is a machine with a key of its own, and it never signs with yours.
- It reports to you in plain sentences: each claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and each machine by its name. It keeps the machines' traces in `/tmp/praxis-traces` and states a machine's reasons in a sentence of its own.

For a reader who does not trust your key, a claim that the session writes is accepted only when a key that the reader trusts signs exit 0 on it, or when the claim is derived from accepted claims. In your own named view, a machine that does not prove such a claim signs exit 1 on it, and the claim is then contested. [Doing the work](07-working.md) covers `praxis work`, and [Machines](05-machines.md#trusting-a-machine) covers trust.
