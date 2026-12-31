# The fleet

The fleet is an example store of one morning of a delivery operation: four electric vans of the Fenmore district, six places on its map, five deliveries, the dispatcher's six assignments, and what follows from them. Each statement is one bare sentence of English, and no statement is a formula. Seven sources sign the facts, each with a key of its own name, and the machine `rules-of-dispatch` of the example's folder proves each claim with premises by reading the sentences of that one claim: it asks no model and no solver, and the build fetches no package. A step is one operation of arithmetic on figures that its premises state, or one use of one rule that is among its premises, so each of the store's 63 steps has at most six premises, and the plan of the day follows from the facts by 61 of them. Three NOTs state what cannot all be true: two reports of one van at two places, a van sent with more than it carries, and two vans sent with one delivery. The page `dispatch` of [the examples' application](23-web-interface.md#the-examples-application) draws the store as a map of the district from the coordinates that the store states, and its notes give [the account of the step](#the-account-of-a-step) at the position: the kind of the claim, the key that signed it, its sentences whole, and what the view answers about it. The log is in the order of the day, so the timeline is the operation's clock. A second store, [`examples/fleet-2`](../examples/fleet-2/claims), states three courier drones over the Saltmarsh estuary in [SMT-LIB](35-smt-lib.md), which z3 proves, and the page draws that store as well.

Both operations, with their districts, vehicles, and deliveries, are invented for the examples.

<a href="../../logs/fleet.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it.

## The facts

A source signs each fact with its own key, and the named view `default` trusts the seven keys of the sources. Each time of a sentence is a time of 6 April 2027, the day that the plan's sentence names.

| Form | Example | Key | Statements |
|---|---|---|---|
| A coordinate of a place | "On the map of the Fenmore district, the depot is 17 km east of the south-west corner." | `map` | px-1 to px-12 |
| What a van carries | "The van Kestrel carries at most 800 kg." | `ledger` | px-22 to px-25 |
| A time of maintenance | "The next maintenance of the van Kestrel falls due at 17:00." | `ledger` | px-26 to px-29 |
| A delivery's load | "The delivery to the clinic weighs 300 kg." | `orders` | px-30, px-32, px-34, px-36, and px-38 |
| A delivery's window | "The clinic takes its delivery until 09:00." | `orders` | px-31, px-33, px-35, px-37, and px-39 |
| A report of a position | "At 06:00, the van Kestrel is at the depot." | `telemetry`, and `radio` for px-157 | px-41, px-44, px-47, px-50, px-153, and px-157 |
| A report of range | "At 06:00, the van Kestrel has 32 km of range left." | `telemetry` | px-42, px-45, px-48, px-51, and px-154 |
| A report of a load aboard | "At 06:00, the van Kestrel has 0 kg aboard." | `telemetry` | px-43, px-46, px-49, px-52, px-155, and px-156 |
| An assignment | "At 06:00, the dispatcher sends the van Kestrel with the delivery to the clinic." | `dispatcher` | px-53 to px-56, px-159, and px-165 |

The view's file names the seven keys the district map, the operations manual, the depot's ledger, the order book, the vans' telemetry, the drivers' radio log, and the dispatch log. The two tables give the figures of the facts.

| Place | km east | km north | Its delivery weighs | It takes its delivery until |
|---|---|---|---|---|
| The depot | 17 | 11 | | |
| The clinic | 29 | 19 | 300 kg | 09:00 |
| The bakery | 6 | 18 | 450 kg | 08:30 |
| The school | 25 | 4 | 200 kg | 10:00 |
| The mill | 10 | 5 | 700 kg | 08:00 |
| The quarry | 35 | 9 | 1,100 kg | 11:00 |

| Van | Carries at most | Maintenance falls due | At 06:00 | At 07:30 |
|---|---|---|---|---|
| Kestrel | 800 kg | 17:00 | At the depot, 32 km of range, 0 kg aboard | 120 kg aboard |
| Heron | 600 kg | 09:00 | At the depot, 28 km, 0 kg | No report |
| Wren | 1,200 kg | 18:00 | At the depot, 38 km, 0 kg | At the mill by the telemetry and at the bakery by the radio log, 28 km, 0 kg |
| Plover | 500 kg | 16:00 | At the depot, 14 km, 0 kg | No report |

The store states each fact that a step or a NOT uses and no other. It has no report after 07:30, and at 07:30 no position of Kestrel, Heron, or Plover, since no claim of the store rests on one.

## The rules

Ten statements are rules. Each is a premise of a step or of a NOT, and the page names each by the word that the store's [`render` file](#how-the-page-finds-its-sentences) gives it.

| Claim | The rule | Key | Word | A premise of |
|---|---|---|---|---|
| px-13 | "On the map of the Fenmore district, the square of the straight distance in km between two places is the sum of two squares: of the km that one place is east or west of the other, and of the km that it is north or south of the other." | `map` | distance | The five steps of a square |
| px-14 | "A van can reach a place when the straight distance from where the van is to the place is less than the range that the van has left." | `manual` | reach | The five steps of a reach |
| px-15 | "A van drives 30 km an hour in a straight line." | `manual` | speed | The five steps of a drive |
| px-16 | "A van has room for a delivery exactly when the load aboard the van and the load of the delivery are together at most what the van carries." | `manual` | room | The five steps that a van has room, and the step px-163 that Kestrel has none |
| px-17 | "A van arrives at a place in time when it arrives before the time until which the place takes its delivery." | `manual` | window | The five steps of an arrival in time |
| px-18 | "A van is free of maintenance for a delivery when its next maintenance falls due no earlier than the time until which the place of the delivery takes it." | `manual` | maintenance | The five steps that a van is free of maintenance |
| px-19 | "A delivery is covered when the dispatcher sends a van with it, and the van can reach its place, has room for it, arrives in time, and is free of maintenance for it." | `manual` | cover | The five steps of a cover |
| px-20 | "The dispatcher sends a van with a delivery only when the van has room for the delivery." | `manual` | load limit | The NOT px-164 |
| px-21 | "The dispatcher sends no two vans with one delivery." | `manual` | one van a delivery | The NOT px-166 |
| px-40 | "The dispatch plan of 6 April 2027 in the Fenmore district is feasible when the deliveries to the clinic, the bakery, the school, the mill, and the quarry are each covered." | `orders` | plan | The step px-192 of the plan |

The rule of cover names four conditions, and each condition is a rule of its own: px-14, px-16, px-17, and px-18. A step concludes each condition for one van and one delivery as a sentence, and the step of the cover takes the four sentences with the assignment.

## The day

[`examples/fleet/claims`](../examples/fleet/claims) is the whole example: one file of `praxis` commands that calls no model, which one rule of the root `Makefile` runs in a copy of the folder `examples/fleet` before it runs `praxis verify` on the store. The machine is a Python script that imports the standard library alone, and the build runs it with `python3`. The file makes eight keys, names each in the view's file, and writes each fact with the key of its source. The key `planner`, which no named view trusts, writes each sentence that a step concludes and each claim with premises, and two lines `praxis work '(image (converse premise) *)'` run the machine on the claims with premises. The file names each premise and each conclusion by its number.

| Moment | Claims | What the file writes |
|---|---|---|
| Before 06:00 | px-1 to px-40 | The map's twelve coordinates and its rule of distance, the manual's eight statements, the ledger's eight, and the order book's five loads, five windows, and the rule of the plan |
| 06:00 | px-41 to px-152 | The telemetry's twelve reports of the four vans at the depot; the dispatcher's assignments of Kestrel to the clinic, Heron to the bakery, Wren to the mill, and Plover to the school; and for each of the four deliveries twelve conclusions, each with its step: px-57 to px-80 for the clinic, px-81 to px-104 for the bakery, px-105 to px-128 for the mill, and px-129 to px-152 for the school |
| 07:30 | px-153 to px-192 | The telemetry's reports of Wren at the mill, px-153, with 28 km of range, px-154, and 0 kg aboard, px-155, and of Kestrel with 120 kg aboard, px-156; the radio log's report of Wren at the bakery, px-157; the NOT px-158 of the two reports; the assignment of the quarry to Kestrel, px-159; the conclusions px-160 and px-162 with their steps px-161 and px-163; the NOT px-164; the assignment of the quarry to Wren, px-165; the NOT px-166; the quarry's twelve conclusions with their steps, px-167 to px-190; and the plan px-191 with its step px-192 |

The twelve conclusions and twelve steps of a delivery are one run of 24 commands, which the file writes once, as the function `covers`. A call of `covers` gives the run its 37 words in one line: the van, the place, the place where the van is, and the time; nine figures, such as `12 east 8 north 208 15 300 30 06:30` for the clinic; the numbers of the twelve facts that the steps take as premises; and the numbers of the twelve conclusions.

The file writes 192 claims: 126 statements, of which the sources sign 63 and the planner 63, and 66 claims with premises, of which 63 are steps and 3 are NOTs. The machine signs each of the 66, so the log has 258 actions.

## The steps

A step has one of thirteen forms. The table gives the steps of the clinic's delivery, which Kestrel carries from the depot.

| Step | Premises | Conclusion | What a reader checks |
|---|---|---|---|
| px-58 | The kilometres east of the depot, px-1, and of the clinic, px-3 | px-57, "The clinic is 12 km east of the depot." | 29 − 17 = 12 |
| px-60 | The kilometres north of the depot, px-2, and of the clinic, px-4 | px-59, "The clinic is 8 km north of the depot." | 19 − 11 = 8 |
| px-62 | The rule of distance, px-13; px-57; px-59 | px-61, "The square of the straight distance in km from the depot to the clinic is 208." | 12 × 12 + 8 × 8 = 144 + 64 = 208 |
| px-64 | px-61 | px-63, "The straight distance from the depot to the clinic is less than 15 km." | 15 × 15 = 225, which is more than 208 |
| px-66 | The rule of reach, px-14; Kestrel at the depot, px-41; px-63; Kestrel's 32 km of range, px-42 | px-65, "At 06:00, the van Kestrel can reach the clinic." | 15 is at most 32 |
| px-68 | Kestrel's 0 kg aboard, px-43; the delivery's 300 kg, px-30 | px-67, "At 06:00, the van Kestrel with the delivery to the clinic would have 300 kg aboard." | 0 + 300 = 300 |
| px-70 | The rule of room, px-16; px-67; Kestrel's 800 kg, px-22 | px-69, "At 06:00, the van Kestrel has room for the delivery to the clinic." | 300 is at most 800 |
| px-72 | The speed, px-15; px-63 | px-71, "At 30 km an hour, a van drives from the depot to the clinic in less than 30 minutes." | 15 km at 30 km an hour is half an hour |
| px-74 | The assignment, px-53; Kestrel at the depot, px-41; px-71 | px-73, "Sent at 06:00, the van Kestrel arrives at the clinic before 06:30." | 06:00 and 30 minutes is 06:30 |
| px-76 | The rule of the window, px-17; px-73; the clinic's window, px-31 | px-75, "Sent at 06:00, the van Kestrel arrives at the clinic in time." | 06:30 is no later than 09:00 |
| px-78 | The rule of maintenance, px-18; Kestrel's maintenance at 17:00, px-26; px-31 | px-77, "The van Kestrel is free of maintenance for the delivery to the clinic." | 17:00 is no earlier than 09:00 |
| px-80 | The rule of cover, px-19; px-53; px-65; px-69; px-75; px-77 | px-79, "The delivery to the clinic is covered." | The five sentences name one van, one place, and one time |

The thirteenth form is the step of the plan: px-192 concludes px-191, "The dispatch plan of 6 April 2027 in the Fenmore district is feasible.", from the rule px-40 and the five sentences that a delivery is covered, px-79, px-103, px-151, px-127, and px-189. The other four deliveries take the same twelve steps with their own figures.

| Delivery | Van, sent at | From | The place lies | Square | Distance less than | Range | Load with the delivery | Drive less than | Arrives before | Window | Maintenance |
|---|---|---|---|---|---|---|---|---|---|---|---|
| The clinic | Kestrel, 06:00 | The depot | 12 km east, 8 km north | 208 | 15 km | 32 km | 300 kg of 800 kg | 30 minutes | 06:30 | 09:00 | 17:00 |
| The bakery | Heron, 06:00 | The depot | 11 km west, 7 km north | 170 | 14 km | 28 km | 450 kg of 600 kg | 28 minutes | 06:28 | 08:30 | 09:00 |
| The mill | Wren, 06:00 | The depot | 7 km west, 6 km south | 85 | 10 km | 38 km | 700 kg of 1,200 kg | 20 minutes | 06:20 | 08:00 | 18:00 |
| The school | Plover, 06:00 | The depot | 8 km east, 7 km south | 113 | 11 km | 14 km | 200 kg of 500 kg | 22 minutes | 06:22 | 10:00 | 16:00 |
| The quarry | Wren, 07:30 | The mill | 25 km east, 4 km north | 641 | 26 km | 28 km | 1,100 kg of 1,200 kg | 52 minutes | 08:22 | 11:00 | 18:00 |

Two more steps use the forms of px-68 and px-70 for Kestrel at 07:30. px-161 concludes px-160, "At 07:30, the van Kestrel with the delivery to the quarry would have 1,220 kg aboard.", from Kestrel's 120 kg aboard, px-156, and the delivery's 1,100 kg, px-38. px-163 concludes px-162, "At 07:30, the van Kestrel has no room for the delivery to the quarry.", from the rule of room, px-16, px-160, and Kestrel's 800 kg, px-22: 1,220 is more than 800, and the rule says "exactly when".

| NOT | The sentences that cannot all be true | Why |
|---|---|---|
| px-158 | The telemetry's "At 07:30, the van Wren is at the mill.", px-153, and the radio log's "At 07:30, the van Wren is at the bakery.", px-157 | One van is at one place at one time |
| px-164 | The rule of the load limit, px-20; the assignment of the quarry to Kestrel, px-159; and px-162, that Kestrel has no room for that delivery | The dispatcher sends a van only with room |
| px-166 | The rule of one van a delivery, px-21, and the two assignments of the quarry, px-159 and px-165 | Kestrel and Wren are two vans |

A reader who follows a step from its sentences alone supplies five things that no sentence of the store states:

- Two names are two vans, and two names are two places. One van is at one place at one time. The machine has both in its text.
- A distance whose square is less than the square of 15 km is less than 15 km. The planner chose 15, the least whole number of kilometres whose square is more than 208, and the machine proves the step for any whole number whose square is more.
- A sentence with "less than" or "before" states a bound. The straight distance of px-63 is about 14.4 km, the drive of px-71 takes less than 30 minutes, and so Kestrel arrives before 06:30. Each comparison of a later step holds of the bound, so it holds of the figure under the bound.
- A rule is a sentence about every van, every place, and every delivery, and a step takes it for one of each.
- The rules px-20 and px-21 are sentences about what the dispatcher does. An assignment that breaks one is in a contradiction with the rule: the NOT says that the manual, the dispatch log, and the telemetry cannot all be true, and no claim of the store says which of them is false.

## What the store does not conclude

At the end of the log the named view `default` accepts every claim of the store. It reads three contradictions, of the NOTs px-158, px-164, and px-166, and it accepts the plan px-191 by derivation. The plan rests on two sentences that are in those contradictions: px-153, the telemetry's report of Wren at the mill, from which Wren reaches the quarry, and px-165, the assignment of the quarry to Wren. [The account of a step](#the-account-of-a-step) says so in the line of the plan and of the step that concludes it.

The store has no step from a NOT to a denial, and its sentences do not allow one. A premise is a statement, so no claim has a NOT as a premise, and a view accepts a statement by derivation only from a claim whose premises it accepts. The store therefore concludes none of these three sentences:

- From the NOT px-158, that the van Wren is not at the bakery at 07:30. A view that does not trust the radio log's key does not accept px-157, and the NOT then refutes px-157 in that view.
- From the NOT px-164, that the dispatcher does not send Kestrel with the delivery to the quarry. The dispatch log signs the assignment px-159, so a view that trusts the dispatch log and the manual reads a contradiction.
- From the NOT px-166, which of the two assignments of the quarry stands.

No claim of the store withdraws the plan either: px-40 makes the plan feasible when each delivery is covered and asks nothing else of the day. [The Sudoku](28-sudoku.md#the-strategy) states the same limit for a supposition that a NOT refutes.

## The machine

`rules-of-dispatch` is a Python script, [`examples/fleet/machines/rules-of-dispatch`](../examples/fleet/machines/rules-of-dispatch), that reads the premises and the conclusion of one claim and nothing else of the store. It knows 34 forms of sentence, each by its whole text: the ten forms of fact, with a place's kilometres east and its kilometres north as two, the fourteen forms of sentence that a step concludes, and the ten rules. It proves a claim of sixteen forms and exits 1 on every other claim: a statement without premises, a claim with a sentence of another form, and a claim whose sentences have none of the sixteen forms.

| Forms | What the machine checks |
|---|---|
| Six of arithmetic, with no rule: px-58, px-60, px-64, px-68, px-72, and px-74 | One difference of two coordinates; one comparison of a square with the square of a whole number; one sum of two loads; one drive, the distance times 60 over the speed, in whole minutes; and one sum of a time and the minutes of a drive |
| Seven of one rule, which is a premise: px-62, px-66, px-70 with px-163, px-76, px-78, px-80, and px-192 | The sum of two squares; one comparison of a distance with a range, of a load with what a van carries, of two times, or of a time of maintenance with a window; that the sentences of a cover name one van, one place, and one time; and that the covered deliveries are the deliveries that the rule of the plan names |
| Three NOTs: px-158, px-164, and px-166 | Two reports of one van at one time at two places; the rule of the load limit, an assignment, and the sentence that the van has no room for that delivery; and the rule of one van a delivery with two assignments of one delivery to two vans |

The machine proves a claim whatever key signed its premises, so its `sign` on a NOT says that the sentences cannot all be true and says of none of them that it is false.

## The named views

The store has two named views, `default` and `telemetry`, each with the goal px-191, the plan, and neither sets a claim aside. Neither trusts the planner's key, so a sentence that the planner writes is accepted only by derivation, and a claim with premises only on the machine's `sign`. A change of the trust or of the claims set aside in the page's address is a what-if, which changes the view and never the store.

| Named view | Trusts | At the end of the log |
|---|---|---|
| `default` | The keys of the seven sources and of the machine | It accepts the 192 claims and reads three contradictions |
| `telemetry` | Every key of `default` but the radio log's | It accepts 191 claims and not px-157, which the NOT px-158 refutes there, and it reads the contradictions of px-164 and px-166 |

## The view `dispatch`

The page `dispatch` is this example's own: its source is [`examples/fleet/dispatch.rs`](../examples/fleet/dispatch.rs) with its sheet `dispatch.css`, beside the file `claims`, and no program of Praxis contains it. The page is written to [the contract of a view](23-web-interface.md#the-contract-of-a-view), and [the web interface](23-web-interface.md#the-dispatch) states each of its marks. It holds no state and computes nothing that it draws as a fact: a ring's radius is a range that a source reported, a route is an assignment, and whether a van can reach a place, whether a delivery is covered, and whether the plan is feasible are each a sentence that a proved step concludes.

### How the page finds its sentences

The page finds the statements of the fleet as [the wedding table's page](42-wedding.md#the-view-seating) finds its own: it writes each sentence that it looks for and looks the sentence up among the statements of the store. It parses no statement, and each number by which it places a mark is a number that it wrote into a sentence itself. A van's name and a place's name are words that only the store has, so the file [`examples/fleet/render`](../examples/fleet/render) names the page and gives it 22 parts.

| Part | What the page takes from it |
|---|---|
| `district Fenmore` | The name of the district, for the sentences of the coordinates |
| A word with the number of a statement of what a van carries, such as `Kestrel px-22` | The word is the name of a van |
| A word with the number of a statement of a place's kilometres east, such as `depot px-1` | The word is the name of a place |
| `feasible px-191` | The statement is the plan |
| Each other word with the number of a statement, such as `load-limit px-20` | The statement is a rule, and the page writes the word in the row of the rules, with a space for each `-` |

The page writes the sentences of twelve forms: the two coordinates of a place, a report of a position, of range, and of a load aboard, what a van carries, a time of maintenance, a delivery's load, a delivery's window, an assignment, that a van can reach a place, and that a delivery is covered. It writes each distance in whole kilometres from 0 to 99, each weight in whole tens of kilograms from 0 to 2,000, and each time of the day in steps of five minutes. It writes a report of range, a report of a load aboard, an assignment, and a reach only for the times of the position reports that it found. A statement of one of these forms with another figure, and a sentence of another form, such as "The clinic is 12 km east of the depot.", is "A statement" to the page: the page draws it as a token of its whole sentence in a row above the map while it is a claim of the step. The page finds the statements of [the second fleet](#the-second-fleet) by the logic kit's relations.

### The marks of the day

- **06:00.** The four vans sit round the depot, each in the slot that its order in the log fixes, with a card of its name, its load over what it carries, its range, and its time of maintenance, and a ring of its range round the depot. The four routes are drawn as the dispatcher writes them, and the dot of each reach as its step concludes it. Each delivery's square turns solid when its cover is derived.
- **07:30.** The telemetry and the radio log place Wren at two places, so Wren is two ghosts, at the mill and at the bakery, joined by a dashed line, in `--no` where the view accepts both reports and the NOT px-158. Each ghost has a chip with the name of the key that signed its report, and a press on a chip stops or starts trusting that key. Wren's route to the quarry runs from the mill, with a dotted route from the bakery. No report places Kestrel at 07:30, so Kestrel's disc stays at the depot, its card shows 120 kg aboard, and its assignment to the quarry is a diamond beside the quarry with no line. A ring marked ⊥ round a place is a NOT, in `--no` where the view accepts each of its sentences: one round the mill, of px-158, and two round the quarry, of px-164 and px-166.
- **A claim in focus.** A press on a mark of the map or on a sentence of the notes puts its claim in focus. The notes then give the account of that claim, and each claim that the account lists is ringed where the map draws it. With an accepted claim in focus, each item that would stop being accepted if the claim were set aside has a notched corner.

No browser has drawn the page on the store in bare sentences, and no test draws its scene.

### The account of a step

The notes at the left of the map have four parts, from the top: the account of the step, the clock, the row of the rules, and the legend. The account is first, so a window of 1000 by 700 points shows as much of a step as the column holds before the reader scrolls. The subject of the step is the claim in focus, or with no claim in focus the claim of the action at the position. The account has five parts, which change with the position.

1. The position, as "Step 131 of 258".
2. The kind of the subject and the key of the action, as "A step that the fleet's planner wrote, proved by the rules of dispatch:". The kind of a statement is the form under which the page found it: a coordinate of a place, a report of a position, of range, or of a load aboard, a vehicle's capacity, a time of maintenance, a delivery's load, a delivery's window, an assignment, a reach, a cover of a delivery, or the plan. A statement that the `render` file names by another word is "A rule", a statement that the page found under no form is "A statement", a claim with premises and a conclusion is "A step", and a claim with premises and no conclusion is "A NOT". The key has the name that the view's file gives it. The first action on a claim reads "written by". A later `sign` of exit 0 reads "proved by" for a key of a `machine` line of the view's file and "signed by" for another key, and a `sign` of exit 1 reads "not proved by". With a claim in focus, the line names the kind of that claim and the key that wrote it.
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
| Any claim | It is contested | "Contested: the coast radar signed the report, and the drones' telemetry ran on it and did not prove it. The view trusts each of these keys, so the dispatch keeps the report and marks the doubt." |
| A statement | A trusted key signed exit 0 on it | "Accepted: the view counts the sign of the district map on the coordinate, so the dispatch counts the coordinate." |
| A statement | It is accepted, and no trusted key signed exit 0 on it | "Derived: the rules of dispatch proved a step that concludes the reach, and the view accepts every premise of that step, so the dispatch counts the reach." |
| A statement | It is not accepted, and it is the one premise that is not accepted of an accepted NOT | "Refuted here: the view accepts every other sentence of a proved NOT over the report, so the report cannot be true in this view." |
| A statement | It is not accepted, and an accepted claim concludes it | "Not yet accepted: a proved step concludes the cover, and the view does not accept 1 of the 6 premises of that step." |
| A statement | It is not accepted, and a trusted key ran on the claim that concludes it and did not prove that claim | "Not accepted: a step concludes the reach, and the rules of dispatch ran on the step and did not prove it." |
| A statement | It is not accepted, and no trusted key signed the claim that concludes it | "Not yet accepted: a step concludes the reach, and no key that this view trusts has signed the step." |
| A statement | It is not accepted, no claim concludes it, and a trusted key ran on it and did not prove it | "Not accepted: the drones' telemetry ran on the report and did not prove it, and no key that this view trusts signed it." |
| A statement | It is not accepted, and no claim concludes it | "Proposed, not yet accepted: no key that this view trusts signed the reach. It has the sign of the fleet's planner." |
| A step | It is accepted, and so are its premises and its conclusion | "It holds here: the rules of dispatch proved the step, and the view accepts the 4 premises of the step, so the dispatch counts the conclusion." |
| A step | It is accepted, and so are its premises, and its conclusion is set aside | "Proved by the rules of dispatch, and the view accepts the 4 premises of the step. The view does not hold the conclusion: it is set aside." |
| A step | It is accepted, and a premise is not | "Proved by the rules of dispatch. The conclusion follows once the view accepts every premise: here it does not accept 1 of the 6 premises." |
| A step | It is not accepted, and a trusted key ran on it and did not prove it | "Not proved: the rules of dispatch ran on the step and did not prove it, so the dispatch gains nothing from the step." |
| A step | It is not accepted | "Proposed, not yet proved: no key that this view trusts has signed the step." |
| A NOT | It is accepted, and so is each of its premises | "A conflict: the rules of dispatch proved that the 3 sentences of this NOT cannot all be true, and the view accepts every one of them. The dispatch as this view reads it is in a contradiction." |
| A NOT | It is accepted, and one premise is not | "Refuted: the rules of dispatch proved that the 2 sentences of this NOT cannot all be true, and the view accepts all but one, so “At 07:30, the van Wren is at the bakery.” cannot be true in this view." |
| A NOT | It is accepted, and two or more premises are not | "No conflict here: the rules of dispatch proved that the 3 sentences of this NOT cannot all be true, and the view does not accept 2 of them." |
| A NOT | It is not accepted, and a trusted key ran on it and did not prove it | "Not proved: the rules of dispatch ran on the NOT and did not prove it." |
| A NOT | It is not accepted | "Claimed, not yet proved: no key that this view trusts has signed the NOT." |

A key of the fleet signs a fact and runs on no claim of another key, so no claim of the fleet is contested, and the two lines that name a source which ran on a report are lines of the second fleet.

Two of the lines continue with a second sentence where the subject rests on a sentence that is in a contradiction: the line "Derived" of a statement, and the line "It holds here" of a step. The page takes the claims that the subject rests on from the core's provenance, and of those it names each that the view's set of the premises of contradictions holds. At the end of the log, in the named view `default`, the line of the plan px-191 reads: "Derived: the rules of dispatch proved a step that concludes the plan, and the view accepts every premise of that step, so the dispatch counts the plan. It rests on “At 07:30, the van Wren is at the mill.” and “At 07:30, the dispatcher sends the van Wren with the delivery to the quarry.”, each of which is in a conflict in this view: a proved NOT says that its sentences cannot all be true, and the view accepts every one of them." In the named view `telemetry` the second sentence names the assignment alone, and reads "which is in a conflict" for "each of which is in a conflict". The line has a bar in `--no` at its left, as the line of a contradiction has.

The page takes each line from the core's view at the position: the claim's premises and its conclusion, the `sign` actions on it and their keys, and the sets of the accepted claims, the contested claims, the premises of contradictions, and the claims set aside. It reads no sentence to choose a line, and it computes no distance, no load, and no time, so the word "reach" in a line is the kind under which the page found the statement. What a reader checks in a step is in [the steps](#the-steps) of this page and in no line of the notes.

The page opens in the log's order, and the choice of the order beside the timeline gives the order of derivation, which puts each premise before the claims that rest on it, and a conclusion directly before the first claim that concludes it, so each position is a state that a log can have. In the log's order and in the named view `default`:

- At the action that writes px-41, the second line reads "A report of a position, written by the vans' telemetry:", and the line reads "Accepted: the view counts the sign of the vans' telemetry on the report, so the dispatch counts the report."
- At the action that writes px-57, the notes give the one sentence "The clinic is 12 km east of the depot." as "A statement, written by the fleet's planner:", a token of the sentence stands in the row above the map, and the line reads "Proposed, not yet accepted: no key that this view trusts signed the statement. It has the sign of the fleet's planner." At the action that writes px-58, the notes list the sentences of px-1 and px-3 under "From" and the sentence of px-57 under "it follows that", the map rings a stroke of the depot's cross and a stroke of the clinic's, and the line reads "Proposed, not yet proved: no key that this view trusts has signed the step."
- At the `sign` of the rules of dispatch on px-58, the second line reads "A step that the fleet's planner wrote, proved by the rules of dispatch:", and the line reads "It holds here: the rules of dispatch proved the step, and the view accepts the 2 premises of the step, so the dispatch counts the conclusion."
- At the `sign` of the rules of dispatch on px-158, the notes list its two sentences under "These cannot all be true:", each with the glyph ⊥, and the line reads "A conflict: the rules of dispatch proved that the 2 sentences of this NOT cannot all be true, and the view accepts every one of them. The dispatch as this view reads it is in a contradiction." The same action in the named view `telemetry` reads "Refuted", with the sentence of px-157.

## The second fleet

[`examples/fleet-2/claims`](../examples/fleet-2/claims) states three courier drones, Tern, Gull, and Skua, over the Saltmarsh estuary on 9 June 2027, with four places, three deliveries, reports at 10:00 and 10:20, and three rules: reach, a window at 60 km an hour, and cover. Its statements are [SMT-LIB](35-smt-lib.md), each with one sentence of English, and the machine `smt-decides` proves each claim with premises with z3: the second fleet is not in the form of the fleet, and its rule of cover is one statement over every drone, place, and minute. Its machines are its own and their names are of its own trade, the estuary chart, the flight manual, the hangar log, the courier orders, the drones' telemetry, the coast radar, and the dispatcher. The fleet's planner writes every claim with the key `planner`, and <a href="../../logs/fleet-2.txt">the log of the built store</a> is on the site. The page finds its statements by [the logic kit](36-logic-kit.md)'s relations, such as `east-1`, `at-2`, and `range-2`, and names each statement that asserts no ground equation by a word that the symbols it uses select. Two things of its day differ from the fleet's:

- The telemetry places Skua at the farm at 10:20 and the coast radar places it at the base, px-53. The coast radar is assigned its own report alone, so neither source runs on the other's report, and px-54 is the NOT of the two reports.
- The dispatcher sends Gull from the base to the ferry at 10:20, px-55, and the ferry's window closes at 10:25. px-59 is the claim that the ferry is covered, px-60 is the NOT of the assignment under the rule of the window, and px-61 is the plan.

Its two named views, `default` and `telemetry`, each have the goal px-61. Neither trusts the planner's key. The named view `default` trusts the keys of the eight machines. The named view `telemetry` trusts every machine but the coast radar, so it shows the flights as the drones' telemetry reports them, without the radar's report of Skua.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. Two tests of `machines-tests/tests/fleet.rs` read the fleet, and no test reads the second fleet or draws the page:

- `the_rules_of_dispatch_prove_one_use_of_each_form_and_no_other_claim` runs the machine on 18 claims that it proves, one or more of each of the sixteen forms, and on 21 that it does not prove: a difference by another figure or to the other side, a square without its rule or of another sum, a whole number of kilometres whose square is too small, a reach past the range or from another place, another sum of loads, room for a load over what the van carries and no room for a load under it, room without its rule, a drive of other minutes, an arrival at another time, an arrival after the window, maintenance before the window, a cover with a sentence of another van, a plan with a delivery left, two vans at two places, two vans with two deliveries, a van sent with room, and a statement without premises.
- `the_file_claims_covers_five_deliveries_by_small_steps_and_keeps_three_contradictions` runs the file `claims` in a copy of the example's folder. It reads that the named view `default` accepts each claim with premises, that the plan is that view's goal and is accepted, that each statement of the store is a premise of a claim or is the goal, and that the view's contradictions are the seven sentences of the three NOTs. It reads that the named view `telemetry` accepts the plan, does not accept the report of Wren at the bakery, and reads the five sentences of the other two NOTs as its contradictions.
