# Praxis's documentation

<picture><source media="(prefers-color-scheme: dark)" srcset="../brand/hero-animated-dark.svg"><img src="../brand/hero-animated.svg" alt="Praxis: the language of knowledge and work"></picture>

Praxis is the language of knowledge and work. You write what you know, or want to know, as claims, and a claim is accepted when a key that you trust signs exit 0 on it, as the key of a machine does when the machine proves the claim, or when it is derived from claims that are accepted; a claim that is not accepted is work to do. To start with Claude Code, read [A first session](01-first-session.md), and to start with the command line, read [A first store](03-first-store.md).

## Start

- 01 [A first session](01-first-session.md): Praxis, its skills, and its plugin in Claude Code, from installing to a document's contradictions.
- 02 [Installing](02-install.md): Homebrew, a build from source, and what Praxis needs at run time.
- 03 [A first store](03-first-store.md): a machine, three claims, and the work, on the command line and in the terminal interface.

## Concepts

- 04 [Claims and the graph](04-the-graph.md): statements, premises, conclusions, and NOTs; AND and OR; derived claims; contradictions.
- 05 [Machines](05-machines.md): the machines that Praxis installs, trusting one, the assigned machines, and a machine of your own.
- 06 [How Praxis reads a store](06-reading.md): the log, keys, named views, and what accepted and contested mean.
- 07 [Doing the work](07-working.md): the goals, the assigned machines, the loop of work, and your own judgement of a claim.
- 08 [Corrections](08-revisions.md): a new claim and the setting aside of the old one, and what a correction costs.

## Guides

- 09 [Ingesting a document](09-ingest.md): a document and its propositions as claims, and its contradictions.
- 10 [Claude Code and Codex](10-agents.md): the two MCP servers, the skills, and the plugin.
- 11 [Git](11-git.md): a commit as a claim, and claims about the code at a commit.
- 12 [Writing a machine](12-writing-a-machine.md): what a machine reads, what it writes, and its exit.

## Strategies

A strategy is a program that decides which claims to write. The claims that it writes are proposals, signed with the strategy's key, and an agent that does not trust that key accepts each only on a proof, so each agent chooses its own strategies, and Praxis runs none of them.

- 13 [The two loops](13-four-loops.md): the loop of claiming and the loop of work.
- 14 [Where a new claim joins](14-joining.md): the three claims that pair a new claim with a claim of the store.
- 15 [Levels](15-levels-and-strategies.md): the claims that pair every set of k claims.
- 16 [The search](16-search.md): a NOT over many claims, halved to the claims that it needs.
- 17 [A what-if](17-what-if.md): what would be derived if a claim were accepted, read in a second named view.
- 18 [Giving up a claim](18-giving-up-a-claim.md): a correction, a denial, and a doubt.
- 19 [Two machines on one claim](19-two-machines.md): where `entails` and `solver` disagree.
- 20 [Writing a strategy](20-writing-a-strategy.md): a strategy as a skill for a model's session, and Praxis's skills.

## Reference

- 21 [The command line](21-command-line.md): every command and option.
- 22 [The terminal interface](22-terminal-interface.md): `praxis tui`, its panes, and every key.
- 23 [The web interface](23-web-interface.md): `praxis wui`, its one application, and the contract of a view.
- 35 [SMT-LIB statements](35-smt-lib.md): the text that the machine `smt-decides` reads, the declarations that statements share, and how z3 decides a claim.
- 36 [The logic kit](36-logic-kit.md): the named relations from a statement in SMT-LIB to its symbols, its values, and its line of English.
- 37 [Colour and motion for claim-store interfaces](37-colour-and-motion.md): the rules for the colour and the motion of a view, with their sources, a method for a palette, the application's palette with the figures that the program `colour` computes, and where the web interface differs from the rules today.
- [SPEC.md](../SPEC.md): the design in full.
- [core/vectors/](../core/vectors): claims and signed actions, each in a file named by its id, with the key that signed them.

