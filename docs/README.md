# Praxis's documentation

<picture><source media="(prefers-color-scheme: dark)" srcset="../brand/hero-dark.svg"><img src="../brand/hero.svg" alt="Praxis: the language of knowledge and work"></picture>

Praxis records claims in a store and tells you which of them are accepted. A claim is a sentence that is true or false, such as "The invoice total is 42", and a claim that is not yet accepted is a task to do. A machine is a program that runs on one claim and exits 0 when it proves the claim. You, a model's session, and a script each write claims and run machines, and each of you signs what you write with a key. Praxis calls each of these writers an agent. In your view of the store, a claim is accepted when a machine that you trust proves it under a key that you trust, or when it is derived from claims that are already accepted.

The pages form two reading orders. In the first order, you learn to write claims, run machines on them, and read what is accepted, and the pages assume no knowledge of Praxis or of logic. In the second order, you learn strategies. A strategy decides what an agent writes: which claims, which revisions, which machine on which claim, and which work to run. Praxis runs no strategy of its own, so the second order is for an agent that wants to find more than the first order finds, such as a contradiction among claims that each look correct.

```text
first order    01 ─► 02 ─► 03 ─► 04 ─► 05 ─► 06 ─► 07 ─► 08 ─► 09 ─► 10 ─► 11 ─► 12 ─► 13 ─► 14
                                                   │
second order                                       └─► 15 ─► 16 ─► 17 ─► 18 ─► 19 ─► 20
```

Each number is a page, and each arrow points from a page to the page that you read next. The second order starts after page 07, which describes the loop of work. The reference, pages 21 to 23, and the background, pages 24 to 28, are for readers of both orders.

To start with Claude Code, read [A first session](01-first-session.md). To start with the command line, read [A first store](03-first-store.md). [SPEC.md](../SPEC.md) states the design in full.

## The first order: claims, machines, and work

### Start

The start pages give the steps that install Praxis and make your first store.

- 01 [A first session](01-first-session.md): installing Praxis and the plugin, making a key, and three requests to a Claude Code session, which set up the store, ingest a document, and ask what the store says.
- 02 [Installing](02-install.md): Homebrew, a build from source, and what Praxis needs at run time.
- 03 [A first store](03-first-store.md): a machine that checks sums and three claims, command by command on the command line, and the same store in the terminal interface.

### Fundamentals

Each page of fundamentals explains one part of Praxis that every later page uses.

- 04 [Claims and the graph](04-the-graph.md): statements, premises, conclusions, and NOTs; AND and OR; when a claim is derived; and a contradiction.
- 05 [Machines](05-machines.md): the machines that Praxis installs, trusting and assigning one, a machine of your own, and a changed machine.
- 06 [How Praxis reads a store](06-reading.md): the log, keys, the function `view`, named views, what accepted and contested mean, and two agents' views of one log.
- 07 [Doing the work](07-working.md): the loop of work, and proving a claim yourself.
- 08 [Revisions](08-revisions.md): a revision, revised and current claims, the work a revision starts, a claim about code as the code changes, and what a change made worse.
- 09 [A what-if](17-what-if.md): what would be derived if a claim or a revision were accepted, read in a second named view.

### Guides

Each guide gives the steps of one task.

- 10 [Ingesting a document](09-ingest.md): a document's bytes as one claim, its propositions checked against it both ways, and its contradictions under a what-if.
- 11 [Claude Code and Codex](10-agents.md): the MCP server and the plugin's skills.
- 12 [Git](11-git.md): a commit as a claim, the commit's machine, `git-entails`, and git's hook.
- 13 [Writing a machine](12-writing-a-machine.md): the context that a machine reads on standard input, the trace that it writes on standard error, and its exit code, with a machine that computes and one that asks a model.
- 14 [Writing a skill](20-writing-a-strategy.md): a `SKILL.md`, what a skill may do, and the plugin's skills.

## The second order: strategies

