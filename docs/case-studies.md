# Case studies

The same structure holds work in code and outside it. Each case below uses only the words of [SPEC](../SPEC.md#the-words).

A NOT is written where an incompatibility is known before the work that would meet it:

| Field | NOT | Its machine | The contradiction arrives when |
|---|---|---|---|
| Law | {the firm represents A, the firm represents B}, A suing B | the conflict-of-interest check | intake accepts the second client |
| Medicine | {the patient takes warfarin, the patient takes high-dose aspirin} | the pharmacy's interaction table | the second prescription is accepted |
| Accounting | {Bob requested payment P, Bob approved payment P} | the separation-of-duties rule | Bob's approval is accepted |
| Calendars | {Alice is in New York at 3pm, Alice is in London at 3pm} | a calendar | the second booking is accepted |
| Capacity | {capacity is 10,000, peak load is 60,000, the fleet serves peak load} | a calculator | all three are accepted, as in the fleet |

Approvals are claims and people judge through machines, so the controls that matter need no gate, and the one that does not has no place:

| Practice | In Praxis |
|---|---|
| Separation of duties: the person who requests is not the one who approves | the NOT {Bob requested P, Bob approved P} |
| Dual control: two people both accept | two people's machines assigned to one claim, both trusted with their keys, both accepting |
| The same approval again in each environment | none: a person's accept counts in every reconciliation that trusts the person's machine and key |

Shipping code is the same act everywhere. "Commit A runs" is one claim, assigned to the machine of beta's deployer, to the machine of prod's, and to the machine of a health check, and a reader trusts the three with their keys. Prod's deployer makes the claim so, its machine accepts, and the deployer's key signs the verdict; the health check's machine finds the claim so or not and accepts or rejects, and its worker's key signs. When the two disagree, the claim is contested, and that is a broken release read directly, with no state of its own. The way back is a new claim that pins the release, such as "release 8 runs commit Z", and not a restatement of the earlier claim: restating "commit Z runs" gives that earlier claim, on which the machine of prod's deployer already has a signed verdict, so its assignment is not unsigned and there is no work. A claim about the world that can become untrue again pins itself, as a premise pins the code at a commit.

A claim about a source names the source's own number, in a premise or in its own statement, and the source's machine asks the source:

| Field | The claim the graph holds | Its machine asks | The source's own number |
|---|---|---|---|
| Code | {master of praxis has reached commit A} ⇒ `run` takes a lease before it runs a machine | git | the commit |
| A wiki | {page 12 has reached revision 7} ⇒ the on-call engineer is paged within five minutes | the wiki | the revision |
| A conversation | {session S has reached message 14} ⇒ the person asked that the release wait | the transcript | the message |
| Metrology | The gauge read within tolerance at calibration 13 | the calibration record | the calibration |
| Nautical charts | The chart is corrected through notice 23 | the notices | the notice |
| Land title | Parcel 12 is held under instrument 8841 | the recorder's index | the recording |
| Manufacturing | Lot 7 meets its specification | the lot's test record | the lot |
| Service health | 99.99% of release 8's requests are OK and under 100ms | the metrics | the release |

A difference between two sets of machines is always a difference in their machines:

| Wanted | In Praxis |
|---|---|
| A load test in staging and not in prod | prod's set does not have the load tester's machine |
| A deploy to us-west and to us-east | two deployers, each with a machine and a key |
| A deploy in two waves | a worker that works a query for the first wave, and later a query for the second |
| A scanner that judges a claim in beta and not in prod, while prod trusts the scanner for other claims | a second scanner, whose bytes skip that check, in prod's set |

Work across a company is the same graph, with people among its machines:

| A tracker's notion | In Praxis |
|---|---|
| A ticket | a claim |
| Blocked by | a premise |
| Assignee | an assignment of the claim to the person's machine |
| To do, in progress, done | unsigned, leased, accepted: read, never set |
| Assigned to me | the claims assigned to my machine |
| A board | a query on a reconciliation |

Dispatch by hand and dispatch without end are one loop. A person reads a reconciliation, the unsigned assignments and a what-if's diff, as a plan is read before it is applied, and then works a query of one claim or a selection. A worker that works without end works the query `*` each time actions arrive, as a controller reconciles in a loop. Neither puts a schedule in the log.

## A what-if in a hospital

A hospital asks what would follow if it prescribed aspirin to a patient on warfarin, with the NOT {the patient takes warfarin, the patient takes high-dose aspirin} in the graph and the pharmacy's interaction table assigned to it:

| Step | In the set that has the what-if machine | Accepted there | Reading |
|---|---|---|---|
| 0 | the pharmacist's accept of "the patient takes warfarin" counts | warfarin | nothing |
| 1 | the what-if machine accepts "the patient takes high-dose aspirin" | warfarin, aspirin | nothing: the NOT has no verdict |
| 2 | every premise of the NOT is accepted, so a worker takes up its assignment, and the interaction table accepts it | warfarin, aspirin, the NOT | a contradiction |

The set the hospital acts on never has the what-if machine, so in it the aspirin is not accepted, and nothing is prescribed.