## Background

- 24 [The fleet sample](24-fleet.md): a larger store, a correction to it step by step, and the diff.
- 25 [Case studies](25-case-studies.md): claims in law, medicine, accounting, deploys, sources, and a tracker.
- 26 [The fields Praxis draws on](26-fields.md): logic, cybernetics, truth maintenance, distributed systems, and the other fields, with their sources.

## Demos

Each demo is a read-only example store. The site's application opens a store on a view of its own where one applies to it, as the Sudoku opens on its deduction and the schools on their terrain, two pages of the examples, and every store has the hood under it: the graph of its claims in SPEC's words.

- 28 [The Sudoku](28-sudoku.md): two puzzles that a Python script solves by two rules and by supposing a digit and refuting it, each step proved by a machine that computes, drawn as the board filling in with each cell opened on the cells that force it; <a href="../stores/?store=sudoku">the published puzzle</a> and <a href="../stores/?store=sudoku-2">the second</a>.

- 30 [The tracker](30-tracker.md): a team's project of three goals over time, with two people's judgements, four machines, and a correction, drawn on the approach, the example's page of where the work stands and what to do next; <a href="../stores/?store=tracker">the published store</a> and <a href="../stores/?store=tracker-2">its second project</a>.

- 31 [The Constitution](31-constitution.md): parts of the United States Constitution and the amendments that superseded them; <a href="../stores/?store=constitution">the published store</a>.

- 32 [The schools](32-schools.md): the debate over free will as 47 statements in SMT-LIB, 23 arguments that z3 proved valid, and five schools, each a key that signs its premises, drawn as a terrain on which trusting a school lights its ground and two schools meet at fault lines; a second text maps the debate over personal identity; <a href="../stores/?store=schools">the published store</a> and <a href="../stores/?store=schools-2">the second text</a>.

- 34 [The drone](34-drone.md): a configurator of a small camera drone, its parts' figures, two designers' choices, and what follows from each, proved by z3 and drawn to scale from the parts chosen, with a contradiction where it sits on the airframe; <a href="../stores/?store=drone">the published drone</a> and <a href="../stores/?store=drone-2">the second drone</a>, a mapping hexacopter.

- 38 [The fleet](38-dispatch.md): a morning of four delivery vans on the map of their district, moving as the log moves, with each range a ring, each assignment a route, and each conflict a red ring where it happens, each derivation proved by z3; <a href="../stores/?store=fleet">the published fleet</a> and <a href="../stores/?store=fleet-2">the second fleet</a>, three drones over an estuary.

- 39 [The spreadsheet](39-spreadsheet.md): a bakery's budget for a year as a set of claims in sentences of English, in which a strategy computes each cell from its formula month by month, the workbook's arithmetic, a machine of the example's folder, proves each step and each check, two figures for March fork the budget and break the bank's condition, and a correction to December's wages recomputes what rests on it, drawn as cash that flows through the months; <a href="../stores/?store=spreadsheet">the published store</a> and <a href="../stores/?store=spreadsheet-2">the second budget</a>.

- 40 [Competing hypotheses](40-hypotheses.md): an investigation of an engine's loss of power in which evidence, arriving over time from sources of differing reliability, refutes four of five hypotheses, each refutation proved by z3, drawn as a clock face on which the evidence cuts the hypotheses; <a href="../stores/?store=hypotheses">the published store</a> and <a href="../stores/?store=hypotheses-2">the second</a>.

- 41 [The wardrobe](41-wardrobe.md): what to wear on each day of a week, decided from two forecasters' readings, twelve garments, a calendar, a laundry day, and the wearer's rules, each piece forced or chosen with a wish by z3 one at a time; <a href="../stores/?store=wardrobe">the published store</a> and <a href="../stores/?store=wardrobe-2">the second wardrobe</a>, a cellist's week in July.