In SPEC's terms, a strategy is what an agent wants of a relation: a function from the store's relations to what one of the four loops writes. Each strategy is a program or a skill outside the core, and each agent chooses its own strategies, as SPEC's [The agent's own choices](../SPEC.md#the-agents-own-choices) states.

- 15 [Reconciliation: the four loops](13-four-loops.md): the loops of claiming, revising, assigning, and work, each of which compares what an agent wants of one relation with what the store contains and writes the difference; strategies; the two ways a claim comes to be.
- 16 [Where a new claim joins](14-joining.md): three claims for each pair of a new claim and a claim of the store, which find what the new claim gives, what gives the new claim, and which claims cannot all be true with the new claim.
- 17 [Levels and strategies](15-levels-and-strategies.md): the k + 1 claims of a set of k, the property at level k, narrowings, and propagation.
- 18 [The search for a NOT of three or more](16-search.md): a NOT over many claims, worked under a separate key for the search and halved until no claim can be left out of it, provided that the machine proves every true NOT; and one NOT of a new claim and the whole store, the fast check of where the new claim joins.
- 19 [Giving up a claim](18-giving-up-a-claim.md): a correction, a NOT that revises one of its premises, a denial or doubt, and a `sign` of exit 1 by your own machine.
- 20 [Two machines on one claim](19-two-machines.md): `entails` and `solver` on each NOT, where they disagree, and comparing a machine with its revision.

## Reference

The reference lists every command and option, and every screen and key of the interfaces.

- 21 [The command line](21-command-line.md): every command, and how a command finds its store, named view, and key.
- 22 [The terminal interface](22-terminal-interface.md): `praxis tui`, its panes, the five dimensions of its list, what each key writes, and every key.
- 23 [The web interface](23-web-interface.md): `praxis wui`, its pages, trust and time on a page, and what its marks mean.

The folder [core/vectors/](../core/vectors) contains claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes, and the folder's `key.pub` is the key that signed the actions.

## Background

Each background page works one example through, or gives the cases and the literature behind the design.

- 24 [The fleet sample](24-fleet.md): a larger store, a change to it, and the diff.
- 25 [A change in the fleet](25-change.md): the same change in SPEC's words, step by step, with its diff, its provenance, and what an interface shows.
- 26 [Case studies](26-case-studies.md): the graph of claims in law, medicine, accounting, deploys, sources, and a tracker.
- 27 [Prior art](27-prior-art.md): the results from logic, provenance, and distributed systems that the design uses.
- 28 [The fields Praxis draws on](28-fields.md): logic and type theory, logic programming, truth maintenance, cybernetics, speech acts, authentication, provenance, and bookkeeping, and the part of Praxis that each gives.

## Words

Each word below has one meaning on every page, the meaning that [SPEC's words](../SPEC.md#the-words) define, and links to the page that explains it first.

### The graph

- [Claim](04-the-graph.md): an entry of a store that is true or false. A claim has a statement, or it names other claims as its premises and at most one claim as its conclusion.
- [Statement](04-the-graph.md#the-shapes-of-a-claim): a claim's bytes, which machines read and the graph does not.
- [Premise and conclusion](04-the-graph.md#the-shapes-of-a-claim): the claims that a claim with premises names as its inputs and as its output.
- [NOT](04-the-graph.md#a-not-and-a-contradiction): a claim with premises and no conclusion, which states that its premises are not all true.
- [Derived](04-the-graph.md#derived): a claim is derived when it is the conclusion of an accepted claim whose premises are all accepted.
- [Contradiction](04-the-graph.md#a-not-and-a-contradiction): an accepted NOT whose premises are all accepted. Praxis computes a contradiction and never writes it.

### The log

- [Action](06-reading.md#the-log): one entry of a store's log, of one of five types: `claim`, `revise`, `assign`, `withdraw`, or `sign`.
- [Key](06-reading.md#the-log): the SSH key that signs an action.
- [Agent](06-reading.md): a person, a model's session, or a script that signs actions with a key. A machine is never an agent.
- [Interface](10-agents.md): the command line, the terminal interface, the MCP server, or a script, through which an agent writes and reads a store.

### Machines and work

- [Machine](05-machines.md): an executable that, run on a claim, exits 0 when it proves the claim and 1 when it does not.
- [Exit](12-writing-a-machine.md#the-exit): what a `sign` records of a run: 0, the machine proved the claim, or 1, it did not.
- [Assignment](05-machines.md#assigning-a-machine): a claim and a machine that is to run on it, from an `assign` that no `withdraw` has ended.
- [Unsigned](07-working.md#the-loop-of-work): an assignment whose machine has no `sign` on its claim yet.
- [Work](07-working.md): one run of a machine on a claim. Proved is what the run did, the same for every agent.
- [The what-if machine](17-what-if.md): a machine that reads nothing and proves every claim it runs on.

### A view

- [View](06-reading.md#a-view): what the function `view` computes from the log and the machines and keys that one agent trusts.
- [Named view](06-reading.md#two-agents-one-log): a name that an interface saves for a set of machines and keys that an agent trusts.
- [Counts](06-reading.md#a-view): an action counts in an agent's view when the agent trusts its key, and a `sign` counts when the agent also trusts its machine.
- [`accept` and `reject`](06-reading.md#a-view): the relations of the `sign` actions of exit 0 and of exit 1 that count; an `accept` is one such `sign`. A `reject` is no proof that the claim is false.
- [Accepted](06-reading.md#a-view): a claim that a trusted machine proved under a trusted key, or that is derived.
- [Contested](06-reading.md#a-view): a claim that one trusted machine proved and another did not. A contested claim is still accepted.

### Change

- [Revision](08-revisions.md): a claim or a machine that a `revise` action names first, with each claim or machine that it revises.
- [Revised and current](08-revisions.md#revised-and-current): a claim that a revision revises, and a claim that is not revised.
- [Propagation](08-revisions.md#the-work-a-revision-starts): the strategy that gives each claim that names a revised claim a revision of its own, a propagated revision.
- [Diff and provenance](08-revisions.md#what-a-change-made-worse): the claims that are worse in one view than in another, and the accepted claims under a claim, down to the claims that a machine proved.

### Strategies

- [Loop](13-four-loops.md): an agent's comparison of what it wants of one relation with what the store contains, written as that relation's actions. There are four: claiming, revising, assigning, and work. SPEC calls their form reconciliation.
- [Strategy](13-four-loops.md#strategies): what an agent wants of a relation, named by its loop.
- [Level](15-levels-and-strategies.md): at level k, every set of k current claims with no premises has its k + 1 claims with premises.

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
