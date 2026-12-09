# Ingesting a document

A document describes a world outside itself, so reading the document proves only that the document states a proposition, and never the proposition itself. To ingest a document, an agent writes the document's bytes as one claim, which states that what the document says is so, and writes each proposition that the document states as a claim of its own. The agent then checks the propositions against the document both ways and sets each proposition against the claims that the store holds. The document's own claim reads not accepted until a machine that the reader trusts proves it, so the agent reads the document under a what-if. A tag is a named set of the machines and the keys that an agent trusts. The tag `what-if` trusts the what-if machine, which proves every claim it runs on, the document's claim among them. The document's contradictions, with itself and with the store, appear in `what-if`, and a tag that leaves the what-if machine out, such as the person's own, shows none of them.

```mermaid
flowchart BT
  accTitle: The claims that ingesting a document writes
  D["the document's bytes: one claim, accepted in the tag what-if"]
  K1(["{document} ⇒ proposition 1"])
  K2(["{document} ⇒ proposition 2"])
  P1["proposition 1"]
  P2["proposition 2"]
  B(["{every proposition} ⇒ the document"])
  C["a claim the store holds"]
  N{{"NOT {proposition 2, the claim}"}}
  D --> K1 --> P1
  D --> K2 --> P2
  P1 --> B
  P2 --> B
  B --> D
  P2 --> N
  C --> N
```

Rectangles are claims with a statement, rounded boxes are claims with premises, and the hexagon is a NOT; each arrow runs from a premise to the claim that names it, and from a claim with premises to its conclusion. The diagram is drawn by hand.

SPEC's section on [a source of prose](../SPEC.md#a-source-of-prose) states the design: "A source describes a world outside itself, so reading the source proves only that the source states a proposition, and never the proposition."

## The claims it writes

| Claim | States | A machine does not prove it when |
|---|---|---|
| The document's bytes | What the document says is so | In every tag that leaves out the what-if machine, since the what-if machine is the one machine assigned to the document; the what-if machine proves the document in the tag `what-if` |
| A proposition | One thing the document states, standing alone | Always, since no machine is assigned to a proposition; a proposition is accepted where it follows from accepted claims, such as the document under a what-if, or where a machine that an agent assigns proves it |
| `{document} ⇒ proposition`, one for each | The document states the proposition | The proposition is not one that the document states |
| `{every proposition} ⇒ document` | The propositions state all that the document states | The propositions leave something out, and the machine's trace names what |
| Three claims for each pair of a proposition and a claim of the store | [Where the proposition joins the store](08-joining.md) | The two share nothing |

The document's claim has the SHA-256 of the document's bytes as its id, so `git show <commit>:<path> | shasum -a 256` prints the id of a file's claim at any commit. An agent writes a later version as a revision of the earlier bytes. The write of the revision builds each `{document} ⇒ proposition` again with the later version, and a proposition that the later version drops stops following.

## Running it on the sample

The repository's [`sample/`](../sample) holds a deploy policy with three contradictions planted, and the seven propositions that a session proposed for the policy. Write every claim of the table into an empty store with `make -C sample ingest`, then run the machines and read the contradictions:

```sh
make -C sample ingest STORE=/tmp/policy TAG=policy
praxis work --store /tmp/policy --tag policy
praxis query --store /tmp/policy --tag policy contradiction
```

The make target `ingest` adds the what-if machine, `entails`, and `solver` to the tag `policy`, so the tag `policy` reads the document as accepted and is a what-if for this store. `praxis work` makes about a hundred runs, and each run of `entails` or `solver` asks Claude Haiku and takes about five seconds. The machines prove each check of a proposition against the document and the conflict of the weekday rule with the Saturday deploy:

| Claim | What the machines found on these propositions |
|---|---|
| Each `{document} ⇒ proposition` | Proved: the document states each proposition |
| `{every proposition} ⇒ document` | Not proved: the trace names the two reasons the propositions leave out, "since speed matters most when something is broken" and "to fix a billing bug" |
| The NOT of the weekday rule and the Saturday deploy | Proved by both machines, so both claims are in a contradiction |
| Every other pair's NOT | Not proved |

The rule that every deploy needs two approvals, the rule that a rollback is a deploy, and the rule that a rollback needs no approval cannot all hold, though every two of them can, so only a NOT of the three states their conflict. [The search](16-search.md) finds that NOT. The make target `ingest` leaves the search out, because each check of the search depends on the result of the check before it; a session with the skill `ingest` runs the search.

## Running it with Claude Code

In a Claude Code session with the plugin, type a request to ingest the file. The skill `ingest` follows the same steps, and the session proposes the propositions. The request of [A first session](01-first-session.md) is one such request:

```text
Use praxis to ingest notes.md and show me its contradictions.
```