- 42 [The wedding table](42-wedding.md): one round table of ten seats, filled from what five people say about ten guests by a Python script that supposes a placing and refutes it, each refutation proved by a machine that computes, with a feud that one key states and another denies; <a href="../stores/?store=wedding">the published store</a>, which opens on its seating, the table from above.

## Words

Each word has one meaning on every page, the meaning that [SPEC's terms](../SPEC.md#terms) define.

- Claim: a statement, or a claim with premises: premises and at most one conclusion.
- Statement: a claim that consists of bytes in some language, which machines read and the core compares by their bytes alone.
- Premise, conclusion: the statements that a claim with premises names as its inputs and as its output.
- NOT: a claim with premises and no conclusion, which states that its premises cannot all be true.
- Derived: accepted as the conclusion of an accepted claim whose premises are all accepted.
- Contradiction: an accepted NOT whose premises are all accepted, which Praxis computes and never writes.
- Action: one entry of a store's log, a `sign`: a key's signature that states an exit on a claim.
- Key: a public key of SLH-DSA-SHA2-128s, which signs an action; `praxis key` makes a person's key, and `praxis view machine` makes a machine's.
- Agent: a holder of a key, such as a person, a model's session, or a script.
- Interface: the command line, the terminal interface, the web interface, or an MCP server.
- Machine: a program together with a key of its own; run on a claim, the program exits 0 when it proves the claim and with any other code when it does not, and the key signs the exit.
- Exit: what a `sign` states on a claim: 0, proved, or 1, not proved.
- Work: one run of a machine on a claim.
- What-if key: a key kept for a what-if, which signs exit 0 on a claim and which only the named view of the what-if trusts.
- Trust: the keys that an agent chooses, whose `sign` actions count in its view.
- Set aside: chosen by an agent to be left out of its view; a claim set aside, and each statement whose every derivation depends on it, is not accepted there, whatever key signed exit 0 on it.
- Goals: the claims that an agent wants accepted.
- Assigned machines: the set of machines that the loop of work runs on each claim that the goals need.
- View: the log read with one agent's trust and claims set aside.
- Named view: a file of `.praxis/views/`, in the store's folder, that names one agent's trust, claims set aside, goals, assigned machines with the query of each, and machines.
- Counts: a `sign` counts when the agent trusts its key.
- `accept`, `reject`: a `sign` of exit 0 and a `sign` of exit 1 that counts; a `reject` is no proof that the claim is false.
- Accepted: not set aside, and with an `accept` or derived.
- Contested: with an `accept` and a `reject`, and still accepted unless set aside.
- Needed: each goal, for each needed statement, every claim that concludes the statement, with that claim's premises, and every NOT whose premises are all needed, whichever key wrote the NOT.
- Work left: the runs that the goals still need, each pair of an assigned machine and a needed claim that the machine's query selects and that is not set aside, where the machine's key has no `sign` on the claim.
- Correction: a new claim and the setting aside of the old one.
- Diff: the claims that are worse in one view than in another.
- Provenance: the accepted claims under a claim, down to the `accept` actions on them.
- Loop: the loop of claiming, which writes the claims that a strategy calls for, or the loop of work, which writes a `sign` on each claim that the goals need.
- Strategy: a program that decides which claims to write.
- Level: at level k, every set of k claims with no premises has its k + 1 claims with premises.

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
- A plain line with a label joins a claim to a machine or to a key, and is a `sign` on the claim: of a machine's exit, labeled proved or not proved, or of the exit that the key states.

### Colors

Each color is a claim's state in the diagram's view.

- Green is accepted.
- Gray is not accepted.
- Gray with a dashed border is set aside.
- Yellow, labeled "contested", is contested: one trusted key signed exit 0 on the claim, and another signed exit 1.
- Red with a thick border, labeled "in a contradiction", is in a contradiction.

A diagram that shows a view of a store is drawn from a store that the page's own commands make. A diagram of a process or of the parts of Praxis is drawn by hand in the same notation.
