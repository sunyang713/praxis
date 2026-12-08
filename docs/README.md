# Praxis's documentation

Each page covers one task or one topic, and [SPEC.md](../SPEC.md) holds the design.

| Page | Covers |
|---|---|
| [Installing](install.md) | Homebrew, a build from source, and what Praxis needs at run time |
| [A first store](first-store.md) | The sums example, command by command |
| [How Praxis reads a store](reading.md) | The log, machines, `reconcile`, tags, and a claim about code as the code changes |
| [The command line](command-line.md) | Every command, and how a command finds its store, tag, and key |
| [Machines](machines.md) | The machines an install holds, trusting and assigning one, a machine of your own, and a changed machine |
| [Doing the work](working.md) | A worker, judging a claim yourself, and what a change made worse |
| [A what-if](what-if.md) | Supposing a claim or a revision, in a second tag |
| [Git](git.md) | Git's hook and a command machine |
| [Claude Code and Codex](agents.md) | The MCP server and the plugin |
| [The fleet sample](fleet.md) | A larger store, a change to it, and the diff |
| [A change in the fleet](change.md) | The same change in SPEC's words, step by step, with its diff, its provenance, and what a person sees |
| [Case studies](case-studies.md) | The graph in law, medicine, accounting, deploys, sources, and a tracker |
| [Prior art](prior-art.md) | The results from logic, provenance, and distributed systems that the design takes |
| [core/vectors/](../core/vectors) | Claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes; the folder's `key.pub` is the key that signed the actions |
