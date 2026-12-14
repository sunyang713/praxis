# Case studies

Work in code and work outside code take one structure in Praxis: claims, their premises, NOTs, and the machines and keys that an agent trusts. Each case on this page uses only the words that [SPEC](../SPEC.md#the-words) defines.

## Incompatibilities known ahead of time

An agent that knows ahead of time which claims cannot all be true writes a NOT of those claims, a claim with premises and no conclusion, which states that its premises are not all true. An agent runs the NOT's machine once every premise is accepted, so the contradiction appears when the last premise is accepted and the machine proves the NOT.

| Field | NOT | Its machine | The contradiction appears when |
|---|---|---|---|
| Law | {the firm represents A, the firm represents B}, A suing B | The conflict-of-interest check | "The firm represents B" is accepted |
| Medicine | {the patient takes warfarin, the patient takes high-dose aspirin} | The pharmacy's interaction table | The second prescription is accepted |
| Accounting | {Bob requested payment P, Bob approved payment P} | The separation-of-duties rule | Bob's approval is accepted |
| Calendars | {Alice is in New York at 3pm, Alice is in London at 3pm} | A calendar | The second booking is accepted |
| Capacity | {capacity is 10,000, peak load is 60,000, the fleet serves peak load} | A calculator | All three are accepted, as in [The fleet sample](24-fleet.md#the-change-step-by-step) |

## A what-if in a hospital

A doctor asks what would be derived if the hospital prescribed high-dose aspirin to a patient who takes warfarin. The hospital's store contains the NOT {the patient takes warfarin, the patient takes high-dose aspirin}, assigned to the pharmacy's interaction table.

| Step | In the set that has the what-if machine | Accepted there | Contradictions |
|---|---|---|---|
| 0 | The pharmacist's `sign` of exit 0 on "the patient takes warfarin" counts | Warfarin | Nothing |
| 1 | The what-if machine proves "the patient takes high-dose aspirin" | Warfarin, aspirin | Nothing: the NOT has no `sign` |
| 2 | Every premise of the NOT is accepted, so an agent runs the interaction table on the NOT, and the table proves the NOT | Warfarin, aspirin, the NOT | A contradiction |

The set of machines that the hospital relies on does not include the what-if machine. In that set, "the patient takes high-dose aspirin" is not accepted, so the contradiction appears in the what-if alone, and the patient's prescriptions stay as they were.

## Approvals

An approval is a claim, and a person proves a claim through the person's own machine, which shows the claim to the person and asks. Separation of duties and dual control therefore take the form of claims and machines, with no gate:

- Separation of duties, in which one person requests and another approves, is the NOT {Bob requested P, Bob approved P}.
- Dual control, in which two people both approve, is two people's machines assigned to one claim, each trusted with its person's key, and both proving the claim.
- One approval serves every set of machines: a person's `sign` of exit 0 counts in the view of every agent that trusts the person's machine and the person's key.

## Shipping code

Shipping code is work on one claim. "Commit A runs" is one claim, assigned to one deployer's machine, to another's, and to a health check, and an agent trusts the three machines and the keys that sign their exits:

| Machine | Does | Signed by |
|---|---|---|
| The first deployer's machine | Makes the claim so on the first deployer's hosts, and proves it | The first deployer's key |
| The second deployer's machine | Makes the claim so on the second deployer's hosts, and proves it | The second deployer's key |
| A health check | Finds the claim so or not, and proves it or does not | The key of the agent that runs it |

When a deployer proves the claim and the health check does not prove it, the claim is contested: one trusted machine proved it and another did not. An agent finds the broken release in the two `sign` actions, and no state of its own records it.

```mermaid
flowchart LR
  accTitle: Commit A runs, contested across three machines
  A["Commit A runs<br/>contested"]:::contested
  first[["the first deployer's machine"]]
  second[["the second deployer's machine"]]
  health[["a health check"]]
  A ---|proved| first
  A ---|proved| second
  A ---|not proved| health
  classDef contested fill:#fff3cd,stroke:#b58900,color:#000
```

The one claim is assigned to three machines, and each line is an assignment, labeled proved or not proved. Yellow, labeled "contested", is a claim that one trusted machine proved and another did not, in the view of an agent that trusts all three machines and the keys that signed their exits. The diagram is drawn by hand.

To go back to an earlier commit Z, write a new claim that names the release exactly, such as "release 8 runs commit Z". Writing "commit Z runs" again returns the earlier claim, which already has a `sign` from the second deployer's machine, so that machine's assignment to the claim has its `sign` already, and the machine does not run on it again. A claim about the world that can become untrue again names its own exact version, as a premise names the code at an exact commit.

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

The code at a commit is the thing that a claim about the code describes, so reading the code at the commit proves what the code does. A wiki page describes a world outside the page, so `entails` proves only that the page states the proposition. The proposition is derived only where the page's own claim is accepted: by a person's machine, when the person vouches for the page, or by the what-if machine in a what-if. SPEC's section on a source of prose lists every claim that ingesting a page writes, and the skill `praxis-ingest` writes those claims.

## Sets of machines

Two sets of machines differ only in their machines, and both read the one set of claims, as SPEC's [Sets of machines](../SPEC.md#sets-of-machines) states. A set of machines is an argument of `view`, and an interface saves a named view for each set that an agent uses:

- A load test that one agent counts and another does not: the second agent's set does not include the load tester's machine.
- A deploy to two regions: two deployers, each with a machine and a key.
- A deploy in two waves: `praxis work` runs on a query for the first wave, and later on a query for the second.
- A scanner that one agent trusts on some claims and not on one claim: a second scanner in that agent's set, whose bytes leave out that check.

## A tracker

A company's work is the same graph of claims, and each person proves claims through the person's own machine:

| A tracker's notion | In Praxis |
|---|---|
| A ticket | A claim |
| Blocked by | A premise |
| Assignee | An assignment of the claim to the person's machine |
| To do, in progress, done | Unsigned, leased, accepted: each a query of a view, and none set by hand |
| Assigned to me | The claims assigned to the person's own machine |
| A board | A query of a view |

## Dispatch

A person who dispatches work by hand and an agent that dispatches work without end run the same loop of work.

| Who | Reads | Works |
|---|---|---|
| A person | A view, the unsigned assignments, and a what-if's diff, as a plan is read before it is applied | A query of one claim or a selection |
| An agent that runs the loop of work without end | The store, each time new actions are written | The query `*`, as each of [the four loops](13-four-loops.md) takes what is wanted less what is there |

The schedule of each is the query it runs and the leases it takes, outside the log.
