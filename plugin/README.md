# Praxis's plugin

This plugin connects a session of Claude Code or Codex to a [Praxis](../README.md) store. It starts Praxis's MCP server and contains no skill: [Claude Code and Codex](../docs/10-agents.md#the-skills) lists the command that installs Praxis's five skills.

The MCP server, `praxis mcp`, offers a session four tools: `query` reads the store, `mutate` writes claims to it and changes a named view's goals and assigned machines, `work` runs machines on claims and signs their exits, and `trust` asks the person before it changes the machines and the keys of a named view.

The plugin contains no program of its own. It runs the `praxis` command, which must be installed and on `PATH` first; [Installing](../docs/02-install.md) lists the three Homebrew commands.

## What the plugin sends

The plugin and the server send nothing over a network. The server reads and writes one store, a folder on the same computer.

The server runs machines through its tool `work`, as `praxis work` does in a shell: the assigned machines of a named view on the claims that its goals need, or the machines that a call names. The person runs `praxis work`, or a session does with the skill `praxis-work`. Four of the machines that Praxis installs, `entails`, `git-entails`, `oracle`, and `solver`, ask a model by running the `claude` command of the person's own Claude Code. Those machines send a claim's statements, and `git-entails` also lets the model read the files of one commit. A session can run any machine file that it names, as it can in its shell, and a machine's `sign` counts only in a named view that the person has made trust the machine.

## Installing

In a session of Claude Code, one line installs the plugin:

```text
/plugin install praxis --marketplace sunyang713/praxis
```

[Claude Code and Codex](../docs/10-agents.md) lists the commands for a shell and for Codex.
