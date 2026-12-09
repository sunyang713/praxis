# Praxis's documentation

<picture><source media="(prefers-color-scheme: dark)" srcset="../brand/hero-dark.svg"><img src="../brand/hero.svg" alt="Praxis: the language of knowledge and work"></picture>

Read the pages in order: each page builds on the pages before it, and each page's kind says what the page is for. To start with Claude Code, read [A first session](01-first-session.md), which holds every step of a first session; to start with the command line, read [A first store](03-first-store.md). [SPEC.md](../SPEC.md) states the design.

| # | Page | Kind | Covers |
|---|---|---|---|
| 01 | [A first session](01-first-session.md) | Start | Installing Praxis and the plugin, making a key, and three requests to a Claude Code session: set up, ingest a document, and ask what the store says |
| 02 | [Installing](02-install.md) | Start | Homebrew, a build from source, and what Praxis needs at run time |
| 03 | [A first store](03-first-store.md) | Start | A machine that checks sums and three claims, command by command on the command line, and the same store in the terminal interface |
| 04 | [Claims and the graph](04-the-graph.md) | Fundamental | Statements, premises, conclusions, and NOTs; AND and OR; when a claim follows; a contradiction |
| 05 | [Machines](05-machines.md) | Fundamental | The machines an install holds, trusting and assigning one, a machine of your own, and a changed machine |
| 06 | [How Praxis reads a store](06-reading.md) | Fundamental | The log, keys, `reconcile`, tags, accepted, contested, and two agents reading one log |
| 07 | [Doing the work](07-working.md) | Fundamental | The loop of work, and proving a claim yourself |
| 08 | [Where a new claim joins](08-joining.md) | Fundamental | Three claims for each pair of a new claim and a claim of the store: what the new claim gives, what gives the new claim, and what the new claim cannot stand with; the pair-by-pair check, the thorough one |
| 09 | [Revisions](09-revisions.md) | Fundamental | A revision, revised and current claims, the work a revision starts, a claim about code as the code changes, and what a change made worse |
| 10 | [A what-if](10-what-if.md) | Fundamental | What a claim or a revision would lead to, read in a second tag |
| 11 | [Ingesting a document](11-ingest.md) | Guide | A document's bytes as one claim, its propositions checked against it both ways, and its contradictions under a what-if |
| 12 | [Claude Code and Codex](12-agents.md) | Guide | The MCP server and the plugin's skills |
| 13 | [Git](13-git.md) | Guide | A commit as a claim, the commit's machine, `git-entails`, and git's hook |
| 14 | [Writing a machine](14-writing-a-machine.md) | Guide | The context, the trace, and the exit, with a machine that computes and one that asks a model |
| 15 | [Writing a skill](15-writing-a-skill.md) | Guide | A `SKILL.md`, what a skill may do, and the plugin's skills |
| 16 | [The search for a NOT of three or more](16-search.md) | Strategy | A NOT over many claims, worked under a key kept for the search and halved to a minimal NOT, from which no claim can be left out; one NOT of a new claim and the whole store, the fast check of where the claim joins |
| 17 | [Two machines on one claim](17-two-machines.md) | Strategy | `entails` and `solver` on each NOT, where they disagree, and comparing a machine with its revision |
| 18 | [The command line](18-command-line.md) | Reference | Every command, and how a command finds its store, tag, and key |
| 19 | [The fleet sample](19-fleet.md) | Background | A larger store, a change to it, and the diff |
| 20 | [A change in the fleet](20-change.md) | Background | The same change in SPEC's words, step by step, with its diff, its provenance, and what an interface shows |
| 21 | [Case studies](21-case-studies.md) | Background | The graph of claims in law, medicine, accounting, deploys, sources, and a tracker |
| 22 | [Prior art](22-prior-art.md) | Background | The results from logic, provenance, and distributed systems that the design takes |

| Kind | A page of that kind |
|---|---|
| Start | Takes you from nothing installed to a first store |
| Fundamental | Explains one part of Praxis that each later page uses |
| Guide | Gives the steps of one task |
| Strategy | Gives a pattern of writes and reads that an agent chooses to follow; Praxis holds no strategy, as SPEC's "The agent's own choices" states |
| Reference | Lists every command and option |
| Background | Works one example through, or gives the cases and the literature behind the design |

The folder [core/vectors/](../core/vectors) holds claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes, and the folder's `key.pub` is the key that signed the actions.

## The diagrams

Every diagram in these pages draws Praxis in one notation, so a shape, a color, or a line means the same thing on every page:

| Drawn as | Means |
|---|---|
| A rectangle | A claim with a statement |
| A rounded box | A claim with premises and a conclusion |
| A hexagon | A NOT: a claim with premises and no conclusion |
| A box with doubled sides | A machine |
| A circle | An agent: a person, a model's session, or a script |
| A cylinder | A store |
| A parallelogram | A thing outside the graph, such as a file, a command, a tag, or a key |
| A solid arrow with no label | A premise into the claim that names it, or a claim with premises into its conclusion |
| A solid arrow with a label | The relation that the label names, such as "runs" or "trusts" |
| A plain line, labeled | An assignment of a claim to a machine, with what the machine's run gave: proved, not proved, or unsigned |
| A dotted arrow labeled "revised by" | A revision, from the earlier claim to the claim that revises it |
| Green | Accepted in the diagram's tag |
| Gray | Not accepted in the diagram's tag |
| Gray with a dashed border | Revised |
| Yellow, labeled "contested" | Contested: an accept and a reject |
| Red with a thick border, labeled "in a contradiction" | In a contradiction |

A diagram that shows what a store reads is drawn by [`machines-tests/tests/diagrams.rs`](../machines-tests/tests/diagrams.rs) from a store that the page's own commands make, and the test fails when the page's copy differs from the store's drawing. A diagram of a process or of the parts of Praxis is drawn by hand in the same notation.
