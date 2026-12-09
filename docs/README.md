# Praxis's documentation

<picture><source media="(prefers-color-scheme: dark)" srcset="../brand/hero-dark.svg"><img src="../brand/hero.svg" alt="Praxis: the language of knowledge and work"></picture>

Each page covers one task or one topic, and [SPEC.md](../SPEC.md) holds the design.

| Page | Covers |
|---|---|
| [Installing](01-install.md) | Homebrew, a build from source, and what Praxis needs at run time |
| [A first store](02-first-store.md) | The sums example, command by command, and the store in the terminal interface |
| [How Praxis reads a store](03-reading.md) | The log, machines, `reconcile`, tags, and a claim about code as the code changes |
| [The command line](04-command-line.md) | Every command, and how a command finds its store, tag, and key |
| [Machines](05-machines.md) | The machines an install holds, trusting and assigning one, a machine of your own, and a changed machine |
| [Doing the work](06-working.md) | The loop of work, proving a claim yourself, and what a change made worse |
| [A what-if](07-what-if.md) | Supposing a claim or a revision, in a second tag |
| [Git](08-git.md) | A commit as a claim, the commit's machine, git's machine, and git's hook |
| [Claude Code and Codex](09-agents.md) | The MCP server and the plugin |
| [The fleet sample](10-fleet.md) | A larger store, a change to it, and the diff |
| [A change in the fleet](11-change.md) | The same change in SPEC's words, step by step, with its diff, its provenance, and what an interface shows |
| [Case studies](12-case-studies.md) | The graph in law, medicine, accounting, deploys, sources, and a tracker |
| [Prior art](13-prior-art.md) | The results from logic, provenance, and distributed systems that the design takes |
| [core/vectors/](../core/vectors) | Claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes; the folder's `key.pub` is the key that signed the actions |
