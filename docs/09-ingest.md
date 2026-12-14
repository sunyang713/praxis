# Ingesting a document

A document describes a world outside itself, so reading the document proves only that the document states a proposition, and never the proposition itself. To ingest a document, an agent writes the document's bytes as one claim, which states that what the document says is so, and writes each proposition that the document states as a claim of its own. The agent then checks the propositions against the document both ways and pairs each proposition with the claims in the store. The document's own claim is not accepted until a machine that the agent trusts proves it, so the agent reads the document under a what-if. A named view is a name for a set of machines and keys that an agent trusts. The named view `what-if` trusts the what-if machine, which proves every claim it runs on, the document's claim among them. The document's contradictions, with itself and with the store, appear in `what-if`, and a named view that does not trust the what-if machine, such as the person's own, shows none of them.

```mermaid
flowchart BT
  accTitle: The claims that ingesting a document writes
  D["the document's bytes: one claim, accepted in the named view what-if"]
  K1(["{document} ⇒ proposition 1"])
  K2(["{document} ⇒ proposition 2"])
  P1["proposition 1"]
  P2["proposition 2"]
  B(["{every proposition} ⇒ the document"])
  C["a claim in the store"]
  N{{"NOT {proposition 2, the claim}"}}
  D --> K1 --> P1
  D --> K2 --> P2
  P1 --> B
  P2 --> B
  B --> D
  P2 --> N
  C --> N
```

Rectangles are claims with a statement, rounded boxes are claims with premises, and the hexagon is a NOT; each arrow points from a premise to the claim that names it, and from a claim with premises to its conclusion. The diagram is drawn by hand.

SPEC's section on [a source of prose](../SPEC.md#a-source-of-prose) states the design: "A source describes a world outside itself, so reading the source proves only that the source states a proposition, and never the proposition."

## The claims it writes

| Claim | States | It is not accepted when |
|---|---|---|
| The document's bytes | What the document says is so | The agent does not trust the what-if machine, the one machine assigned to the document |
| A proposition | One thing the document states, standing alone | It is not derived from accepted claims, such as the document under a what-if, and no machine that an agent assigns to it proves it |
| `{document} ⇒ proposition`, one for each | The document states the proposition | The document does not state the proposition |
| `{every proposition} ⇒ document` | The propositions state all that the document states | The propositions leave something out, and the machine's trace lists what |
| Three claims for each pair of a proposition and a claim of the store | [Where the proposition joins the store](14-joining.md) | No machine proves any of the three |

The document's claim has the SHA-256 of the document's bytes as its id, so `git show <commit>:<path> | shasum -a 256` prints the id of a file's claim at any commit. An agent writes a later version as a revision of the earlier bytes. The revision propagates: propagation, a strategy that the programs [`propagate-claim` and `propagate-revise`](21-command-line.md#propagate-claim-and-propagate-revise) run, writes the propagated revision of each `{document} ⇒ proposition`, with the later version as its premise, and a proposition that the later version drops stops being derived. It also writes the propagated revision of `{every proposition} ⇒ document`, with the later version as its conclusion; where the later version states more than the propositions do, a machine does not prove that claim, and the agent writes the propositions that the later version adds and a claim that all of its propositions imply the later version.

## Running it on the sample

The repository's [`sample/`](../sample) contains a deploy policy with three contradictions planted, and the seven propositions that a session proposed for the policy. Write every claim of the table into an empty store with `make -C sample ingest`, then run the machines and read the contradictions:

```sh
make -C sample ingest STORE=/tmp/policy VIEW=policy
praxis work --store /tmp/policy --view policy
praxis query --store /tmp/policy --view policy contradiction
```

The make target `ingest` adds the what-if machine, `entails`, and `solver` to the named view `policy`, so the document is accepted in `policy`, which is a what-if for this store. `praxis work` makes about a hundred runs, and each run of `entails` or `solver` asks Claude Haiku and takes about five seconds. The machines prove each check of a proposition against the document and the conflict of the weekday rule with the Saturday deploy:

- Each `{document} ⇒ proposition` is proved: the document states each proposition.
- `{every proposition} ⇒ document` is not proved, and the trace lists the two reasons that the propositions leave out, "since speed matters most when something is broken" and "to fix a billing bug".
- The NOT of the weekday rule and the Saturday deploy is proved by both machines, so both claims are in a contradiction.
- Every other pair's NOT is not proved.

The rule that every deploy needs two approvals, the rule that a rollback is a deploy, and the rule that a rollback needs no approval cannot all be true, though every two of them can, so only a NOT of the three states their conflict. [The search](16-search.md) finds that NOT. The make target `ingest` does not run the search, because each check of the search depends on the result of the check before it; a session with the skill `praxis-ingest` runs the search.

## Running it with Claude Code

In a Claude Code session with Praxis's skills and plugin, type a request to ingest the file. The skill `praxis-ingest` takes the same steps, and the session proposes the propositions. The request of [A first session](01-first-session.md) is one such request:

```text
Use praxis to ingest notes.md and show me its contradictions.
```

The session ends with a short report: each contradiction with its claims by number and words and the machines that proved it, each contested NOT with each machine's reason, and the address of the document's page in `praxis wui`, which shows the document beside its propositions, whether a machine proved that the document states each one, and the accepted NOTs that name each proposition as a premise. [The web interface](23-web-interface.md#sources) describes the page.
