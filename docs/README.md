# Praxis's documentation

<picture><source media="(prefers-color-scheme: dark)" srcset="../brand/hero-dark.svg"><img src="../brand/hero.svg" alt="Praxis: the language of knowledge and work"></picture>

Praxis is the language of knowledge and work. You write what you know, or want to know, as claims, and a claim is accepted when a machine that you trust proves it, or when it is derived from claims that are accepted; a claim that is not accepted is work to do. To start with Claude Code, read [A first session](01-first-session.md), and to start with the command line, read [A first store](03-first-store.md).

## Start

- 01 [A first session](01-first-session.md): Praxis and its plugin in Claude Code, from installing to a document's contradictions.
- 02 [Installing](02-install.md): Homebrew, a build from source, and what Praxis needs at run time.
- 03 [A first store](03-first-store.md): a machine, three claims, and the work, on the command line and in the terminal interface.

## Concepts

- 04 [Claims and the graph](04-the-graph.md): statements, premises, conclusions, and NOTs; AND and OR; derived claims; contradictions.
- 05 [Machines](05-machines.md): the machines that Praxis installs, trusting and assigning one, and a machine of your own.
- 06 [How Praxis reads a store](06-reading.md): the log, keys, named views, and what accepted and contested mean.
- 07 [Doing the work](07-working.md): running the machines, and proving a claim yourself.
- 08 [Revisions](08-revisions.md): a change to a claim, the work that the change starts, and what it made worse.

## Guides

- 09 [Ingesting a document](09-ingest.md): a document and its propositions as claims, and its contradictions.
- 10 [Claude Code and Codex](10-agents.md): the MCP server and the plugin's skills.
- 11 [Git](11-git.md): a commit as a claim, and claims about code as the code changes.
- 12 [Writing a machine](12-writing-a-machine.md): what a machine reads, what it writes, and its exit.

## Strategies

A strategy decides what an agent writes: which claims, which revisions, which machine on which claim, and which work to run. Praxis runs no strategy of its own, and each agent chooses its own.

- 13 [The four loops](13-four-loops.md): claiming, revising, assigning, and work.
- 14 [Where a new claim joins](14-joining.md): the three claims that pair a new claim with a claim of the store.
- 15 [Levels](15-levels-and-strategies.md): the claims that pair every set of k claims, and propagation.
- 16 [The search](16-search.md): a NOT over many claims, halved to the claims that it needs.
- 17 [A what-if](17-what-if.md): what would be derived if a claim were accepted, read in a second named view.
- 18 [Giving up a claim](18-giving-up-a-claim.md): a correction, a denial, and a doubt.
- 19 [Two machines on one claim](19-two-machines.md): where `entails` and `solver` disagree.
- 20 [Writing a strategy](20-writing-a-strategy.md): a strategy as a skill for a model's session, and the plugin's skills.

## Reference

- 21 [The command line](21-command-line.md): every command and option.
- 22 [The terminal interface](22-terminal-interface.md): `praxis tui`, its panes, and every key.
- 23 [The web interface](23-web-interface.md): `praxis wui` and its pages.
- [SPEC.md](../SPEC.md): the design in full.
- [core/vectors/](../core/vectors): claims and signed actions, each in a file named by its id, with the key that signed them.

## Background

- 24 [The fleet sample](24-fleet.md): a larger store, a change to it, and the diff.
- 25 [A change in the fleet](25-change.md): the same change, step by step, in SPEC's words.
- 26 [Case studies](26-case-studies.md): claims in law, medicine, accounting, deploys, sources, and a tracker.
- 27 [Prior art](27-prior-art.md): the results from logic, provenance, and distributed systems that the design uses.
- 28 [The fields Praxis draws on](28-fields.md): logic, cybernetics, truth maintenance, and the other fields, with their sources.

## Words

