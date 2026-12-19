# The fleet

The fleet is an example store of one morning of a delivery operation: four electric vans of the Fenmore district, six places on its map, five deliveries, the dispatcher's six assignments, and what follows from them. Its statements are [SMT-LIB](35-smt-lib.md); named sources prove the facts, and the machine `smt-decides` proves each derivation with z3 and asks no model. The view `dispatch` of [the web interface](23-web-interface.md) draws the store as a map of the district from the coordinates that the store states. The log is in the order of the day, so the timeline is the operation's clock: a van moves when its position is reported, its range shrinks, the dispatcher's routes appear, and each conflict is drawn where it happens. A second text, [`examples/fleet-2`](../examples/fleet-2/claims), states three courier drones over the Saltmarsh estuary in the same vocabulary, and the view draws it unchanged.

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
| `(= (assigned V P T) true)` | At T the dispatcher sends V with the delivery to P | `assigned`, `assigned-1`, `assigned-2`, `assigned-3` | the dispatcher |
| `(= (reaches V P T) true)` | From where it is at T, V can reach P on its range | `reaches`, `reaches-1`, `reaches-2`, `reaches-3` | derived |
| `(= (covered P) true)` | The delivery to P is covered | `covered`, `covered-1` | derived |
| `(= feasible true)` | The day's plan is feasible | `feasible` | derived |

## The rules

Nine statements of the fleet assert no ground equation, so the kit relates each to the symbols that it uses, and the view names each by them.

| Claim | The rule | Its name in the view | Proved by |
|---|---|---|---|
| px-13 | A van can reach a place from where it is at a time when the straight distance is at most its range then: `reaches` holds exactly when the sum of the squares of the two differences of coordinates is at most the square of the range | reach | the operations manual |
| px-14 | The dispatcher sends a van only where it can reach from where it is | range | the operations manual |
| px-15 | The load aboard and the delivery's load are together at most the van's capacity | capacity | the operations manual |
| px-16 | At 30 km an hour in a straight line, the van reaches the place before the window closes | window | the operations manual |
| px-17 | The dispatcher sends no two different vans with one delivery | one vehicle a job | the operations manual |
| px-18 | The window closes no later than the van's next maintenance falls due | maintenance | the operations manual |
| px-19 | A delivery is covered when the dispatcher sends with it a van that meets the conditions of px-14, px-15, px-16, and px-18 | cover | the operations manual |
| px-20 | Kestrel, Heron, Wren, and Plover are four different vans | fleet | the depot's ledger |
| px-39 | The plan is feasible when the five deliveries are each covered | plan | the order book |

The five constraints, px-14 to px-18, bind the dispatcher: an assignment that breaks one cannot be true with it, so z3 proves the NOT of the constraint, the assignment, and the facts that break it. The two definitions, px-13 and px-19, give the derived claims their meaning, and px-39 gives the plan's. Each rule but px-39 quantifies over vehicles, places, and minutes, and z3 instantiates it with the terms of the other statements of a claim. The largest derivation of the store, the coverage of the quarry from 13 premises, took z3 5.5.0 0.05 s of its own time, far under the second that [SMT-LIB statements](35-smt-lib.md#claims-that-z3-decides-in-milliseconds) asks of an example's claim.

## The day

[`examples/fleet/claims`](../examples/fleet/claims) is the store as text, and `examples/make` builds it, with its view file, from that text and no model. The text is in the order of the day.

| Moment | Claims | What the log records |
|---|---|---|
| Before 06:00 | px-1 to px-39 | The map's 12 coordinates, the manual's 7 rules, the ledger's roster with 4 capacities and 4 times of maintenance, and the order book's 5 loads, 5 windows, and the plan |
| 06:00 | px-40 to px-71 | The telemetry reports the four vans at the depot, with their ranges and empty holds. The dispatcher sends Kestrel to the clinic, Heron to the bakery, Wren to the mill, and Plover to the school. z3 proves that each van can reach its place and that each of the four deliveries is covered: Heron's maintenance falls due at 09:00 and the bakery's window closes at 08:30, so px-18 holds of it |
| 07:30 | px-72 to px-97 | The telemetry reports each van at its place and Wren at the mill; the drivers' radio log reports Wren at the bakery. Each source does not prove the other's report, so px-78 and px-81 are contested. The dispatcher sends Kestrel to the quarry, with 120 kg aboard and room for 800 kg, and then Wren. z3 proves that Kestrel can reach the quarry from the clinic and that Wren can reach it from the mill, and does not prove it from the bakery, px-91, where the quarry lies 30.4 km away and Wren has 28 km of range. z3 proves that the quarry is covered by Wren, and proves two NOTs: px-94, of Kestrel's 120 kg aboard, the quarry's 1,100 kg, and its capacity of 800 kg under the rule of capacity, and px-95, of the two assignments of the quarry under the rule of one vehicle a job. It proves that the plan is feasible |
| 09:00 | px-98 to px-109 | The telemetry reports Kestrel at the depot and ready, Heron at the depot in the workshop, Wren unloading at the quarry, and Plover charging at the school, each with its range |

The log holds 109 claims and 208 actions: 109 `claim` actions and 99 `sign` actions, of which 3 have exit 1: the telemetry's on the radio's report, the radio's on the telemetry's, and the z3 solver's on px-91.

