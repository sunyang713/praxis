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

The server has two tools: `query` reads the store, and `mutate` writes actions to the store.
