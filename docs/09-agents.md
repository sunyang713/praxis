# Claude Code and Codex

`praxis mcp` serves a store to a model's session, and a plugin in this repository starts that server and adds skills for using it. Both need the `praxis` command on `PATH`.

## The plugin

The folder [`plugin/`](../plugin) is a plugin for Claude Code and for Codex. Its skills each tell a session when to reach for the store and how:

| Skill | A session reaches for it when |
|---|---|
| `praxis:write` | It learns or decides something worth keeping: it writes the claim, the premises that give it, and each new claim set against the claims the store holds, by the loop of writing in SPEC |
| `praxis:ingest` | It is handed a document: the document's bytes become one claim, the propositions it states are checked against it both ways, each is set against the store, a search looks for claims that cannot all hold, and a what-if reads where it contradicts itself or the store |
| `praxis:read` | A question may already be answered in the store: what is accepted and why, what is contested, and what is in a contradiction |
| `praxis:work` | A session starts, or claims wait for a machine: it checks your key, trusts the starter machines, and runs `praxis work` |
| `praxis:what-if` | It is to read what would follow from a claim without accepting it |
| `praxis:revise` | Something the store holds has changed |

Two commands install the plugin in Claude Code:

```sh
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

Two commands install the same plugin in Codex:

```sh
codex plugin marketplace add sunyang713/praxis
codex plugin add praxis@praxis
```

In a clone of this repository, `claude --plugin-dir plugin` loads the plugin without an install.

## The server alone

One command adds the server with no plugin and no skill:

```sh
claude mcp add praxis -- praxis mcp
codex mcp add praxis -- praxis mcp
```

The server has two tools. `query` reads the store with any query. `mutate` writes one of three things: a claim, a revision of claims, or an assignment. Running a machine, a tag, a key, and a withdrawal are the command line's alone, so a session cannot accept a claim or change what counts.

`mutate`'s reply names each claim the write made or touched with how it reads, and under a claim that is not accepted, what it waits for:

```text
px-2 [not accepted] Capacity is 100,000
  no machine is assigned to it
  it follows once px-1, px-3 are accepted
```

At a session's start the server also sends three short paragraphs of instructions, which Claude Code and Codex give to the model: what Praxis is, that a session writes claims and assignments and its writing accepts nothing, and what the two tools read and write.

## What a session does

SPEC says "An agent writes claims and assignments by a loop of its own, and its writing accepts nothing", and a session with the skill runs that loop:

| The session | Does |
|---|---|
| Writes | Your own claim, in your words, the premises that give it, and an assignment of each claim to a machine that can prove it |
| Signs | With your key, since it runs as you |
| Assigns your machine | To each statement that only you can prove, by the hash that the first line of each reply names as your machine |
| Runs, with the skill `work` | `praxis trust` and `praxis work` in its shell, which `mutate` does not do |
| Leaves to you | Each claim assigned to your own machine, which asks you at a terminal of your own |

A claim the session writes is accepted only when a machine assigned to it proves it, so a wrong proposal stays not accepted. [Doing the work](06-working.md) covers `praxis work` and the claims that wait for you, and [Machines](05-machines.md#trusting-a-machine) covers trust.
