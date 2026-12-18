# Ingesting a document

A document describes a world outside itself, so reading the document proves only that the document states a proposition, and never the proposition itself. To ingest a document, an agent writes the document's bytes as one claim, which states that what the document says is so, and writes each proposition that the document states as a claim of its own. The agent then checks the propositions against the document both ways and pairs each proposition with the claims in the store. The document's own claim is not accepted until a machine that the agent trusts proves it, so the agent reads the document under a what-if. A named view is a file outside the store that names an agent's choices: the machines and the keys that it trusts, the claims that it sets aside, its goals, and its machine order. The named view `what-if` trusts the what-if machine, which proves every claim it runs on, and the agent runs that machine on the document's claim. The document's contradictions, with itself and with the store, appear in `what-if`, and a named view that does not trust the what-if machine, such as the person's own, shows none of them.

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

## The claims it writes

| Claim | States | It is not accepted when |
|---|---|---|
| The document's bytes | What the document says is so | The named view does not trust the what-if machine, which the agent runs on the document |
| A proposition | One thing the document states, standing alone | It is not derived from accepted claims, such as the document under a what-if, and no machine that the named view trusts proves it |
| `{document} ⇒ proposition`, one for each | The document states the proposition | The document does not state the proposition |
| `{every proposition} ⇒ document` | The propositions state all that the document states | The propositions leave something out, and the machine's trace lists what |
| Three claims for each pair of a proposition and a claim of the store | [Where the proposition joins the store](14-joining.md) | No machine proves any of the three |

The document's claim has the SHA-256 of the document's bytes as its id, so `git show <commit>:<path> | shasum -a 256` prints the id of a file's claim at any commit. A later version of the document is another claim, and the store records no order between the two versions. The agent ingests the later version as it ingested the first. Each proposition that the later version still states is the same claim, since the same bytes are the same claim, and the agent writes the claim that the later version states it. A proposition that the later version drops gets no such claim, so the agent takes it out of the goals. To stop reading the earlier version as accepted in `what-if`, the agent sets the earlier version's claim aside there, with the person's consent.

## Running it on the sample

The repository's [`sample/`](../sample) contains a deploy policy, [`deploy-policy.md`](../sample/deploy-policy.md), and the seven propositions that a session proposed for it, one to a line of [`deploy-policy.txt`](../sample/deploy-policy.txt). Write the claims of the table into an empty store with `make -C sample ingest`, make the propositions goals, then run the machines and read the contradictions:

```sh
make -C sample ingest STORE=/tmp/policy VIEW=policy
praxis goal --store /tmp/policy --view policy px-2 px-3 px-4 px-5 px-6 px-7 px-8
praxis work --store /tmp/policy --view policy
praxis query --store /tmp/policy --view policy contradiction
```

The make target `ingest` writes the document as px-1 and the seven propositions as px-2 to px-8. It writes the claim `{document} ⇒ proposition` for each proposition, the claim `{every proposition} ⇒ document`, and, for each pair of propositions, the claim that each implies the other and the pair's NOT. It runs the what-if machine on px-1, trusts the what-if machine, `entails`, and `solver` in the named view `policy`, so the document is accepted in `policy`, which is a what-if for this store. It sets the machine order of `policy` to `solver` and then `entails`, and makes each pair's NOT a goal.

A goal that is a NOT needs no other claim, so the `praxis goal` line makes the propositions goals as well. The goals then need every claim that concludes a proposition, the document, and the claim that concludes the document. `solver` exits 77 only on a statement, so it is the machine of each of the 71 claims with premises, and `praxis work` makes one run of `solver` on each. For each of the seven propositions, which are statements, `praxis work` prints `no machine of the order checks a claim of this form`, and a proposition becomes accepted when `solver` proves the claim that the document states it.

The checks of the sample have these answers by what the files state:

- Each `{document} ⇒ proposition` holds: the document states each proposition.
- `{every proposition} ⇒ document` does not hold, because the propositions leave out two reasons that the document gives, "since speed matters most when something is broken" and "to fix a billing bug".
- The NOT of px-5, "At Acme, deploys to production run only on weekdays", and px-6, "Acme's payments service was deployed to production on Saturday, 5 December 2026", holds, since 5 December 2026 is a Saturday. Once a machine proves that NOT and the two propositions are accepted, `praxis query contradiction` lists px-5 and px-6.

A machine that asks a model can answer otherwise, and each run's trace states the machine's reasons. To check a claim a second way, run `entails` on it by name with `praxis run`, as [Two machines on one claim](19-two-machines.md) describes.

The rule that every deploy needs two approvals, the rule that a rollback is a deploy, and the rule that a rollback needs no approval, px-2, px-3, and px-4, cannot all be true, though every two of them can, so only a NOT of the three states their conflict. [The search](16-search.md) finds that NOT. The make target `ingest` does not run the search, because each check of the search depends on the result of the check before it; a session with the skill `praxis-ingest` runs the search.

## Running it with Claude Code

In a Claude Code session with Praxis's skills and plugin, type a request to ingest the file. The skill `praxis-ingest` takes the same steps, and the session proposes the propositions. The request of [A first session](01-first-session.md) is one such request:

```text
Use praxis to ingest notes.md and show me its contradictions.
```

The session ends with a short report: each contradiction with its claims by number and words and the machines that proved it, each contested NOT with each machine's reason, and the address of the document's page in `praxis wui`, which shows the document beside its propositions, whether a machine proved that the document states each one, and the accepted NOTs that name each proposition as a premise. [The web interface](23-web-interface.md#sources) describes the page.
