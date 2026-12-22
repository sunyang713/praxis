# Case studies

Work in code and work outside code take one structure in Praxis: claims, their premises, NOTs, and the keys that an agent trusts. Each case on this page uses only the terms that [SPEC](../SPEC.md#terms) defines.

## Incompatibilities known ahead of time

An agent that knows ahead of time which claims cannot all be true writes a NOT of those claims, a claim with premises and no conclusion, which states that its premises are not all true. A NOT with an `accept` is accepted whether or not its premises are, so the NOT's machine can prove it before any premise is accepted, and the contradiction appears when the last premise is accepted.

| Field | NOT | Its machine | The contradiction appears when |
|---|---|---|---|
| Law | {the firm represents A, the firm represents B}, A suing B | The conflict-of-interest check | "The firm represents B" is accepted |
| Medicine | {the patient takes warfarin, the patient takes high-dose aspirin} | The pharmacy's interaction table | The second prescription is accepted |
| Accounting | {Bob requested payment P, Bob approved payment P} | The separation-of-duties rule | Bob's approval is accepted |
| Calendars | {Alice is in New York at 3pm, Alice is in London at 3pm} | A calendar | The second booking is accepted |
| Capacity | {capacity is 10,000, peak load is 60,000, the fleet serves peak load} | A calculator | All three are accepted |

## A what-if in a hospital

A doctor asks what would be derived if the hospital prescribed high-dose aspirin to a patient who takes warfarin. The hospital's store contains the NOT {the patient takes warfarin, the patient takes high-dose aspirin}, which the pharmacy's interaction table has proved.

| Step | In the named view that trusts the what-if key | Accepted there | Contradictions |
|---|---|---|---|
| 0 | The pharmacist's `sign` of exit 0 on "the patient takes warfarin" counts, and so does the interaction table's on the NOT | Warfarin, the NOT | Nothing |
| 1 | The what-if key signs exit 0 on "the patient takes high-dose aspirin" | Warfarin, the NOT, aspirin | A contradiction: every premise of the NOT is accepted |

The named view that the hospital relies on does not trust the what-if key, a key kept for a what-if. In that named view, "the patient takes high-dose aspirin" is not accepted, so the contradiction appears in the what-if alone, and the patient's prescriptions stay as they were.

## Approvals

An approval is a claim, and a person approves by signing exit 0 on the claim with the person's own key. Separation of duties and dual control therefore take the form of claims and keys, with no gate:

- Separation of duties, in which one person requests and another approves, is the NOT {Bob requested P, Bob approved P}.
- Dual control, in which two people both approve, is the claim {Ana approved P, Bob approved P} ⇒ "P is approved", whose premises each person signs with the person's own key. "P is approved" is derived only when both premises are accepted.
- One approval serves every agent: a person's `sign` of exit 0 counts in the view of every agent that trusts the person's key.

## Shipping code

Shipping code is work on one claim. "On 5 December 2026, release 8 runs commit A in production" is one claim, which one deployer's machine, another deployer's machine, and a health check each run on, and an agent trusts the keys of the three machines, each of which signs the exits of its own machine's runs. Each deployer deploys the release outside the store, and each machine only checks: it reads the hosts and changes nothing.

| Machine | Does | Signed by |
|---|---|---|
| The first deployer's machine | Reads whether the first deployer's hosts run commit A as release 8, and proves the claim or does not | The key of the first deployer's machine |
| The second deployer's machine | Reads whether the second deployer's hosts run commit A as release 8, and proves the claim or does not | The key of the second deployer's machine |
| A health check | Reads whether release 8 answers its requests, and proves the claim or does not | The key of the health check |

When a deployer proves the claim and the health check does not prove it, the claim is contested: one machine with a trusted key proved it and another did not. An agent finds the broken release in the two `sign` actions, and no state of its own records it.

```mermaid
flowchart LR
  accTitle: Release 8 runs commit A, contested across three machines
  A["Release 8 runs commit A<br/>contested"]:::contested
  first[["the first deployer's machine"]]
  second[["the second deployer's machine"]]
  health[["a health check"]]
  A ---|proved| first
  A ---|proved| second
  A ---|not proved| health
  classDef contested fill:#fff3cd,stroke:#b58900,color:#000
```

The one claim has a `sign` from each of three machines, and each line is a `sign` that counts, labeled proved or not proved. Yellow, labeled "contested", is a claim that one trusted machine proved and another did not, in the view of an agent that trusts the keys of all three machines. The diagram is drawn by hand.

To go back to an earlier commit Z, write a new claim that names the release and the date exactly, such as "On 6 December 2026, release 9 runs commit Z in production". Writing an earlier claim again returns the earlier claim with its `sign` actions, and the store refuses a second `sign` of one key on one claim. A statement names each time and each version on which its truth depends, so its truth is the same at every later time.

## Sources

A claim about a source names the source's own number for one version, in a premise or in the claim's own statement, and the source's machine asks the source at that version. Where the source names a version by the hash of the version's bytes, as git names a commit, the premise is those bytes.

| Field | The claim in the graph | Its machine asks | The source's own number |
|---|---|---|---|
| Code | {commit A, as the bytes git hashes for it} ⇒ In the repository at `/path/to/praxis`, `run` takes a lease before it runs a machine | Git | The commit's hash |
| A wiki | {page 12's bytes at revision 7} ⇒ the on-call engineer is paged within five minutes | `entails`, which reads the page's bytes in the premise | The hash of the page's bytes |
| A conversation | {session S has reached message 14} ⇒ the person asked that the release wait | The transcript | The message |
| Metrology | The gauge read within tolerance at calibration 13 | The calibration record | The calibration |
| Nautical charts | The chart is corrected through notice 23 | The notices | The notice |
| Land title | Parcel 12 is held under instrument 8841 | The recorder's index | The recording |
| Manufacturing | Lot 7 meets its specification | The lot's test record | The lot |
| Service health | 99.99% of release 8's requests are OK and under 100ms | The metrics | The release |

The code at a commit is the thing that a claim about the code describes, so reading the code at the commit proves what the code does. A wiki page describes a world outside the page, so `entails` proves only that the page states the proposition. The proposition is derived only where the page's own claim is accepted: by a person's `sign`, when the person vouches for the page, or by the what-if key's `sign` in a what-if. [Ingesting a document](09-ingest.md) lists every claim that ingesting a page writes, and the skill `praxis-ingest` writes those claims.

## Named views

Two named views that differ only in the keys that they trust read the one set of claims differently. The keys that an agent trusts are an argument of the function `view`, as [SPEC's views](../SPEC.md#views) state, and a named view saves them with the agent's other choices:

- A load test that one agent counts and another does not: the second agent's named view does not trust the key of the load tester's machine.
- A deploy to two regions: two deployers, each with a machine and a key.
- A deploy in two waves: a deployer deploys each wave outside the store and runs its machine on the wave's claims with `praxis work <claim>...`, in a named view that assigns the machine, on the first wave's and later on the second's.
- A scanner that one agent trusts on some claims and not on one claim: a second scanner in that agent's named view, whose program leaves out that check and which has a key of its own.

## A tracker

A company's work is the same graph of claims, and each person states a judgement of a claim with the person's own key:

| A tracker's notion | In Praxis |
|---|---|
| A ticket | A claim |
| Blocked by | A premise |
| Assigned to me | A goal of my named view |
| To do, done | `work-left` and `accepted`: each a query of a view, and neither set by hand |
| Won't do | A claim set aside in my named view |
| A board | A query of a view |

## Dispatch

A person who dispatches work by hand and an agent that dispatches work without end run the same loop of work.

| Who | Reads | Works |
|---|---|---|
| A person | A view, the work left, and a what-if's diff, as a plan is read before it is applied | `praxis work` on one claim, or on the claims a query selects |
| An agent that runs the loop of work without end | The store, each time new actions are written | `praxis work` on the work left, as each of [the two loops](13-four-loops.md) writes what is wanted less what is there |

The schedule of each is its goals, its assigned machines, and the query it runs, all outside the log.