Each word has one meaning on every page, the meaning that [SPEC's words](../SPEC.md#the-words) define.

| Word | Meaning |
|---|---|
| Claim | An entry of a store that is true or false: a statement, or premises and at most one conclusion |
| Statement | A claim's bytes, which machines read and the graph does not |
| Premise, conclusion | The claims that a claim with premises names as its inputs and as its output |
| NOT | A claim with premises and no conclusion, which states that its premises are not all true |
| Derived | The conclusion of an accepted claim whose premises are all accepted |
| Contradiction | An accepted NOT whose premises are all accepted, which Praxis computes and never writes |
| Action | One entry of a store's log: a `claim`, `revise`, `assign`, `withdraw`, or `sign` |
| Key | The SSH key that signs an action |
| Agent | A person, a model's session, or a script that signs actions with a key; never a machine |
| Interface | The command line, the terminal interface, the web interface, the MCP server, or a script |
| Machine | An executable that, run on a claim, exits 0 when it proves the claim and 1 when it does not |
| Exit | What a `sign` records of a run: 0, proved, or 1, not proved |
| Assignment | A claim and a machine that is to run on it, from an `assign` that no `withdraw` has ended |
| Unsigned | An assignment whose machine has no `sign` on its claim yet |
| Work | One run of a machine on a claim |
| What-if machine | A machine that reads nothing and proves every claim that it runs on |
| View | What the function `view` computes from the log and the machines and keys that one agent trusts |
| Named view | A name that an interface saves for a set of machines and keys that an agent trusts |
| Counts | An action counts when the agent trusts its key, and a `sign` when the agent also trusts its machine |
| `accept`, `reject` | A `sign` of exit 0, and of exit 1, that counts; a `reject` is no proof that the claim is false |
| Accepted | Proved by a trusted machine under a trusted key, or derived |
| Contested | Proved by one trusted machine and not proved by another, and still accepted |
| Revision | A claim or a machine that a `revise` names first, with each claim or machine that it revises |
| Revised, current | A claim that a revision revises, and a claim that is not revised |
| Propagation | The strategy that gives each claim that names a revised claim a revision of its own |
| Diff | The claims that are worse in one view than in another |
| Provenance | The accepted claims under a claim, down to the claims that a machine proved |
| Loop | One of claiming, revising, assigning, and work: what an agent wants of a relation, less what the store contains, written as actions |
| Strategy | What an agent wants of a relation, named by its loop |
| Level | At level k, every set of k current claims with no premises has its k + 1 claims with premises |

## The diagrams

Every diagram in these pages uses one notation, so a shape, a line, or a color means the same thing on every page.

### Shapes

- A rectangle is a claim with a statement.
- A rounded box is a claim with premises and a conclusion.
- A hexagon is a NOT: a claim with premises and no conclusion.
- A box with doubled sides is a machine.
- A circle is an agent: a person, a model's session, or a script.
- A cylinder is a store.
- A parallelogram is a thing outside the graph, such as a file, a command, a named view, or a key.

### Lines

- A solid arrow with no label points from a premise to the claim that names it, or from a claim with premises to its conclusion.
- A solid arrow with a label is the relation that the label names, such as "runs" or "trusts".
- A plain line with a label is an assignment of a claim to a machine, labeled proved, not proved, or unsigned.
- A dotted arrow labeled "revised by" is a revision, and points from the earlier claim to the claim that revises it.

### Colors

Each color is a claim's state in the diagram's view.

- Green is accepted.
- Gray is not accepted.
- Gray with a dashed border is revised.
- Yellow, labeled "contested", is contested: a trusted machine proved the claim, and a trusted machine did not.
- Red with a thick border, labeled "in a contradiction", is in a contradiction.

A diagram that shows a view of a store is drawn by [`machines-tests/tests/diagrams.rs`](../machines-tests/tests/diagrams.rs) from a store that the page's own commands make, and the test fails when the page's copy differs from the store's drawing. A diagram of a process or of the parts of Praxis is drawn by hand in the same notation.
