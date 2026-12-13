# Writing a strategy

A strategy decides what an agent writes in one of [the four loops](13-four-loops.md): which claims, which revisions, which assignments, and which work. A strategy takes one of two forms. SPEC says "A strategy that needs no model is a program that reads with `query` and writes its loop's action", and a strategy that needs a model, such as dividing a claim into premises, is a skill: a file of steps, `SKILL.md`, that a model's session loads when a task fits the skill's description. Either form writes the same actions as any agent, each an entry of a store's log signed by a key, and a wrong step leaves a claim not accepted, because a claim is accepted in an agent's view only by a machine's proof under a key that the agent trusts, or because it is derived.

| Form | Reads with | Writes with | Examples |
|---|---|---|---|
| A program | `praxis query` | `praxis claim`, `praxis revise`, `praxis assign`, `praxis withdraw` | `level`, `propagate-claim`, `propagate-revise` |
| A skill | The MCP server's `query`, or `praxis query` | The MCP server's `mutate`, or the commands | The plugin's `write`, `ingest`, `what-if`, and `revise` |

## A strategy as a program

A program reads the store, computes what its loop wants, and writes what the store lacks. Writing a claim that the store already contains returns the claim's id and adds nothing, so a program for claiming can write every claim that it wants each time it runs. `level`, `propagate-claim`, and `propagate-revise` are such programs, and each passes its `--store`, `--key`, and `--view` to each command that it runs; [The command line](21-command-line.md#the-strategy-programs) lists their options and the query that each reads.

## What a skill contains

A skill is a folder with one file, `SKILL.md`. The file opens with two fields between `---` lines, `name` and `description`. A session loads the skill when the session's task fits the description. The body lists the steps, each a command of [the command line](21-command-line.md) or a call of the MCP server's `query` or `mutate`. A skill that pairs a person's decision with the store's claims has three steps:

```markdown
---
name: check-a-decision
description: Pair a decision the person states with the claims in the store. Use when the person decides something.
---

# Checking a decision

1. Write the decision: `praxis claim "<the decision, standing alone>"`.
2. Pair it with the store's claims, as the skill `ingest` pairs a proposition.
3. Run `praxis work`, and report each NOT that a machine proved, with its claims.
```

## What a skill may do

A skill's steps are an agent's writing and reading. SPEC bounds an agent's writing: "its writing accepts nothing: a claim it writes is accepted only when a machine assigned to it proves it."

A session that uses a skill may do four things:

- write claims, revisions, and assignments;
- choose which machine to assign to which claim;
- run `praxis work` on the claims a query selects;
- keep a key of its own for actions that count only in some named views, as a [what-if](17-what-if.md#a-what-if-on-a-revision) and [the search](16-search.md) do.

The session never accepts a claim, since a claim is accepted only when a trusted machine proves it under a trusted key. It never reports a claim as accepted where no view shows it accepted, never edits a store's files or a named view's file, and never signs with the person's key an action that should count only in those named views.

## Where a skill goes

| Where | Loaded by |
|---|---|
| A plugin's `skills/` folder, such as this repository's [`plugin/skills/`](../plugin/skills) | Every session with the plugin installed |
| `~/.claude/skills/<name>/` | Every Claude Code session of one person |
| `.claude/skills/<name>/` in a repository | Claude Code sessions in that repository |

## The plugin's skills

| Skill | Its steps | Its writes | Its reads |
|---|---|---|---|
| `write` | The loop of claiming: work backward from the person's claim to premises a machine can prove | Claims, claims with premises, assignments | `(match …)`, what implies a claim |
| `ingest` | [Ingest a document](09-ingest.md), [pair each proposition with the store](14-joining.md), and [search](16-search.md) | The document's bytes, its propositions, three claims a pair, the search's NOTs | `contradiction`, `contested`, `praxis diff --with what-if` |
| `work` | Trust the starter machines and run them | The `sign` of each run | The claims assigned to the person's machine |
| `what-if` | [Read a claim under a what-if](17-what-if.md) in a named view of its own | An assignment of the what-if machine | `praxis diff --with what-if` |
| `revise` | Write a revision, so that the claims that name the earlier claim are proved again | A revision | `praxis diff` |
| `read` | Answer from the store | None | Any query |
