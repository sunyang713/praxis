# Praxis's plugin

This plugin connects a session of Claude Code or Codex to a [Praxis](../README.md) store. It starts Praxis's MCP server, and it adds one skill.

| Part | Does |
|---|---|
| The MCP server, `praxis mcp` | Gives a session two tools: `query` reads the store, and `mutate` writes claims and assignments to it |
| The skill `author` | Has a session write claims by the author's loop in [SPEC](../SPEC.md): a session writes claims and assignments, and accepts nothing |

The plugin holds no program of its own. It runs the `praxis` command, which must be installed and on `PATH` first; [Installing](../docs/01-install.md) gives the three Homebrew commands, which build the repository's latest commit, as an installed plugin follows it.

## What the plugin sends

The plugin and the server send nothing over a network. The server reads and writes one store, a folder on the same computer.

The server runs no machine. A worker runs the machines assigned to the claims, and the person starts a worker with `praxis work`. Three of the machines an install holds, `follows`, `oracle`, and `git`, ask a model by running the `claude` command of the person's own Claude Code. Those machines send a claim's statements, and `git` also lets the model read the files of one commit. A person chooses which machines a tag trusts, so no machine runs that the person has not trusted.

## Installing

In a session of Claude Code, one line installs the plugin:

```text
/plugin install praxis --marketplace sunyang713/praxis
```

[Claude Code and Codex](../docs/09-agents.md) gives the commands for a shell and for Codex.
