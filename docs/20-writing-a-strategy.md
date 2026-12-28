# Writing a strategy

A strategy is a program that decides which claims to write, in the loop of claiming of [the two loops](13-four-loops.md). A strategy takes one of two forms. A strategy that needs no model, such as `level`, is a program that reads with `praxis query` and writes with `praxis claim`. A strategy that needs a model, such as dividing a claim into premises, is a skill: a file of steps, `SKILL.md`, that a model's session loads when a task fits the skill's description. SPEC states why either form is safe to run: "The claims that a strategy writes are proposals. Each is signed with the strategy's key, and an agent that does not trust that key accepts each only on a proof. An error in a strategy can leave a useful claim unwritten and cannot make a claim accepted for such an agent."

| Form | Reads with | Writes with | Examples |
|---|---|---|---|
| A program | `praxis query` | `praxis claim` | `level`, and the `strategy.py` of the Sudoku, of the competing hypotheses, of the spreadsheet, and of the wardrobe |
| A skill | The tool `query` of `praxis mcp`, or `praxis query` | The tool `claim` of `praxis mcp`, or `praxis claim` | `praxis-write`, `praxis-ingest` |

## A strategy as a program

A program reads the store, computes the claims that it wants, and writes the claims that the store lacks. Writing a claim that the same key has written returns the claim's id and adds nothing, so a program can write every claim that it wants each time it runs. `level` is such a program: it passes its `--store` and `--view` to each command that it runs, and its `--key`, the name of the private key that signs each claim, to `praxis claim`; [The command line](21-command-line.md#the-strategy-program) lists its options and what it reads.

The strategy of [the Sudoku](28-sudoku.md), `examples/sudoku/strategy.py`, is such a program in Python, and it also starts the loop of work. Each turn runs `praxis query` to read the named view, `praxis claim` to write the claims of one deduction, and `praxis work` on the claims with premises that it wrote, and the next turn reads the view again, until the goal is accepted or the strategy is stuck. `praxis query` prints a statement's first line, so the script knows each statement by its line of English. The strategies of [the competing hypotheses](40-hypotheses.md), `examples/hypotheses/strategy.py`, and of [the spreadsheet](39-spreadsheet.md), `examples/spreadsheet/strategy.py`, need the whole text of each statement, and read it with `praxis context`. Each reads from `praxis query` what [the logic kit](36-logic-kit.md) computes: the first lists the statements that use the symbol `observed` with the query `(image (converse uses) "observed")`, and the second lists the statements in SMT-LIB with the query `(image (converse declares) (image declares *))` and the claims that have an `accept` with the query `(image (converse accept) (image accept *))`.

A program that prints the id of each claim it writes lets the agent make those claims goals, so that the loop of work runs on them, as `level` does, here with the key named `search`, a key that no named view trusts:

```sh
ids=$($PREFIX/libexec/praxis/level --key search 2) && if [ -n "$ids" ]; then praxis view goal $ids; fi
```

## A strategy brings its own solver

A strategy proposes and a machine proves, and how a strategy finds the claims that it proposes is its own business. The commands of `praxis` read and write the store: `praxis query` and `praxis context` read a view, `praxis claim` writes a claim, and `praxis work` runs the assigned machines. A strategy that needs a solver therefore brings one, for two reasons:

- The strategy's solver needs no trust. A machine proves each claim that the strategy writes, so an error of the strategy's solver leaves a claim unproved and makes no claim accepted.
- The choice of a solver belongs to the strategy. One strategy searches with z3 and another with a model, and the command line is the same for both.

The strategies of the competing hypotheses and of the spreadsheet bring z3 through `z3-solver`, z3's package for Python. Each script hands the SMT-LIB text of the statements to z3, reads a cell's value from z3's model or a refutation's premises from z3's unsat core, writes the claim, and leaves the proof to the machine `smt-decides`. The first line of each script runs the script through `uv` and names the package with one exact version, which `uv` installs for the run:

```python
#!/usr/bin/env -S uv run --no-project --with z3-solver==5.4.1.0
```

The folder of an example therefore stays the whole of the example, and a reader with `praxis` and `uv` installed runs the script as the example's file `claims` runs it.

## What a skill contains

A skill is a folder with one file, `SKILL.md`. The file opens with two fields between `---` lines, `name` and `description`. A session loads the skill when the session's task fits the description. The body lists the steps, each a command of [the command line](21-command-line.md) or a call of that command's tool, which `praxis mcp` offers for a command of the top level and `praxis view mcp` for a command under `praxis view`. A skill that pairs a person's decision with the store's claims has four steps:

```markdown
---
name: check-a-decision
description: Pair a decision the person states with the claims in the store. Use when the person decides something.
---

# Checking a decision

1. Write the decision: `praxis claim --key me "<the decision, standing alone>"`.
2. Pair it with the store's claims, as the skill `praxis-ingest` pairs a proposition.
3. Make each claim that step 2 wrote a goal: `praxis view goal <claim>...`.
4. Run `praxis work`, and report each NOT that a machine proved, with its claims.
```

## What a skill may do

A skill's steps are an agent's writing and reading, and SPEC divides a person's named view between the person and a model's session: "A model's session may change the goals and the assigned machines on its own", and the keys trusted and the claims set aside "change in a person's named view only with the person's consent."

A session that uses a skill may do five things:

- write claims;
- change the goals and the assigned machines of its named view;
- run machines on claims, with the tool `work` of `praxis mcp` or with `praxis work`;
- ask the person, through the tools `trust` and `aside` of `praxis view mcp`, to change what a named view trusts or sets aside;
- keep a key of its own for claims that are to be accepted only on a proof, as [the search](16-search.md#the-searchs-key) does, or for `sign` actions that count only in some named views, as [a what-if](17-what-if.md) does.

The session never accepts a claim, never reports a claim as accepted where no view shows it accepted, never edits a store's files or a named view's file, and never signs with the person's key a `sign` that is to count only in those named views.

## Where a skill goes

| Where | Loaded by |
|---|---|
| `~/.claude/skills/<name>/` | Every Claude Code session of one person |
| `~/.agents/skills/<name>/` | Every Codex session of one person |
| `.claude/skills/<name>/` in a repository | Claude Code sessions in that repository |

Praxis's own five skills are in this repository's [`skills/`](../skills). An install copies them to `$PREFIX/share/praxis/skills/`, and [Claude Code and Codex](10-agents.md#the-skills) lists the command that installs them for a session.

## Praxis's skills

| Skill | Its steps | Its writes | Its reads |
|---|---|---|---|
| `praxis-write` | The loop of claiming: work backward from the person's claim to premises a machine can prove, and correct a claim | Claims, claims with premises, goals | `(match …)`, what implies a claim, `work-left` |
| `praxis-ingest` | [Ingest a document](09-ingest.md), [pair each proposition with the store](14-joining.md), and [search](16-search.md) | The document's bytes, its propositions, three claims a pair, the search's NOTs, goals in `what-if` | `contradiction`, `contested`, `praxis diff --with what-if` |
| `praxis-work` | Add the starter machines, ask the person to trust their keys, assign them, and run the work | The `sign` of each run | `work-left`, the claims that wait for the person |
| `praxis-what-if` | [Read a claim under a what-if](17-what-if.md) in a named view of its own | The what-if key's `sign`, goals in `what-if` | `praxis diff --with what-if` |
| `praxis-read` | Answer from the store | None | Any query |
