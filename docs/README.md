# Praxis's documentation

<picture><source media="(prefers-color-scheme: dark)" srcset="../brand/hero-dark.svg"><img src="../brand/hero.svg" alt="Praxis: the language of knowledge and work"></picture>

Each page covers one task or one topic, and [SPEC.md](../SPEC.md) holds the design. A first session with Claude Code needs the first page alone; the pages after it cover the command line, what a store means, and the strategies the plugin's skills follow.

## Start here

| Page | Covers |
|---|---|
| [A first session](first-session.md) | Installing Praxis and the plugin, a key, and three requests to a Claude Code session: set up, ingest a document, read it |
| [Installing](01-install.md) | Homebrew, a build from source, and what Praxis needs at run time |
| [A first store](02-first-store.md) | The sums example on the command line, command by command, and the store in the terminal interface |

## How Praxis works

| Page | Covers |
|---|---|
| [How Praxis reads a store](03-reading.md) | The log, machines, `reconcile`, tags, and a claim about code as the code changes |
| [The command line](04-command-line.md) | Every command, and how a command finds its store, tag, and key |
| [Machines](05-machines.md) | The machines an install holds, trusting and assigning one, and a changed machine |
| [Doing the work](06-working.md) | The loop of work, proving a claim yourself, and what a change made worse |
| [A what-if](07-what-if.md) | Supposing a claim or a revision, in a second tag |
| [Git](08-git.md) | A commit as a claim, the commit's machine, `git-entails`, and git's hook |
| [Claude Code and Codex](09-agents.md) | The MCP server and the plugin |
| [The fleet sample](10-fleet.md) | A larger store, a change to it, and the diff |
| [A change in the fleet](11-change.md) | The same change in SPEC's words, step by step, with its diff, its provenance, and what an interface shows |

## Strategies

A strategy is a pattern of Praxis's writes and reads, and Praxis holds none; [Strategies](strategies/README.md) explains the idea.

| Page | Covers |
|---|---|
| [Setting a claim against the store](strategies/joining.md) | Three claims a pair: what a new claim gives, what gives it, and what it cannot stand with |
| [Ingesting a document](strategies/ingest.md) | A document's bytes as one claim, its propositions checked against it both ways, and its contradictions under a what-if |
| [The search](strategies/search.md) | A NOT over many claims under a key of its own, halved to the smallest |
| [Two machines on one claim](strategies/two-machines.md) | `entails` and `solver` on each NOT, and where they disagree |
| [Writing a machine](strategies/writing-a-machine.md) | The context, the trace, and the exit, with a machine that computes and one that asks a model |
| [Writing a strategy as a skill](strategies/writing-a-skill.md) | A `SKILL.md`, what a strategy may do, and the plugin's skills as strategies |

## Background

| Page | Covers |
|---|---|
| [Case studies](12-case-studies.md) | The graph in law, medicine, accounting, deploys, sources, and a tracker |
| [Prior art](13-prior-art.md) | The results from logic, provenance, and distributed systems that the design takes |
| [core/vectors/](../core/vectors) | Claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes; the folder's `key.pub` is the key that signed the actions |
