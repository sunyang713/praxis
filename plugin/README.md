# Praxis's plugin

This plugin connects a session of Claude Code or Codex to a [Praxis](../README.md) store. It starts Praxis's MCP server, and it adds six skills.

- The MCP server, `praxis mcp`, offers a session three tools: `query` reads the store, `mutate` writes claims and assignments to it, and `trust` asks the person before it changes the machines and the keys of a named view.
- The skill `write` has a session write claims by the loop of claiming in [SPEC](../SPEC.md), set each new claim against the claims in the store, and assign machines to the claims by the loop of assigning. A session is an agent that writes claims and assignments, and its writing accepts nothing.
- The skill `ingest` ingests a document: its bytes become one claim, its propositions are checked against it both ways, and a what-if reads where it contradicts itself or the store.
- The skill `read` has a session answer from the store: what is accepted and why, and what is contested or in a contradiction.
- The skill `work` has a session check the person's key, trust the starter machines, and run `praxis work` after each batch of writes.
- The skill `what-if` has a session read what would be derived from a claim without accepting it.
- The skill `revise` has a session record a change as a revision and run the programs `propagate-claim` and `propagate-revise`, so each claim that names the revised claim gets a propagated revision and is proved again.

The plugin contains no program of its own. It runs the `praxis` command, which must be installed and on `PATH` first; [Installing](../docs/02-install.md) lists the three Homebrew commands, which build the repository's latest commit, the commit that an installed plugin also tracks.

## What the plugin sends

The plugin and the server send nothing over a network. The server reads and writes one store, a folder on the same computer.

The server runs no machine. `praxis work` runs the machines assigned to the claims, and the person runs it, or a session does with the skill `work`. Four of the machines that Praxis installs, `entails`, `git-entails`, `oracle`, and `solver`, ask a model by running the `claude` command of the person's own Claude Code. Those machines send a claim's statements, and `git-entails` also lets the model read the files of one commit. A person chooses the machines of each named view, so no machine runs that the person has not trusted.

## Installing

In a session of Claude Code, one line installs the plugin:

```text
/plugin install praxis --marketplace sunyang713/praxis
```

[Claude Code and Codex](../docs/10-agents.md) lists the commands for a shell and for Codex.
