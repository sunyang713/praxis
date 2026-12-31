# The fleet

The fleet is an example store of one morning of a delivery operation: four electric vans of the Fenmore district, six places on its map, five deliveries, the dispatcher's six assignments, and what follows from them. Its statements are [SMT-LIB](35-smt-lib.md), each with one sentence of English; named sources prove the facts, and the machine `smt-decides` proves each claim with premises with z3 and asks no model. Twelve of those claims conclude that a van can reach a place, that a delivery is covered, or that the plan is feasible, and three are NOTs, of sentences that cannot all be true: a van sent with more than it carries, two vans sent with one delivery, and a driver's report of a place from which the van cannot reach its delivery. The page `dispatch` of [the examples' application](23-web-interface.md#the-examples-application) draws the store as a map of the district from the coordinates that the store states, and its notes give [the account of the step](#the-account-of-a-step) at the position: the kind of the claim, the key that signed it, its sentences whole, and what the view answers about it. The log is in the order of the day, so the timeline is the operation's clock: a van moves when its position is reported, its range shrinks, the dispatcher's routes appear, and each conflict is drawn where it happens. A second text, [`examples/fleet-2`](../examples/fleet-2/claims), states three courier drones over the Saltmarsh estuary in the same vocabulary, and the view draws it unchanged.

Both operations, with their districts, vehicles, and deliveries, are invented for the examples.

## The vocabulary

Each statement of the two fleets declares the sorts `Vehicle` and `Place` that it uses and holds one `assert`. A fact asserts one ground equation, which [the logic kit](36-logic-kit.md) relates to the equation's value and its arguments under the function's name, and the view recognises a fleet by those names. A time is a minute of the day, so 450 is 07:30, and a coordinate is a count of kilometres east or north of the area's south-west corner.

| Equation | What it states | Relations of the kit | Proved by, in the fleet |
|---|---|---|---|
| `(= (east P) X)`, `(= (north P) Y)` | Place P lies X km east and Y km north of the corner | `east`, `east-1`, `north`, `north-1` | the district map |
| `(= (at V T) P)` | Vehicle V is at place P at minute T | `at`, `at-1`, `at-2` | the vans' telemetry, and the drivers' radio log |
| `(= (range V T) K)` | V has K km of range left at T | `range`, `range-1`, `range-2` | the vans' telemetry |
| `(= (aboard V T) W)` | V has W kg aboard at T | `aboard`, `aboard-1`, `aboard-2` | the vans' telemetry |
| `(= (state V T) S)` | V is in the state S at T | `state`, `state-1`, `state-2` | the vans' telemetry |
| `(= (capacity V) W)` | V carries at most W kg | `capacity`, `capacity-1` | the depot's ledger |
| `(= (due V) T)` | V's next maintenance falls due at T | `due`, `due-1` | the depot's ledger |
| `(= (load P) W)` | The delivery to P weighs W kg | `load`, `load-1` | the order book |
| `(= (closes P) T)` | P takes its delivery until T | `closes`, `closes-1` | the order book |
| `(= (assigned V P T) true)` | At T the dispatcher sends V with the delivery to P | `assigned`, `assigned-1`, `assigned-2`, `assigned-3` | the dispatch log |
| `(= (reaches V P T) true)` | From where it is at T, V can reach P on its range | `reaches`, `reaches-1`, `reaches-2`, `reaches-3` | derived |
| `(= (covered P) true)` | The delivery to P is covered | `covered`, `covered-1` | derived |
| `(= feasible true)` | The day's plan is feasible | `feasible` | derived |

## The rules

Nine statements of the fleet assert no ground equation, so the kit relates each to the symbols that it uses, and the view names each by them.

| Claim | The rule | Its name in the view | Proved by |
|---|---|---|---|
| px-13 | A van can reach a place from where it is at a time exactly when the straight distance is at most its range then: `reaches` holds exactly when the sum of the squares of the two differences of coordinates is at most the square of the range | reach | the operations manual |
| px-14 | The dispatcher sends a van only where it can reach from where it is | range | the operations manual |
| px-15 | The load aboard and the delivery's load are together at most the van's capacity | capacity | the operations manual |
| px-16 | At 30 km an hour in a straight line, the van reaches the place before the window closes | window | the operations manual |
| px-17 | The dispatcher sends no two different vans with one delivery | one vehicle a job | the operations manual |
| px-18 | The window closes no later than the van's next maintenance falls due | maintenance | the operations manual |
| px-19 | A delivery is covered when the dispatcher sends with it a van that meets the conditions of px-14, px-15, px-16, and px-18 | cover | the operations manual |
| px-20 | Kestrel, Heron, Wren, and Plover are four different vans | fleet | the depot's ledger |
| px-39 | The plan is feasible when the five deliveries are each covered | plan | the order book |

The five constraints, px-14 to px-18, bind the dispatcher: an assignment that breaks one cannot be true with it, so z3 proves the NOT of the constraint, the assignment, and the facts that break it. The two definitions, px-13 and px-19, give the derived claims their meaning, and px-39 gives the plan's. Each rule but px-39 quantifies over vehicles, places, and minutes, and z3 instantiates it with the terms of the other statements of a claim.

## The day

[`examples/fleet/claims`](../examples/fleet/claims) is the whole example: one file of `praxis` commands that calls no model. A reader with `praxis` installed runs the file line by line in a copy of the folder `examples/fleet`, which contains the example's seven machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. <a href="../../logs/fleet.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. The fleet's planner writes every claim with the key `planner`, in the order of the day, and after each group of claims a line `praxis work` runs the machines that the claims are assigned to.

| Moment | Claims | What the file writes |
|---|---|---|
| Before 06:00 | px-1 to px-39 | The map's coordinates, the manual's rules, the ledger's roster with the capacities and the times of maintenance, and the order book's loads, windows, and the plan |
| 06:00 | px-40 to px-71 | The telemetry's reports of the four vans at the depot, with their ranges and empty holds; the dispatcher's assignments of Kestrel to the clinic, Heron to the bakery, Wren to the mill, and Plover to the school; and the claims that each van can reach its place and that each of the four deliveries is covered |
| 07:30 | px-72 to px-97 | The telemetry's report of each van at its place, with Wren at the mill, px-78, and the drivers' radio log's report of Wren at the bakery, px-81; the dispatcher's assignments of the quarry to Kestrel, px-85, and then to Wren, px-86; the claims that Kestrel can reach the quarry from the clinic and that Wren can reach it from the mill; the NOT px-91, of Wren at the bakery, the coordinates of the bakery and of the quarry, Wren's range, and the claim that Wren can reach the quarry, under the rule of reach; the claim that the quarry is covered by Wren; the NOT px-94, of Kestrel's load aboard, the quarry's load, and Kestrel's capacity under the rule of capacity; the NOT px-95, of the two assignments of the quarry under the rule of one vehicle a job; and px-96, that the plan is feasible |
| 09:00 | px-98 to px-109 | The telemetry's reports of Kestrel at the depot and ready, Heron at the depot in the workshop, Wren unloading at the quarry, and Plover charging at the school, each with its range |

The drivers' radio log is assigned both reports of Wren at 07:30, px-78 and px-81, and so is the vans' telemetry, so each of the two sources runs on the other's report and does not prove it. The z3 solver is assigned each claim with premises. The file writes 109 claims, and its lines of `praxis work` make 99 runs, so the log has 208 actions.

## The steps

The store has 15 claims with premises, and z3 proves each of them from the sentences of that one claim. Twelve have a conclusion, and three are NOTs. One of the fifteen, px-97, is a step of propositional logic: its premises are a conditional and the five sentences that the conditional asks for. Each of the other fourteen takes a rule of the manual for one van, one place, and one minute, and compares numbers that its other premises state. No statement shows that arithmetic, so the three tables give it. A distance is in kilometres, a time is a minute of the day, and at 30 km an hour a van needs two minutes for each kilometre.

| Claim | Premises | Conclusion | The arithmetic |
|---|---|---|---|
| px-57 | The rule of reach, px-13; Kestrel at the depot at 06:00, px-40; the coordinates of the depot, px-1 and px-2, and of the clinic, px-3 and px-4; Kestrel's range of 32 km, px-41 | px-56, Kestrel can reach the clinic | 12 km east and 8 km north: 144 + 64 = 208, at most 32² = 1,024 |
| px-59 | px-13; Heron at the depot at 06:00, px-43; px-1 and px-2; the coordinates of the bakery, px-5 and px-6; Heron's range of 28 km, px-44 | px-58, Heron can reach the bakery | 11 km west and 7 km north: 121 + 49 = 170, at most 28² = 784 |
| px-61 | px-13; Wren at the depot at 06:00, px-46; px-1 and px-2; the coordinates of the mill, px-9 and px-10; Wren's range of 38 km, px-47 | px-60, Wren can reach the mill | 7 km west and 6 km south: 49 + 36 = 85, at most 38² = 1,444 |
| px-63 | px-13; Plover at the depot at 06:00, px-49; px-1 and px-2; the coordinates of the school, px-7 and px-8; Plover's range of 14 km, px-50 | px-62, Plover can reach the school | 8 km east and 7 km south: 64 + 49 = 113, at most 14² = 196 |
| px-88 | px-13; Kestrel at the clinic at 07:30, px-72; px-3 and px-4; the coordinates of the quarry, px-11 and px-12; Kestrel's range of 17 km, px-73 | px-87, Kestrel can reach the quarry | 6 km east and 10 km south: 36 + 100 = 136, at most 17² = 289 |
| px-90 | px-13; Wren at the mill at 07:30, px-78; px-9 and px-10; px-11 and px-12; Wren's range of 28 km, px-79 | px-89, Wren can reach the quarry | 25 km east and 4 km north: 625 + 16 = 641, at most 28² = 784 |

A claim that a delivery is covered has 13 premises: the rule of cover, px-19, the assignment, the claim that the van can reach the place, the van's load aboard, the delivery's load, the van's capacity, the report of the van's position, the four coordinates of the two places, the delivery's window, and the time of the van's maintenance. The rule asks four things of the van. That the van can reach the place is a statement of its own, which an earlier claim concludes, and z3 checks the other three inside the one step.

| Claim | Conclusion | Room for the load | In time at 30 km an hour | Maintenance |
|---|---|---|---|---|
| px-65 | px-64, the clinic's delivery is covered, by Kestrel, sent at 06:00 | 0 + 300 kg, at most 800 kg | 4 × 208 = 832, at most (540 − 360)² = 32,400: 29 of the 180 minutes | The window closes at 09:00, and the maintenance falls due at 17:00 |
| px-67 | px-66, the bakery's, by Heron, sent at 06:00 | 0 + 450 kg, at most 600 kg | 4 × 170 = 680, at most (510 − 360)² = 22,500: 27 of the 150 minutes | 08:30, and 09:00 |
| px-69 | px-68, the mill's, by Wren, sent at 06:00 | 0 + 700 kg, at most 1,200 kg | 4 × 85 = 340, at most (480 − 360)² = 14,400: 19 of the 120 minutes | 08:00, and 18:00 |
| px-71 | px-70, the school's, by Plover, sent at 06:00 | 0 + 200 kg, at most 500 kg | 4 × 113 = 452, at most (600 − 360)² = 57,600: 22 of the 240 minutes | 10:00, and 16:00 |
| px-93 | px-92, the quarry's, by Wren, sent at 07:30 from the mill | 0 + 1,100 kg, at most 1,200 kg | 4 × 641 = 2,564, at most (660 − 450)² = 44,100: 51 of the 210 minutes | 11:00, and 18:00 |

px-97 concludes px-96, that the plan is feasible, from px-39 and the five claims that a delivery is covered: px-64, px-66, px-68, px-70, and px-92.

| NOT | The sentences that cannot all be true | Why |
|---|---|---|
| px-91 | The rule of reach, px-13; Wren at the bakery at 07:30, px-81; the coordinates of the bakery, px-5 and px-6, and of the quarry, px-11 and px-12; Wren's range of 28 km, px-79; and px-89, Wren can reach the quarry | 29 km east and 9 km south: 841 + 81 = 922, more than 28² = 784 |
| px-94 | The rule of capacity, px-15; Kestrel sent with the quarry's delivery at 07:30, px-85; Kestrel's 120 kg aboard, px-74; the delivery's 1,100 kg, px-37; Kestrel's capacity of 800 kg, px-21 | 120 + 1,100 = 1,220, more than 800 |
| px-95 | The rule of one vehicle a job, px-17; the four different vans, px-20; and the two assignments of the quarry, px-85 and px-86 | Kestrel and Wren are two vans |

At the end of the log the named view `default` accepts every claim of the store, so it reads three contradictions, of px-91, px-94, and px-95, and it accepts px-96 beside them: px-39 makes the plan feasible when each delivery is covered and asks nothing else of the day. The named view `telemetry` does not accept px-81, so px-91 is no contradiction there: it refutes px-81, since the view accepts its other seven sentences. That view reads the other two contradictions.

A reader who follows a step from its sentences alone supplies what the notation holds and no sentence states:

- A rule is a sentence about every van, every place, and every minute, and a step takes it for one of each. The rule of reach says "exactly when": the six claims that conclude a reach use that a short enough distance gives one, and px-91 uses that a reach needs one.
- A van is at one place at a minute, and a place has one delivery, one load, and one window: `at`, `load`, and `closes` are functions. No statement says that two places differ, which follows from their coordinates.
- The sentences of px-16 and px-19 say that the van gets there "before its window closes", and their formulas also hold of a van that arrives at the minute at which the window closes.
- The rules of the manual are sentences about what the dispatcher does. An assignment that breaks a rule is therefore in a contradiction with the rule: the NOT says that the manual, the dispatch log, and the facts cannot all be true, and no claim of the store says which of them is false.
- px-14, px-16, and px-18, the rules of range, of the window, and of maintenance, are premises of no claim, since no claim of the store says that an assignment breaks one of them.
- The two reports of Wren at 07:30 are the premises of no NOT of their own. Each source ran on the other's report and did not prove it, which contests both reports and refutes neither. px-91 states what the driver's report costs: from the bakery Wren cannot reach the quarry, and from the mill it can, by px-90.

## The named views

The store has two named views, `default` and `telemetry`, each with the goal px-96, the plan, and neither sets a claim aside. Neither trusts the planner's key, so a claim that the planner writes is accepted only when a machine proves it or when it is derived. The named view `default` trusts the keys of the eight machines, names each, and assigns each machine its claims. The named view `telemetry` trusts the keys of seven machines, every machine but the drivers' radio log. It shows the morning as the vans' telemetry reports it: the radio log's `sign` actions do not count there, and a claim has an `accept` there only from one of the seven machines. A change of the trust or of the claims set aside in the page's address is a what-if, which changes the view and never the store.

## The view `dispatch`

The page `dispatch` is this example's own: its source is [`examples/fleet/dispatch.rs`](../examples/fleet/dispatch.rs) with its sheet `dispatch.css`, beside the file `claims`, and no program of Praxis contains it. The page is written to [the contract of a view](23-web-interface.md#the-contract-of-a-view), and [the web interface](23-web-interface.md#the-dispatch) states each of its marks. It holds no state and computes nothing that it draws as a fact: a ring's radius is a range that a source reported, a route is an assignment, and whether a van can reach a place, whether a delivery is covered, and whether the plan is feasible are each a claim that z3 proved.

- **06:00.** The four vans sit round the depot, each in the slot that its order in the log fixes, with a card of its name, its load over its capacity, its range, and its time of maintenance, and a ring of its range round the depot. The four routes are drawn as the dispatcher writes them, and the dot of each reach as z3 proves it. Each delivery's square turns solid when its coverage is derived.
- **07:30.** Each van slides along its route to its place, and its ring moves and shrinks with the range that the telemetry reports. A van that two sources place at two places is two ghosts joined by a dashed line in amber, each with a chip for each source, a tick for a source that proved the report and a cross for a source that did not. Pressing a chip stops or starts trusting that source. Kestrel's route to the quarry and Wren's both end at the quarry. A ring marked ⊥ round a place is a NOT, in red where the view accepts each of its sentences: two rings round the quarry, of px-94 and px-95, and one round the bakery, of px-91.
- **09:00.** The vans are at their last places, Heron's card says it is in the workshop, and each van's earlier reports are dots along its track.
- **A claim in focus.** A press on a mark of the map or on a sentence of the notes puts its claim in focus. The notes then give the account of that claim, and each claim that the account lists is ringed where the map draws it. With an accepted claim in focus, each item that would stop being accepted if the claim were set aside has a notched corner.

### The account of a step

The notes at the left of the map have four parts, from the top: the account of the step, the clock, the row of the rules, and the legend. The account is first, so a window of 1000 by 700 points shows as much of a step as the column holds before the reader scrolls. The subject of the step is the claim in focus, or with no claim in focus the claim of the action at the position. The account has five parts, which change with the position.

1. The position, as "Step 131 of 208".
2. The kind of the subject and the key of the action, as "A step that the fleet's planner wrote, proved by the z3 solver:". The kind of a statement is the relation of the kit under which the page found it: a coordinate of a place, a report of a position, of range, of a load aboard, or of a vehicle's state, a vehicle's capacity, a time of maintenance, a delivery's load, a delivery's window, an assignment, a reach, a cover of a delivery, or the plan. A statement that asserts no ground equation is "A rule", a claim with premises and a conclusion is "A step", and a claim with premises and no conclusion is "A NOT". The key has the name that the view's file gives it. The first action on a claim reads "written by". A later `sign` of exit 0 reads "proved by" for a key of a `machine` line of the view's file and "signed by" for another key, and a `sign` of exit 1 reads "not proved by". With a claim in focus, the line names the kind of that claim and the key that wrote it.
3. The sentences of the step, each whole, and each a button that puts its claim in focus. Before each sentence is the glyph of its claim's state at the position: ✓ for accepted, ○ for not accepted, ⊥ for a premise of a contradiction, ⊖ for set aside, ± for contested, and · for a claim that the log does not hold at the position. A step is its premises under "From" and its conclusion under "it follows that". A NOT is its premises under "These cannot all be true:". A statement is its one sentence, and where a claim in the log at the position concludes it, the premises of that claim follow under "which a step concludes from". The sentence of the subject, or of the conclusion of a step, is bold. Each claim of these sentences has a 2 px ring where the map draws it, and the map rings no other claim.
4. One line that says what the view answers about the subject at the position.
5. With an accepted claim in focus, one line that states how many other claims would stop being accepted if the claim were set aside. Each of them has a notched corner on the map.

Under the account, the clock gives the time of the latest report at the position, and the row of the rules has the plan's mark and a word for each rule. A rule or the plan among the sentences of the step has its ring on its word in that row, and the map draws no label for it. The legend is last: eight marks, each drawn as the map draws it, with one to four words, and one line that says that a press on a mark or a sentence gives its reasons.

The line of the fourth part is the line of the first row of this table that holds, with the names, the counts, and the sentences of the store in the places of the examples.

| The subject | What the view answers at the position | The line |
|---|---|---|
| Any claim | The log does not hold it | "At this position the log does not hold the reach yet." |
| Any claim | It is set aside | "Set aside: this view leaves the report out of the dispatch." |
| A statement | It is a premise of a contradiction | "In a conflict: the view accepts the assignment and every other sentence of a proved NOT over it, and they cannot all be true." |
| Any claim | It is contested | "Contested: the drivers' radio log signed the report, and the vans' telemetry ran on it and did not prove it. The view trusts each of these keys, so the dispatch keeps the report and marks the doubt." |
| A statement | A trusted key signed exit 0 on it | "Accepted: the view counts the sign of the district map on the coordinate, so the dispatch counts the coordinate." |
| A statement | It is accepted, and no trusted key signed exit 0 on it | "Derived: the z3 solver proved a step that concludes the reach, and the view accepts every premise of that step, so the dispatch counts the reach." |
| A statement | It is not accepted, and it is the one premise that is not accepted of an accepted NOT | "Refuted here: the view accepts every other sentence of a proved NOT over the report, so the report cannot be true in this view." |
| A statement | It is not accepted, and an accepted claim concludes it | "Not yet accepted: a proved step concludes the cover, and the view does not accept 1 of the 13 premises of that step." |
| A statement | It is not accepted, and a trusted key ran on the claim that concludes it and did not prove that claim | "Not accepted: a step concludes the reach, and the z3 solver ran on the step and did not prove it." |
| A statement | It is not accepted, and no trusted key signed the claim that concludes it | "Not yet accepted: a step concludes the reach, and no key that this view trusts has signed the step." |
| A statement | It is not accepted, no claim concludes it, and a trusted key ran on it and did not prove it | "Not accepted: the vans' telemetry ran on the report and did not prove it, and no key that this view trusts signed it." |
| A statement | It is not accepted, and no claim concludes it | "Proposed, not yet accepted: no key that this view trusts signed the reach. It has the sign of the fleet's planner." |
| A step | It is accepted, and so are its premises and its conclusion | "It holds here: the z3 solver proved the step, and the view accepts the 7 premises of the step, so the dispatch counts the conclusion." |
| A step | It is accepted, and so are its premises, and its conclusion is set aside | "Proved by the z3 solver, and the view accepts the 7 premises of the step. The view does not hold the conclusion: it is set aside." |
| A step | It is accepted, and a premise is not | "Proved by the z3 solver. The conclusion follows once the view accepts every premise: here it does not accept 1 of the 13 premises." |
| A step | It is not accepted, and a trusted key ran on it and did not prove it | "Not proved: the z3 solver ran on the step and did not prove it, so the dispatch gains nothing from the step." |
| A step | It is not accepted | "Proposed, not yet proved: no key that this view trusts has signed the step." |
| A NOT | It is accepted, and so is each of its premises | "A conflict: the z3 solver proved that the 5 sentences of this NOT cannot all be true, and the view accepts every one of them. The dispatch as this view reads it is in a contradiction." |
| A NOT | It is accepted, and one premise is not | "Refuted: the z3 solver proved that the 8 sentences of this NOT cannot all be true, and the view accepts all but one, so “At 07:30 on 6 April 2027, the van Wren is at the bakery.” cannot be true in this view." |
| A NOT | It is accepted, and two or more premises are not | "No conflict here: the z3 solver proved that the 5 sentences of this NOT cannot all be true, and the view does not accept 2 of them." |
| A NOT | It is not accepted, and a trusted key ran on it and did not prove it | "Not proved: the z3 solver ran on the NOT and did not prove it." |
| A NOT | It is not accepted | "Claimed, not yet proved: no key that this view trusts has signed the NOT." |

The page takes each line from the core's view at the position: the claim's premises and its conclusion, the `sign` actions on it and their keys, and the sets of the accepted claims, the contested claims, the premises of contradictions, and the claims set aside. It reads no sentence to choose a line, and it computes no distance, no load, and no time, so the word "reach" in a line is the kind under which the page found the statement. The arithmetic of a step is in [the steps](#the-steps) of this page and in no line of the notes.

The page opens in the log's order, and the choice of the order beside the timeline gives the order of derivation, which puts each premise before the claims that rest on it, and a conclusion directly before the first claim that concludes it, so each position is a state that a log can have. In the earlier order of derivation, which put a claim with a conclusion before the conclusion, and in the named view `default`:

- At the action that writes px-57, the notes list its seven premises under "From" and the sentence of px-56 under "it follows that", with the glyph · since the log does not hold px-56 yet, and the line reads "Proposed, not yet proved: no key that this view trusts has signed the step." The map rings the two strokes of the depot's cross and of the clinic's, Kestrel's disc at the depot, the circle of its range, and the word "reach" of the rules. At the `sign` of the z3 solver on px-57, the second line reads "A step that the fleet's planner wrote, proved by the z3 solver:". At the action that writes px-56, the dot of the reach enters the map near the clinic, and the line reads "Derived: the z3 solver proved a step that concludes the reach, and the view accepts every premise of that step, so the dispatch counts the reach."
- At the `sign` of the vans' telemetry on px-81, the line reads "Not accepted: the vans' telemetry ran on the report and did not prove it, and no key that this view trusts signed it." At the `sign` of the drivers' radio log on px-81, the report is contested, and the line names the two sources.
- At the `sign` of the z3 solver on px-91, the notes list its eight sentences under "These cannot all be true:", each with the glyph ⊥, and the line reads "A conflict: the z3 solver proved that the 8 sentences of this NOT cannot all be true, and the view accepts every one of them. The dispatch as this view reads it is in a contradiction." The same action in the named view `telemetry` reads "Refuted", with the sentence of px-81.

A browser drew an earlier page in a window of 1000 by 700 points, at steps 168 and 184 of the earlier order of derivation, where the clock stands at 07:30. On that page the account lay under the clock and five rows of the rules, the block of the report of Wren at the bakery was cut by the stage's left edge, and a label of the step's rule lay over that block. No browser has drawn the account above the clock, the block north-east of the bakery, the rings of a step, or the legend yet.

## The second fleet

[`examples/fleet-2/claims`](../examples/fleet-2/claims) states three courier drones, Tern, Gull, and Skua, over the Saltmarsh estuary on 9 June 2027, with four places, three deliveries, reports at 10:00 and 10:20, and three rules: reach, a window at 60 km an hour, and cover. Its machines are its own and their names are of its own trade, the estuary chart, the flight manual, the hangar log, the courier orders, the drones' telemetry, the coast radar, and the dispatcher. The fleet's planner writes every claim with the key `planner`, and <a href="../../logs/fleet-2.txt">the log of the built store</a> is on the site. Two things differ from the fleet:

- The telemetry places Skua at the farm at 10:20 and the coast radar places it at the base, px-53. The coast radar is assigned its own report alone, so neither source runs on the other's report, and px-54 is the NOT of the two reports.
- The dispatcher sends Gull from the base to the ferry at 10:20, px-55, and the ferry's window closes at 10:25. px-59 is the claim that the ferry is covered, px-60 is the NOT of the assignment under the rule of the window, and px-61 is the plan.

Its two named views, `default` and `telemetry`, each have the goal px-61. Neither trusts the planner's key. The named view `default` trusts the keys of the eight machines. The named view `telemetry` trusts every machine but the coast radar, so it shows the flights as the drones' telemetry reports them, without the radar's report of Skua.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. The check builds neither store, and no test reads a store's claims or its named views.
