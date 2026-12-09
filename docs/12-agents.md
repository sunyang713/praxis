# Claude Code and Codex

`praxis mcp` is a server of the Model Context Protocol (MCP) that lets a model's session read and write a store, a folder `.praxis` that holds claims and a log of the actions written to the store. A plugin in this repository starts that server and adds skills, files of instructions that tell a session when to use the store and how. The server and the plugin run the `praxis` command from `PATH`.

```mermaid
flowchart LR
  accTitle: A session, the MCP server, the store, and the shell
  you(("you"))
  session(("a model's session"))
  server[/"praxis mcp: the tools query and mutate"/]
  shell[/"the session's shell: praxis trust and praxis work"/]
  terminal[/"your terminal: praxis work"/]
  store[("the store: .praxis")]
  tags[/"your tags: ~/.config/praxis/tags/"/]
  machines[["the machines your tag trusts"]]
  you -->|asks| session
  session -->|calls| server
  server -->|reads, and writes actions signed by your key| store
  session -->|runs| shell
  shell -->|praxis trust changes| tags
  shell -->|praxis work runs| machines
  shell -->|praxis work signs each exit into| store
  you -->|answers your own machine in| terminal
  terminal -->|signs your answers into| store
```

The diagram shows who reaches the store and through what, drawn by hand. You ask a session; the session reads and writes through the server's two tools and runs `praxis trust` and `praxis work` in its shell; and you answer your own machine's questions with `praxis work` in a terminal of your own. The circles are agents, the cylinder is the store, the double-sided box stands for the machines, each parallelogram is a program, a folder, or a file outside the graph, named in its label, and each labeled arrow names what one part does to another.

## The plugin

The folder [`plugin/`](../plugin) is a plugin for Claude Code and for Codex. Each of its skills names the moment a session uses the skill and what the session then does:

| Skill | A session uses it when |
|---|---|
| `praxis:write` | The session learns or decides something worth keeping. The session writes the claim and the premises that give the claim, and sets each new claim against the claims the store holds, by SPEC's loop of writing |
| `praxis:ingest` | You give the session a document. The session writes the document's bytes as one claim, checks each proposition that the document states against the document both ways, sets each proposition against the store's claims, searches for claims that cannot all hold, and reads under a what-if where the document contradicts itself or the store |
| `praxis:read` | You ask a question that the store's claims bear on: what is accepted and why, what is contested, or what is in a contradiction |
| `praxis:work` | A session starts, or claims wait for their machines to run. The session checks your key, trusts the starter machines, and runs `praxis work` |
| `praxis:what-if` | You ask what would follow from a claim. The session reads the claim as accepted in the tag `what-if` and leaves your own tag as it is |
| `praxis:revise` | A thing that a claim of the store describes has changed, or you correct a claim |

In Claude Code, install the plugin:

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

To add the server with no plugin and no skill, run the line for your client:

```sh
claude mcp add praxis -- praxis mcp
codex mcp add praxis -- praxis mcp
```

The server has two tools. `query` reads the store with a query in SPEC's grammar. `mutate` writes one claim, one revision of claims, or one assignment in each call. The command line keeps the rest: `praxis work` runs machines, `praxis trust` sets what a tag trusts, `--key` names a key, and `praxis withdraw` withdraws an assignment. Through the two tools, a session can neither accept a claim nor change what counts.

`mutate`'s reply names each claim that the write made or touched, with the claim's reading, and lists under each claim that is not accepted what the claim waits for. For a claim that no machine is assigned to and that follows once two other claims are accepted, the reply reads:

```text
px-2 [not accepted] Capacity is 100,000
  no machine is assigned to it
  it follows once px-1, px-3 are accepted
```

At a session's start, the server also sends instructions of three paragraphs, which Claude Code and Codex give to the model. The paragraphs state what Praxis is, that a session writes claims and assignments and that its writing accepts nothing, and what the two tools read and write.

## What a session does

SPEC says "An agent writes claims and assignments by a loop of its own, and its writing accepts nothing." A session with the skill `praxis:write` runs that loop as you:

| The session | Does |
|---|---|
| Writes | Your own claim, in your words; the premises that give the claim; and an assignment of each claim to a machine that can prove the claim |
| Signs | With your key, because the session runs as you |
| Assigns your machine | To each statement that only you can prove, by the hash that the first line of each of the server's replies names as your machine |
| Runs, with the skill `work` | `praxis trust` and `praxis work`, in the session's shell, since `mutate` neither trusts nor runs a machine |
| Leaves to you | Each claim assigned to your own machine, a machine that asks you at a terminal of your own |

A claim that the session writes is accepted only when a machine assigned to the claim proves the claim under a key your tag trusts, or when the claim follows from accepted claims, so a wrong proposal stays not accepted. [Doing the work](07-working.md) covers `praxis work` and the claims that wait for you, and [Machines](05-machines.md#trusting-a-machine) covers trust.
