# Claude Code and Codex

`praxis mcp` and `praxis view mcp` are two servers of the Model Context Protocol (MCP). `praxis mcp` lets a model's session read and write a store, a folder `.praxis` that contains claims and a log of the actions written to the store. `praxis view mcp` lets a session change a named view, a file of your choices in the store's folder, and signs nothing. Praxis has five skills, files of instructions that tell a session when to use the store and how, and a plugin in this repository starts both servers. The plugin runs the `praxis` command from `PATH`.

```mermaid
flowchart LR
  accTitle: A session, the two MCP servers, the store, and the machines
  you(("you"))
  session(("a model's session"))
  server[/"praxis mcp: one tool for each command of the top level"/]
  views[/"praxis view mcp: one tool for each command under view"/]
  store[("the store: .praxis")]
  named[/"your named views: .praxis/views/"/]
  machines[["the assigned machines"]]
  you -->|asks| session
  session -->|calls| server
  session -->|calls| views
  server -->|query, log, context, diff, and verify read| store
  server -->|claim and sign write actions signed with your key into| store
  views -->|goal, assign, and machine change| named
  server -->|work runs| machines
  server -->|work signs each exit into| store
  views -->|trust, aside, and name ask| you
  views -->|trust, aside, and name change, when you agree| named
  you -->|states your own judgement of a claim to| session
```

The diagram shows which agents read and write the store, and through which programs, drawn by hand. You ask a session; the session reads and writes the store through the tools of `praxis mcp`, each the tool of a command of the top level of `praxis` under the command's name; it changes a named view through the tools of `praxis view mcp`, and what a named view trusts, sets aside, and names only through that server's tools `trust`, `aside`, and `name`, which ask you first; it runs machines through the tool `work` of `praxis mcp`; and when you state your own judgement of a claim, the session, which acts for you, signs it with your key through the tool `sign`, with the exit `0` or `1`. The circles are agents, the cylinder is the store, the double-sided box shows the machines, each parallelogram is a program, a folder, or a file outside the graph, named in its label, and each labeled arrow names what one part does to another.

## The skills

