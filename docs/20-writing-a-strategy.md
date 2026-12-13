# Writing a strategy

A skill is a file of steps, `SKILL.md`, which a model's session loads when a task fits the skill's description. The steps are Praxis's writes and reads: a fundamental such as [where a new claim joins](14-joining.md), a guide such as [ingesting a document](09-ingest.md), or a strategy such as [the search](16-search.md). A session that uses a skill writes the same actions as any agent, each an entry of a store's log signed by a key, so the store's actions mean the same whatever skill the session used. A wrong step leaves a claim not accepted, because a claim is accepted in an agent's view only by a machine's proof under a key that the agent trusts, or because it is derived.

```mermaid
flowchart LR
  accTitle: A skill, the session that loads it, and the session's writes and reads
  K[/"a skill: SKILL.md"/]
  S(("a model's session"))
  W[/"writes: claim, revise, assign"/]
  P[/"praxis work: machines run, exits signed"/]
  R[/"reads: query, diff"/]
  K -->|loaded by its description| S
  S -->|makes| W
  S -->|runs| P
  S -->|makes| R
  W -->|creates work for| P
  P -->|changes what is read by| R
```

The circle is the agent, a model's session; the parallelograms are the skill's file and the session's writes, work, and reads, and each arrow names its relation. The diagram is drawn by hand.

## What a skill contains

A skill is a folder with one file, `SKILL.md`. The file opens with two fields between `---` lines, `name` and `description`. A session loads the skill when the session's task fits the description. The body gives the steps, each a command of [the command line](21-command-line.md) or a call of the MCP server's `query` or `mutate`. A skill that pairs a person's decision with the store's claims has three steps:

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
| `write` | The loop of claiming: work backward from the person's claim to premises a machine can prove | Claims, claims with premises, assignments | `(match …)`, what gives a claim |
| `ingest` | [Ingest a document](09-ingest.md), [pair each proposition with the store](14-joining.md), and [search](16-search.md) | The document's bytes, its propositions, three claims a pair, the search's NOTs | `contradiction`, `contested`, `praxis diff --with what-if` |
| `work` | Trust the starter machines and run them | The `sign` of each run | The claims assigned to the person's machine |
| `what-if` | [Read a claim under a what-if](17-what-if.md) in a named view of its own | An assignment of the what-if machine | `praxis diff --with what-if` |
| `revise` | Write a revision, so that the claims that name the earlier claim are proved again | A revision | `praxis diff` |
| `read` | Answer from the store | None | Any query |
