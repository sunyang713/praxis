# Praxis's plugin

This plugin connects a session of Claude Code or Codex to a [Praxis](../README.md) store. It starts Praxis's two MCP servers, as `praxis mcp --key me` and `praxis view mcp`, and contains no skill: [Claude Code and Codex](../docs/10-agents.md#the-skills) lists the command that installs Praxis's five skills.

`praxis mcp`, which the plugin's configuration names `store`, offers a session one tool for each command of the top level, `init`, `key`, `claim`, `sign`, `query`, `log`, `context`, `diff`, `work`, and `verify`, and no other tool. `praxis view mcp`, which the configuration names `view`, offers one tool for each command under `praxis view`, `trust`, `aside`, `goal`, `assign`, `machine`, and `name`, and no other tool. A tool has its command's word and its command's arguments, options, and description, and it answers with what the command prints. A tool takes no key: the private key that `--key` named signs each write of the session through `praxis mcp`, and `praxis view mcp` signs nothing. The tools `trust`, `aside`, and `name` of `praxis view mcp` ask the person before they change the keys that a named view trusts, the claims that it sets aside, and the name that it gives a key.

The plugin contains no program of its own. It runs the `praxis` command, which must be installed and on `PATH` first; [Installing](../docs/02-install.md) lists the three Homebrew commands.

## The store and the key

Each server starts in any folder. At each call of a tool, it looks for the nearest store, a folder `.praxis`, in the folder where the session started or in a folder above it. `praxis mcp` signs each claim that the session writes with the private key named `me`, the file `.praxis/keys/me` of that store, which it reads at the call. Praxis has no default key: `me` is the name that this plugin's configuration gives to `--key`. At a call that finds the store and the key, where the store's named view `default` has no file, `praxis mcp` makes that file with the key of `me` trusted.

`praxis init`, or the tool `init`, makes a store, and `praxis key me`, or the tool `key`, makes the key. A session with the skill `praxis-work` calls both tools in its first session where the store or the key is absent. Before the two, each server keeps running and makes no store, no key, and no named view. Where no store is found, each tool but `init` answers with a line that names `praxis init`. Where the store has no key named `me`, a tool that reads works, and a tool that writes to the log answers with a line that names the key's file and `praxis key me`. The first call of a tool after the two finds the store and the key.

## What the plugin sends

The plugin and its servers send nothing over a network. The servers read and write one store, a folder on the same computer.

`praxis mcp` runs machines through its tool `work`, as `praxis work` does: the assigned machines of a named view, each on the claims that its own query selects among the claims that the view's goals need or that a call's queries select. The person runs `praxis work`, or a session calls the tool with the skill `praxis-work`. Four of the machines that Praxis installs, `entails`, `git-entails`, `oracle`, and `solver`, ask a model by running the `claude` command of the person's own Claude Code. Those machines send a claim's statements, and `git-entails` also lets the model read the files of one commit. A machine is a program with a key of its own, which `praxis view machine` makes, and a machine's `sign` counts only in a named view that trusts the machine's key.

## Installing

In a session of Claude Code, one line installs the plugin:

```text
/plugin install praxis --marketplace sunyang713/praxis
```

[Claude Code and Codex](../docs/10-agents.md) lists the commands for a shell and for Codex.
