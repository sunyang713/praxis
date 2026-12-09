# Case studies

The same structure holds work in code and outside it: a claim, its premises, a NOT, a machine, and an agent's trust. Each case below uses only the words of [SPEC](../SPEC.md#the-words).

## Incompatibilities known ahead of time

A NOT is written where an incompatibility is known before the work that would meet it:

| Field | NOT | Its machine | The contradiction arrives when |
|---|---|---|---|
| Law | {the firm represents A, the firm represents B}, A suing B | The conflict-of-interest check | "The firm represents B" is accepted |
| Medicine | {the patient takes warfarin, the patient takes high-dose aspirin} | The pharmacy's interaction table | The second prescription is accepted |
| Accounting | {Bob requested payment P, Bob approved payment P} | The separation-of-duties rule | Bob's approval is accepted |
| Calendars | {Alice is in New York at 3pm, Alice is in London at 3pm} | A calendar | The second booking is accepted |
| Capacity | {capacity is 10,000, peak load is 60,000, the fleet serves peak load} | A calculator | All three are accepted, as in [A change in the fleet](11-change.md) |

## A what-if in a hospital

A hospital asks what would follow if it prescribed aspirin to a patient on warfarin. The graph holds the NOT {the patient takes warfarin, the patient takes high-dose aspirin}, and the pharmacy's interaction table is assigned to it.

| Step | In the set that has the what-if machine | Accepted there | Reading |
|---|---|---|---|
| 0 | The pharmacist's accept of "the patient takes warfarin" counts | Warfarin | Nothing |
| 1 | The what-if machine proves "the patient takes high-dose aspirin" | Warfarin, aspirin | Nothing: the NOT has no `sign` |
| 2 | Every premise of the NOT is accepted, so an agent runs the interaction table on it, and the table proves it | Warfarin, aspirin, the NOT | A contradiction |

The set the hospital relies on never has the what-if machine, so in it the aspirin is not accepted, and nothing is prescribed.

## Approvals

Approvals are claims, and people prove claims through machines. So the controls that matter need no gate, and the one that does not has no place:

| Practice | In Praxis |
|---|---|
| Separation of duties: the person who requests is not the one who approves | The NOT {Bob requested P, Bob approved P} |
| Dual control: two people both approve | Two people's machines assigned to one claim, both trusted with their keys, both proving it |
| The same approval again in each environment | None: a person's accept counts in every reconciliation that trusts the person's machine and key |

## Shipping code

Shipping code is the same work everywhere. "Commit A runs" is one claim, assigned to three machines, and an agent trusts the three with their keys:

| Machine | Does | Signed by |
|---|---|---|
| Beta's deployer | Makes the claim so in beta, and proves it | The deployer's key |
| Prod's deployer | Makes the claim so in prod, and proves it | The deployer's key |
| A health check | Finds the claim so or not, and proves it or does not | The key of the agent that runs it |

When a deployer and the health check disagree, the claim is contested. That is a broken release read directly, with no state of its own.

The way back is a new claim that names its exact release, such as "release 8 runs commit Z", and not a restatement of the earlier claim. Restating "commit Z runs" gives that earlier claim, on which the machine of prod's deployer already has a `sign`, so its assignment is not unsigned and there is no work. A claim about the world that can become untrue again names its own exact version, as a premise names the code at an exact commit.

## Sources

A claim about a source names the source's own number, in a premise or in its own statement, and the source's machine asks the source. Where the source names a version by the hash of its bytes, as git names a commit, the premise is those bytes:

| Field | The claim the graph holds | Its machine asks | The source's own number |
|---|---|---|---|
| Code | {commit A, as the bytes git hashes for it} ⇒ In the repository at `/path/to/praxis`, `run` takes a lease before it runs a machine | Git | The commit's hash |
| A wiki | {page 12's bytes at revision 7} ⇒ the on-call engineer is paged within five minutes | `entails`, which reads the page's bytes in the premise | The hash of the page's bytes |
| A conversation | {session S has reached message 14} ⇒ the person asked that the release wait | The transcript | The message |
| Metrology | The gauge read within tolerance at calibration 13 | The calibration record | The calibration |
| Nautical charts | The chart is corrected through notice 23 | The notices | The notice |
| Land title | Parcel 12 is held under instrument 8841 | The recorder's index | The recording |
| Manufacturing | Lot 7 meets its specification | The lot's test record | The lot |
| Service health | 99.99% of release 8's requests are OK and under 100ms | The metrics | The release |

Code is its own subject, so reading the code at a commit proves what the code does. A wiki page describes a world outside itself, so `entails` proves only that the page states the proposition, and the proposition follows where the page is accepted, or supposed in a what-if. The skill `bring-in` and SPEC's section on a source of prose give the whole shape.

## Environments

A difference between two sets of machines is always a difference in their machines:

| Wanted | In Praxis |
|---|---|
| A load test in staging and not in prod | Prod's set does not have the load tester's machine |
| A deploy to us-west and to us-east | Two deployers, each with a machine and a key |
| A deploy in two waves | `praxis work` run on a query for the first wave, and later on a query for the second |
| A scanner that runs on a claim in beta and not in prod, while prod trusts the scanner for other claims | A second scanner, whose bytes skip that check, in prod's set |

## A tracker

Work across a company is the same graph, with people among its machines:

| A tracker's notion | In Praxis |
|---|---|
| A ticket | A claim |
| Blocked by | A premise |
| Assignee | An assignment of the claim to the person's machine |
| To do, in progress, done | Unsigned, leased, accepted: read, never set |
| Assigned to me | The claims assigned to my machine |
| A board | A query on a reconciliation |

## Dispatch

Dispatch by hand and dispatch without end are one loop.

| Who | Reads | Works |
|---|---|---|
| A person | A reconciliation, the unsigned assignments, and a what-if's diff, as a plan is read before it is applied | A query of one claim or a selection |
| An agent that runs the loop of work without end | The store, each time actions arrive | The query `*`, as a controller reconciles in a loop |

Neither puts a schedule in the log.
