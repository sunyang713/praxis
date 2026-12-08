# Claude Code and Codex

`praxis mcp` serves a store to a model's session, and a plugin in this repository starts that server and adds a skill for writing claims. Both need the `praxis` command on `PATH`.

## The plugin

The folder [`plugin/`](../plugin) is a plugin for Claude Code and for Codex. Its skill `praxis:author` has a session write claims by the author's loop in SPEC.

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

The server has two tools. `query` reads the store with any query. `mutate` writes one of three acts, which are an author's: a claim, a revision of claims, or an assignment. Running a machine, a tag, a key, and a withdrawal are the command line's alone, so a session cannot accept a claim or change what counts.

`mutate`'s reply names each claim the act wrote or touched with how it reads, and under a claim that is not accepted, what it waits for:

```text
px-2 [not accepted] Capacity is 100,000
  no machine is assigned to it
  it follows once px-1, px-3 are accepted
```

At a session's start the server also sends three short paragraphs of instructions, which Claude Code and Codex give to the model: what Praxis is, that a session writes claims and assignments and accepts nothing, and what the two tools read and write.

## What a session does

SPEC's author "writes claims and assignments and accepts nothing", and a session with the skill is an author:

| The session | Does |
|---|---|
| Writes | The claim you act on, in your words, the premises that give it, and an assignment of each claim to a machine that can judge it |
| Signs | With your key, since it runs as you |
| Assigns your machine | To each statement that only you can judge, by the hash that the first line of each reply names as your machine |
| Leaves to you | Trusting a machine, and starting a worker: `mutate` has no act for either |

A claim the session writes is accepted only when a machine assigned to it accepts it, so a wrong proposal stays not accepted. [Doing the work](06-working.md) covers the worker and the claims that wait for you, and [Machines](05-machines.md#trusting-a-machine) covers trust.