## The view file

The view file trusts the eight machines and both keys, names each, sets nothing aside, and has the goal px-96, the plan. At the end of the log, 108 of the 109 claims are accepted, all but px-91; px-78 and px-81 are contested; px-94 and px-95 are contradictions, whose premises are px-15, px-17, px-20, px-21, px-37, px-74, px-85, and px-86; and the goal px-96 is derived. A change of the trust or of the claims set aside is a what-if of the address:

| Change | What follows |
|---|---|
| Set aside px-85, Kestrel to the quarry | Both contradictions end, and no other claim stops being accepted: Wren covers the quarry |
| Set aside px-86, Wren to the quarry | The quarry stops being covered and the plan stops being feasible; px-95 ends and px-94 stays |
| Stop trusting the drivers' radio log | px-81 stops being accepted, and px-78 is no longer contested |
| Stop trusting the vans' telemetry | Every position, range, and load stops being accepted, and with them every reach, every coverage, and the plan; px-94 ends, and px-95, which rests on no report, stays |

## The view `dispatch`

The view `dispatch`, `scene/src/views/dispatch.rs` with its sheet `dispatch.css`, is written to [the contract of a view](23-web-interface.md#the-contract-of-a-view), and [the web interface](23-web-interface.md#the-dispatch) states each of its marks. It holds no state and computes nothing that it draws as a fact: a ring's radius is a range that a source reported, a route is an assignment, and whether a van can reach a place, whether a delivery is covered, and whether the plan is feasible are each a claim that z3 proved.

- **06:00.** The four vans sit round the depot, each in the slot that its order in the log fixes, with a card of its name, its load over its capacity, its range, and its time of maintenance, and a ring of its range round the depot. The four routes are drawn as the dispatcher writes them, and the dot of each reach as z3 proves it. Each delivery's square turns solid when its coverage is derived.
- **07:30.** Each van slides along its route to its place, and its ring moves and shrinks: Plover's 3 km ring at the school no longer reaches the depot. Wren is two ghosts, at the mill and the bakery, joined by a dashed line in amber, each with a chip for each source, a tick for the one that proved it and a cross for the one that did not. Pressing a chip stops or starts trusting that source. Kestrel's route to the quarry and Wren's both end at the quarry, where two rings in red mark the two conflicts. From the bakery, a dashed line to the quarry is the derivation that z3 did not prove.
- **09:00.** The vans are at their last places with small rings, Heron's card says it is in the workshop, and each van's earlier reports are dots along its track, Wren's two ghosts of 07:30 among them.
- **A claim in focus.** A press on the quarry's square says, under the map, why the quarry is covered: "The delivery to the quarry is covered. Wren is sent with it at 07:30, can reach it, has room for its 1,100 kg, gets there before 11:00, and does not fall due for maintenance before then. The z3 solver proved it from 13 statements, each accepted here." Each of its 13 premises is ringed where the map draws it: Wren's report at the mill, the four coordinates, Wren's card, the quarry's load and window, Wren's route and its dot of reach, and the rule of cover in the key. With Wren's assignment in focus, each item that would stop being accepted if it were set aside has a notched corner, and the line says that the delivery to the quarry would stop being covered and the plan would stop being feasible.

## The second fleet

[`examples/fleet-2/claims`](../examples/fleet-2/claims) states three courier drones, Tern, Gull, and Skua, over the Saltmarsh estuary on 9 June 2027, with four places, three deliveries, reports at 10:00 and 10:20, and three rules: reach, a window at 60 km an hour, and cover. Its machines are its own and their names are of its own trade, the estuary chart, the flight manual, the hangar log, the courier orders, the drones' telemetry, the coast radar, and the dispatcher. It holds 62 claims and 117 actions. Two things differ from the fleet:

- The telemetry places Skua at the farm at 10:20 and the coast radar places it at the base. Neither source runs on the other's report, so neither report is contested; z3 proves px-54, that both cannot be true, and the two ghosts are red.
- The dispatcher sends Gull from the base to the ferry at 10:20, and the ferry's window closes at 10:25. z3 proves that Gull can reach the ferry and does not prove that the ferry is covered, px-59, since 8.9 km takes more than 5 minutes at 60 km an hour, and proves px-60, that the assignment breaks the rule of the window. The ferry is not covered, the plan px-61 is not feasible, and a red ring marks the ferry.

At the end of its log 59 of the 62 claims are accepted, all but px-58, px-59, and px-61, and px-54 and px-60 are contradictions.

## The tests

The test `examples_make_writes_each_folder_of_examples_as_a_store_in_its_own_view` in `machines-tests/tests/examples.rs` builds every example store and asserts the fleet's 109 claims, its 8 machines, and its sets accepted, aside, goals, contested, and contradiction, as this page states them. The tests of `machines-tests/tests/wui.rs` that [the web interface](23-web-interface.md#the-tests) lists draw both fleets through `praxis wui --scene`: `the_dispatch_draws_the_fleet_at_each_moment_of_its_day`, `the_dispatch_applies_to_both_fleets_by_their_vocabulary_and_draws_each`, and `the_premises_that_the_dispatch_draws_for_a_derived_claim_in_focus_are_those_of_its_derivation`.
