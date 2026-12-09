# Ingesting a document

A document describes a world outside itself, so a store never takes it as true. Ingesting it writes its bytes as one claim, which states that what the document says is so, writes the propositions it states as claims of their own, checks them against the document both ways, and sets each proposition against the claims the store holds. A what-if then reads the document as accepted, so its contradictions, with itself and with the store, come up in the tag `what-if` and in no tag the person relies on.

```mermaid
flowchart BT
  D["the document's bytes: one claim, supposed in the tag what-if"]
  P1["proposition 1"]
  P2["proposition 2"]
  B(["{every proposition} ⇒ the document"])
  C["a claim the store holds"]
  N(["NOT {proposition 2, the claim}"])
  D -->|"{document} ⇒ proposition"| P1
  D -->|"{document} ⇒ proposition"| P2
  P1 --> B
  P2 --> B
  B --> D
  P2 --> N
  C --> N
```

SPEC's section on [a source of prose](../../SPEC.md#a-source-of-prose) states the design: "A source describes a world outside itself, so reading the source proves only that the source states a proposition, and never the proposition."

## The claims it writes

| Claim | States | A machine does not prove it when |
|---|---|---|
| The document's bytes | What the document says is so | No machine the person relies on runs on it; the what-if machine proves it in the tag `what-if` |
| A proposition | One thing the document states, standing alone | It stays not accepted until a machine proves it on its own, or the document is accepted |
| `{document} ⇒ proposition`, one for each | The document states the proposition | The proposition is not one the document states |
| `{every proposition} ⇒ document` | The propositions state all that the document states | They leave something out, which the machine's trace names |
| Three claims for each pair of a proposition and a claim of the store | [Where the proposition joins the store](joining.md) | The two share nothing |

The document's claim is named by the SHA-256 of its bytes, so a file in a repository is named by `git show <commit>:<path> | shasum -a 256` at any commit. A later version is written as a revision of the earlier bytes, each `{document} ⇒ proposition` is built again with it, and a proposition the later version no longer states no longer follows.

## Running it on the sample

The repository's [`sample/`](../../sample) holds a deploy policy with three contradictions planted, and the seven propositions a session proposed for it. `make -C sample ingest` writes every claim of the table into an empty store, and two commands run the machines and read the contradictions:

```sh
make -C sample ingest STORE=/tmp/policy TAG=policy
praxis work --store /tmp/policy --tag policy
praxis query --store /tmp/policy --tag policy contradiction
```

The tag `policy` trusts the what-if machine, `entails`, and `solver`, so it reads the document as accepted, and is a what-if for this store. The run is about a hundred runs of Claude Haiku, at about five seconds each:

| Claim | What the machines found on these propositions |
|---|---|
| Each `{document} ⇒ proposition` | Proved: the document states each proposition |
| `{every proposition} ⇒ document` | Not proved: the trace names the two reasons the propositions leave out, "since speed matters most when something is broken" and "to fix a billing bug" |
| The NOT of the weekday rule and the Saturday deploy | Proved by both machines, so both claims are in a contradiction |
| Every other pair's NOT | Not proved |

The rule that every deploy needs two approvals, the rule that a rollback is a deploy, and the rule that a rollback needs no approval cannot all hold, though every two of them can, so no pair's NOT finds them. The target writes no search, since each check of [the search](search.md) depends on the one before it, and a session with the skill `ingest` runs it.

## Running it with Claude Code

The plugin's skill `ingest` follows the same steps, and the session proposes the propositions:

```text
Use praxis to ingest notes.md and show me its contradictions.
```
