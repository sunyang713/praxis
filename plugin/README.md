# Praxis's plugin

This plugin connects a session of Claude Code or Codex to a [Praxis](../README.md) store. It starts Praxis's MCP server as `praxis mcp --key me` and contains no skill: [Claude Code and Codex](../docs/10-agents.md#the-skills) lists the command that installs Praxis's five skills.

The MCP server offers a session four tools: `query` reads the store, `mutate` writes claims to it and changes a named view's goals and assigned machines, `work` runs the assigned machines on claims and signs each exit with the machine's own key, and `trust` asks the person before it changes the keys that a named view trusts and the claims that it sets aside.

The plugin contains no program of its own. It runs the `praxis` command, which must be installed and on `PATH` first; [Installing](../docs/02-install.md) lists the three Homebrew commands.

## The store and the key

The server starts in any folder. At each call of a tool, it looks for the nearest store, a folder `.praxis`, in the folder where the session started or in a folder above it. It signs each claim that the session writes with the private key named `me`, the file `.praxis/keys/me` of that store, which it reads at the call. Praxis has no default key: `me` is the name that this plugin's configuration gives to `--key`. At a call that finds the store and the key, where the store's named view `default` has no file, the server makes that file with the key of `me` trusted.

`praxis init` makes a store, and `praxis key me` makes the key. A session with the skill `praxis-work` runs both commands in its first session where the store or the key is absent. Before the two commands, the server keeps running and makes no store, no key, and no named view. Where no store is found, each tool answers with a line that names `praxis init`. Where the store has no key named `me`, a tool that reads works, and a tool that writes a claim answers with a line that names the key's file and `praxis key me`. The first call of a tool after the two commands finds the store and the key.

## What the plugin sends

The plugin and the server send nothing over a network. The server reads and writes one store, a folder on the same computer.

The server runs machines through its tool `work`, as `praxis work` does in a shell: the assigned machines of a named view, on the claims that the view's goals need or on the claims that a call's queries select. The person runs `praxis work`, or a session does with the skill `praxis-work`. Four of the machines that Praxis installs, `entails`, `git-entails`, `oracle`, and `solver`, ask a model by running the `claude` command of the person's own Claude Code. Those machines send a claim's statements, and `git-entails` also lets the model read the files of one commit. A machine is a program with a key of its own, which `praxis view machine` makes, and a machine's `sign` counts only in a named view that trusts the machine's key.

## Installing

In a session of Claude Code, one line installs the plugin:

```text
/plugin install praxis --marketplace sunyang713/praxis
```

[Claude Code and Codex](../docs/10-agents.md) lists the commands for a shell and for Codex.