Praxis's five skills are in this repository's [`skills/`](../skills) folder. Each skill is a folder that contains one file, `SKILL.md`, in the format of [Agent Skills](https://agentskills.io/specification), and names the moment a session uses the skill and what the session then does:

- `praxis-write`, when the session learns or decides something worth keeping, or when you correct a claim: the session writes the claim and the premises that imply the claim, makes the claim a goal, and pairs each new claim with the claims in the store, by SPEC's loop of claiming. For a correction, it writes the new claim and asks you to set the earlier claim aside.
- `praxis-ingest`, when you hand the session a document: the session writes the document's bytes as one claim, checks each proposition that the document states against the document both ways, pairs each proposition with the store's claims, searches for claims that cannot all be true, and reads under a what-if where the document contradicts itself or the store.
- `praxis-read`, when you ask what is accepted and why, what is contested, or what is in a contradiction: the session answers from the store.
- `praxis-work`, when a session starts or when goals have work left: the session makes the store and your key where they are absent, adds the starter machines to your named view, asks you to trust the machines' keys, assigns the machines, and runs the loop of work with the tool `work`.
- `praxis-what-if`, when you ask what would be derived from a claim: the session reads the claim as accepted in the named view `what-if` and leaves your own named view as it is.

A client reads skills from a folder in your home directory: Claude Code reads `~/.claude/skills/`, and Codex reads `~/.agents/skills/`. To put the five skills there, run [`skills`](https://github.com/vercel-labs/skills), an installer of agent skills that needs Node.js 22.20 or later:

```sh
npx skills add sunyang713/praxis -g
```

`skills` reads the five skills from this repository and asks which skills to install and for which clients. Choose the five skills and each client that you use. With `-g`, `skills` writes them under your home directory, where every session of that client reads them, and a session that starts afterward lists the five skills by their names. To take the skills of a later commit, run `npx skills update`.

## The plugin

The folder [`plugin/`](../plugin) is a plugin for Claude Code and for Codex. It starts the two servers, as `praxis mcp --key me` and `praxis view mcp`, so a session signs each claim that it writes with the private key named `me` in the store's folder, which `praxis key me` makes. It contains no skill. In Claude Code, install the plugin:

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

## The servers alone

To add the servers with no plugin, run the two lines for your client:

```sh
claude mcp add praxis -- praxis mcp --key me
claude mcp add praxis-view -- praxis view mcp
codex mcp add praxis -- praxis mcp --key me
codex mcp add praxis-view -- praxis view mcp
```

Each line gives a session one set of commands: the first server offers the commands that read the store and sign into its log, and the second the commands that change a named view. A session with the first alone changes no goal, no assigned machine, and no trust.

`--key` names the private key that signs the session's claims, here the key that `praxis key me` made in the store's folder. Praxis has no default key, and `praxis mcp` started without `--key` writes no claim. `praxis view mcp` refuses `--key`, because no command under `praxis view` signs. Each server starts in any folder: at each call of a tool it looks for the store, and `praxis mcp` reads the key. Where no store is found, each tool but `init` answers with a line that names `praxis init`, and where the store has no key of that name, a tool that writes to the log answers with a line that names `praxis key`.

`praxis mcp` has one tool for each command of the top level, `init`, `key`, `claim`, `sign`, `query`, `log`, `context`, `diff`, `work`, and `verify`, and no other tool. `praxis view mcp` has one tool for each command under `praxis view`, `trust`, `aside`, `goal`, `assign`, `machine`, and `name`, and no other tool. The command line and a server are the same: what you do with a command and its manual text, a session does with the tool of the command's word, arguments, and description.

- A tool of `praxis mcp` has its command's name, and a tool of `praxis view mcp` has the word of its command that follows `view`, as in `trust`. A tool of one server is unknown to the other.
- A tool's description is the description of its command, which `praxis help <command>` prints. The two are one text in the program's source.
- A tool's arguments are the command's arguments and options under the same names: an option that takes a value is a string, such as `view`; an option or an argument that the command takes more than once is a list of strings, such as `premise`, `to`, `key`, `claim`, and the `query` of `work`; and `remove` and `public` are true or false. The exit of `sign` is the string `exit`, and the two actions of `diff` are `first_action` and `second_action`.
- A tool's answer is what the command prints on standard output, and a command's refusal is the tool's error, with the line that the command prints on standard error. The answer of `work` has each run's trace under the run's line.
- A tool takes no key and reads no standard input. The private key that `--key` named signs each write of the session, so the tool `sign` signs your judgement of a claim with your key, and a session signs only the judgement that you state.
- The tools `trust`, `aside`, and `name` of `praxis view mcp` ask you whether to change the keys that a named view trusts, the claims that it sets aside, or the name that it gives a key, in a dialog that your client shows or that a hook you set up answers. They change the named view only when you accept; a client that cannot ask you gets back the `praxis view trust`, `praxis view aside`, or `praxis view name` command for you to run.

A session needs a shell only for what no tool does, such as `praxis wui`, the web interface, `praxis tui`, and a command that signs with a key other than the session's. A `sign` that `work` writes counts in a named view only when the named view trusts the machine's key. A goal and the assigned machines decide what is worked on and by which machines, and leave what is accepted unchanged; what is accepted in a named view changes only when you accept the dialog of the tool `trust` or `aside`, or when the session signs with your key, as SPEC's [Authority over a named view](../SPEC.md#authority-over-a-named-view) states.

To let a session call the tools with no permission prompt from Claude Code, add allow rules to your Claude Code settings: `mcp__plugin_praxis_store__*` and `mcp__plugin_praxis_view__*` for the plugin's servers, which Claude Code lists as `plugin:praxis:store` and `plugin:praxis:view`, or `mcp__praxis__*` and `mcp__praxis-view__*` for the servers that you added with `claude mcp add`. [Claude Code's permissions](https://code.claude.com/docs/en/permissions) state the rule's form, and [Claude Code's page on MCP](https://code.claude.com/docs/en/mcp) lists the names of a plugin's tools. The tools `trust`, `aside`, and `name` still ask you before they change a named view.

At a session's start, each server also sends instructions of three paragraphs, which Claude Code and Codex pass to the model. The paragraphs state what Praxis is, what a session does through the server, and which tools the server has and which the other server has.

## What a session does

SPEC says "Writing a claim accepts it only for an agent that trusts the writer's key." A session with the skill `praxis-write` runs SPEC's loop of claiming for you:

- It writes your own claim, in your words, and the premises that imply the claim, and makes the claim a goal of your named view.
- It signs with your key, the key named `me`, because the session acts for you, so a claim that it writes is accepted in your named view, which trusts that key.
- With the skill `praxis-work`, it adds the starter machines with the tool `machine`, asks you through the tool `trust` to trust the machines' keys, and assigns the machines with the tool `assign`, all three of `praxis view mcp`, and it runs the loop of work with the tool `work` of `praxis mcp`, whose answer has the machines' traces.
- It names each statement that only you can judge, asks for your judgement, and signs the judgement that you state with the tool `sign`, with the exit `0` or `1`. A machine that asks a model differs: it is a machine with a key of its own, and it never signs with yours.
- It reports to you in plain sentences: each claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and each machine by its name. It reads a machine's trace in the answer of the tool `work` and states the machine's reasons in a sentence of its own.

For a reader who does not trust your key, a claim that the session writes is accepted only when a key that the reader trusts signs exit 0 on it, or when the claim is derived from accepted claims. In your own named view, a machine that does not prove such a claim signs exit 1 on it, and the claim is then contested. [Doing the work](07-working.md) covers `praxis work`, and [Machines](05-machines.md#trusting-a-machine) covers trust.
