# The fleet

The fleet is an example store of one morning of a delivery operation: four electric vans of the Fenmore district, six places on its map, five deliveries, the dispatcher's six assignments, and what follows from them. Its statements are [SMT-LIB](35-smt-lib.md); named sources prove the facts, and the machine `smt-decides` proves each derivation with z3 and asks no model. The page `dispatch` of [the examples' application](23-web-interface.md#the-examples-application) draws the store as a map of the district from the coordinates that the store states. The log is in the order of the day, so the timeline is the operation's clock: a van moves when its position is reported, its range shrinks, the dispatcher's routes appear, and each conflict is drawn where it happens. A second text, [`examples/fleet-2`](../examples/fleet-2/claims), states three courier drones over the Saltmarsh estuary in the same vocabulary, and the view draws it unchanged.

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
| px-13 | A van can reach a place from where it is at a time when the straight distance is at most its range then: `reaches` holds exactly when the sum of the squares of the two differences of coordinates is at most the square of the range | reach | the operations manual |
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

[`examples/fleet/claims`](../examples/fleet/claims) is the whole example: one file of `praxis` commands that calls no model. A reader with `praxis` installed runs the file line by line in a copy of the folder `examples/fleet`, which contains the example's seven machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. <a href="../../logs/fleet.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. `make site` also copies into the site, as plain text, each file that writes the claims: <a href="../../sources/fleet/claims.txt">`examples/fleet/claims`</a> and <a href="../../sources/fleet-2/claims.txt">`examples/fleet-2/claims`</a>. The fleet's planner writes every claim with the key `planner`, in the order of the day, and after each group of claims a line `praxis work` runs the machines that the claims are assigned to.

| Moment | Claims | What the file writes |
|---|---|---|
| Before 06:00 | px-1 to px-39 | The map's coordinates, the manual's rules, the ledger's roster with the capacities and the times of maintenance, and the order book's loads, windows, and the plan |
| 06:00 | px-40 to px-71 | The telemetry's reports of the four vans at the depot, with their ranges and empty holds; the dispatcher's assignments of Kestrel to the clinic, Heron to the bakery, Wren to the mill, and Plover to the school; and the claims that each van can reach its place and that each of the four deliveries is covered |
| 07:30 | px-72 to px-97 | The telemetry's report of each van at its place, with Wren at the mill, px-78, and the drivers' radio log's report of Wren at the bakery, px-81; the dispatcher's assignments of the quarry to Kestrel, px-85, and then to Wren, px-86; the claims that Kestrel can reach the quarry from the clinic and that Wren can reach it from the mill and from the bakery; the claim that the quarry is covered by Wren; the NOT px-94, of Kestrel's load aboard, the quarry's load, and Kestrel's capacity under the rule of capacity; the NOT px-95, of the two assignments of the quarry under the rule of one vehicle a job; and px-96, that the plan is feasible |
| 09:00 | px-98 to px-109 | The telemetry's reports of Kestrel at the depot and ready, Heron at the depot in the workshop, Wren unloading at the quarry, and Plover charging at the school, each with its range |

The drivers' radio log is assigned both reports of Wren at 07:30, px-78 and px-81, and the z3 solver is assigned each claim with premises.

## The named views

The store has two named views, `default` and `telemetry`, each with the goal px-96, the plan, and neither sets a claim aside. Neither trusts the planner's key, so a claim that the planner writes is accepted only when a machine proves it or when it is derived. The named view `default` trusts the keys of the eight machines, names each, and assigns each machine its claims. The named view `telemetry` trusts the keys of seven machines, every machine but the drivers' radio log. It shows the morning as the vans' telemetry reports it: the radio log's `sign` actions do not count there, and a claim has an `accept` there only from one of the seven machines. A change of the trust or of the claims set aside in the page's address is a what-if, which changes the view and never the store.

## The view `dispatch`

The page `dispatch` is this example's own: its source is [`examples/fleet/dispatch.rs`](../examples/fleet/dispatch.rs) with its sheet `dispatch.css`, beside the file `claims`, and no program of Praxis contains it. The page is written to [the contract of a view](23-web-interface.md#the-contract-of-a-view), and [the web interface](23-web-interface.md#the-dispatch) states each of its marks. It holds no state and computes nothing that it draws as a fact: a ring's radius is a range that a source reported, a route is an assignment, and whether a van can reach a place, whether a delivery is covered, and whether the plan is feasible are each a claim that z3 proved.

- **06:00.** The four vans sit round the depot, each in the slot that its order in the log fixes, with a card of its name, its load over its capacity, its range, and its time of maintenance, and a ring of its range round the depot. The four routes are drawn as the dispatcher writes them, and the dot of each reach as z3 proves it. Each delivery's square turns solid when its coverage is derived.
- **07:30.** Each van slides along its route to its place, and its ring moves and shrinks with the range that the telemetry reports. A van that two sources place at two places is two ghosts joined by a dashed line in amber, each with a chip for each source, a tick for a source that proved the report and a cross for a source that did not. Pressing a chip stops or starts trusting that source. Kestrel's route to the quarry and Wren's both end at the quarry, a ring in red marks a place where a conflict happens, and a dashed line is a derivation that z3 did not prove.
- **09:00.** The vans are at their last places, Heron's card says it is in the workshop, and each van's earlier reports are dots along its track.
- **A claim in focus.** A press on a delivery's square says, under the map, why the delivery is covered or is not, in the fleet's words, and each premise of the claim is ringed where the map draws it. With an assignment in focus, each item that would stop being accepted if the assignment were set aside has a notched corner.

## The second fleet

[`examples/fleet-2/claims`](../examples/fleet-2/claims) states three courier drones, Tern, Gull, and Skua, over the Saltmarsh estuary on 9 June 2027, with four places, three deliveries, reports at 10:00 and 10:20, and three rules: reach, a window at 60 km an hour, and cover. Its machines are its own and their names are of its own trade, the estuary chart, the flight manual, the hangar log, the courier orders, the drones' telemetry, the coast radar, and the dispatcher. The fleet's planner writes every claim with the key `planner`, and <a href="../../logs/fleet-2.txt">the log of the built store</a> is on the site. Two things differ from the fleet:

- The telemetry places Skua at the farm at 10:20 and the coast radar places it at the base, px-53. The coast radar is assigned its own report alone, so neither source runs on the other's report, and px-54 is the NOT of the two reports.
- The dispatcher sends Gull from the base to the ferry at 10:20, px-55, and the ferry's window closes at 10:25. px-59 is the claim that the ferry is covered, px-60 is the NOT of the assignment under the rule of the window, and px-61 is the plan.

Its two named views, `default` and `telemetry`, each have the goal px-61. Neither trusts the planner's key. The named view `default` trusts the keys of the eight machines. The named view `telemetry` trusts every machine but the coast radar, so it shows the flights as the drones' telemetry reports them, without the radar's report of Skua.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. The check builds neither store, and no test reads a store's claims or its named views.
