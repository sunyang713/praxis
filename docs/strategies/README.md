# Strategies

A strategy is a pattern of Praxis's writes and reads that answers a question about many claims at once: where a new claim joins the store, where a document contradicts itself or the store, and which claims cannot all hold together. An agent, whoever holds a key and signs actions with it, carries out each strategy. Praxis supplies the rules that every strategy is written in: the five actions of a store's log, the machines that prove claims or do not, and the readings, as a Redux store's actions and reducers are the rules that Redux's patterns are written in. Each strategy on this page is a recipe that an agent follows, and [a skill](writing-a-skill.md) is one way to write a recipe down.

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
| [Setting a claim against the store](joining.md) | What a new claim gives, what gives the new claim, and what the new claim cannot stand with | Three claims for each pair, each assigned to a machine |
| [Ingesting a document](ingest.md) | A document's contradictions, with itself and with the store, while the document stays not accepted in the reader's own tag | A what-if, two checks of the propositions against the document, and each proposition set against the store |
| [The search](search.md) | Claims that cannot all hold though every two of them can | A NOT over many claims under a key kept for the search, halved to a NOT from which no claim can be left out |
| [Two machines on one claim](two-machines.md) | Where two machines disagree, and how often | `contested` |
| [A what-if](../07-what-if.md) | What a claim or a revision would lead to, without accepting it | The what-if machine, trusted in a tag of its own |
| [A changed machine](../05-machines.md#a-changed-machine) | What a new version of a machine proves that the earlier version did not | A machine's revision, and the diff of two tags |
| [Writing a machine](writing-a-machine.md) | A machine of your own: a program, a model, a check of a source | The context, the trace, and the exit |
| [Writing a strategy as a skill](writing-a-skill.md) | A strategy that a model's session follows | A `SKILL.md` |
