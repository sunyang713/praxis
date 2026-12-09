# Writing a strategy as a skill

A strategy is a pattern of Praxis's writes and reads, and a skill is the simplest way to ship one: a file of steps that a model's session loads when a task fits the skill's description. Praxis holds no strategy, so a strategy changes nothing in what a store means, and a wrong step in one leaves claims not accepted, never a false accept.

```mermaid
flowchart LR
  K["a skill: SKILL.md"]
  S["a model's session"]
  W["writes: claim, revise, assign"]
  P["praxis work: machines run, exits signed"]
  R["reads: query, diff"]
  K -->|loaded by its description| S
  S --> W
  S --> P
  S --> R
  W --> P
  P --> R
```

## What a skill holds

A skill is a folder with one file, `SKILL.md`. The file opens with two fields between `---` lines, `name` and `description`, and the description says when a session reaches for the skill. The body gives the steps, each a command of [the command line](../04-command-line.md) or a call of the MCP server's `query` or `mutate`.

```markdown
---
name: check-a-decision
description: Set a decision the person states against what the store holds. Use when the person decides something.
---

# Checking a decision

1. Write the decision: `praxis claim "<the decision, standing alone>"`.
2. Set it against the store, as the skill `ingest` sets a proposition.
3. Run `praxis work`, and report each NOT that a machine proved, with its claims.
```

## What a strategy may do

A strategy is an agent's writing and reading, which SPEC bounds: "its writing accepts nothing: a claim it writes is accepted only when a machine assigned to it proves it."

| A strategy may | A strategy does not |
|---|---|
| Write claims, revisions, and assignments | Accept a claim: only a machine's proof under a trusted key does |
| Choose which machine to assign to which claim | Report a claim as accepted that a reading does not show accepted |
| Run `praxis work` on the claims a query selects | Edit a store's files or a tag's file |
| Keep a key of its own for actions that only some tags count, as a [what-if](../07-what-if.md#supposing-a-revision) and [the search](search.md) do | Sign with the person's key what only those tags should count |

## Where a skill goes

| Where | Loaded by |
|---|---|
| A plugin's `skills/` folder, such as this repository's [`plugin/skills/`](../../plugin/skills) | Every session with the plugin installed |
| `~/.claude/skills/<name>/` | Every Claude Code session of one person |
| `.claude/skills/<name>/` in a repository | Claude Code sessions in that repository |

## The plugin's skills as strategies

| Skill | The strategy | Its writes | Its reads |
|---|---|---|---|
| `write` | The loop of writing: work backward from the person's claim to premises a machine can prove | Claims, claims with premises, assignments | `(match …)`, what gives a claim |
| `ingest` | [Ingest a document](ingest.md), [set each proposition against the store](joining.md), and [search](search.md) | The document's bytes, its propositions, three claims a pair, the search's NOTs | `contradiction`, `contested`, `praxis diff --with what-if` |
| `work` | Trust the starter machines and run them | None | What waits for the person |
| `what-if` | [Suppose a claim](../07-what-if.md) in a tag of its own | An assignment of the what-if machine | `praxis diff --with what-if` |
| `revise` | Record a change, so the claims built on it are proved again | A revision | `praxis diff` |
| `read` | Answer from the store | None | Any query |
