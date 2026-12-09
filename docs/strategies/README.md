# Strategies

A strategy is a pattern of Praxis's writes and reads that finds something a single claim does not: where a new claim joins the store, what a document contradicts, which claims cannot all hold together. Praxis holds no strategy. Its five actions, its machines, and its readings are the rules every strategy is written in, as a Redux store's actions and reducers are the rules its patterns are written in, and each strategy below is a recipe an agent follows, most simply as [a skill](writing-a-skill.md).

```mermaid
flowchart BT
  core["Praxis: claim, revise, assign, withdraw, sign; machines; accepted, contested, contradiction"]
  J["Setting a claim against the store"]
  I["Ingesting a document"]
  S["The search for a NOT of three or more"]
  T["Two machines on one claim"]
  W["A what-if"]
  core --> J
  core --> W
  core --> T
  J --> I
  W --> I
  I --> S
  T --> S
```

Each arrow points from what a strategy is built on to the strategy.

| Strategy | Finds | Built on |
|---|---|---|
| [Setting a claim against the store](joining.md) | What a new claim gives, what gives it, and what it cannot stand with | Three claims a pair, each proved by a machine |
| [Ingesting a document](ingest.md) | A document's contradictions, with itself and with the store, without taking the document as true | A what-if, two checks of the propositions against the document, and setting each proposition against the store |
| [The search](search.md) | Claims that cannot all hold though every two of them can | A NOT over many claims under a key kept for the search, halved to the smallest |
| [Two machines on one claim](two-machines.md) | Where two machines disagree, and how often | `contested` |
| [A what-if](../07-what-if.md) | What a claim or a revision would lead to, without accepting it | The what-if machine, trusted in a tag of its own |
| [A changed machine](../05-machines.md#a-changed-machine) | What a new version of a machine proves that the earlier did not | A machine's revision, and the diff of two tags |
| [Writing a machine](writing-a-machine.md) | A machine of your own: a program, a model, a check of a source | The context, the trace, and the exit |
| [Writing a strategy as a skill](writing-a-skill.md) | A strategy that a model's session follows | A `SKILL.md` |
