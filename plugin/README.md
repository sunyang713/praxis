# Praxis's plugin

This plugin connects a session of Claude Code or Codex to a [Praxis](../README.md) store. It starts Praxis's MCP server and contains no skill: an install of Praxis writes the six skills under `share/praxis/skills/`, and [Claude Code and Codex](../docs/10-agents.md#the-skills) lists the command that links them into a session's skills folder.

The MCP server, `praxis mcp`, offers a session three tools: `query` reads the store, `mutate` writes claims and assignments to it, and `trust` asks the person before it changes the machines and the keys of a named view.

The plugin contains no program of its own. It runs the `praxis` command, which must be installed and on `PATH` first; [Installing](../docs/02-install.md) lists the three Homebrew commands.

## What the plugin sends

The plugin and the server send nothing over a network. The server reads and writes one store, a folder on the same computer.

The server runs no machine. `praxis work` runs the machines assigned to the claims, and the person runs it, or a session does with the skill `praxis-work`. Four of the machines that Praxis installs, `entails`, `git-entails`, `oracle`, and `solver`, ask a model by running the `claude` command of the person's own Claude Code. Those machines send a claim's statements, and `git-entails` also lets the model read the files of one commit. A person chooses the machines of each named view, so no machine runs that the person has not trusted.

## Installing

In a session of Claude Code, one line installs the plugin:

```text
/plugin install praxis --marketplace sunyang713/praxis
```

[Claude Code and Codex](../docs/10-agents.md) lists the commands for a shell and for Codex.
