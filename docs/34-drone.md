# The drone

The drone is an example store of a configurator: the parts of a small camera drone with their figures, the rules that join the figures, the parts that two designers chose, and what follows from each choice, with each step proved by z3 through `smt-decides`. [`examples/drone/claims`](../examples/drone/claims) is the example's store: one file of `praxis` commands that calls no model. A reader with `praxis` installed runs the file line by line in a copy of the folder `examples/drone`, which contains the example's five machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. <a href="../../logs/drone.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. The page `airframe` of [the examples' application](23-web-interface.md#the-examples-application), which [the airframe](23-web-interface.md#the-airframe) describes, draws the drone from above to scale from the parts chosen.

The parts, their figures, and the briefs of both drones are invented for the examples.

## The store

Every statement is SMT-LIB with its English as its first line, so [the logic kit](36-logic-kit.md) relates each statement to its symbols and its values: `(assert (= (mass |the 5-inch frame|) 110))` relates to `the 5-inch frame` by `mass-1` and to `110` by `mass`, and `(assert (= battery |the 4S 1500 mAh pack|))` relates to `the 4S 1500 mAh pack` by `battery`.

| Claims | What they state | Assigned to |
|---|---|---|
| px-1 to px-34 | The figures of eight parts, one figure to a statement: the 5-inch frame, the 2004 1700 kV motor, the 5-inch tri-blade propeller, the 4S 1500 mAh pack, the 6S 1300 mAh pack, the F4 flight stack, the HD camera, and the gas sensor, with their masses and prices, the frame's 4 arms of 110 mm and its largest propeller of 5.1 inches, the motor's rating of 16.8 V, the propeller's 5 inches, the thrust, the current, and the grams for each watt of the motor with the propeller, and each pack's voltage, current, energy, length, and width | the suppliers' datasheets, `machines/datasheets` |
| px-35 to px-37 | The client's brief: a full thrust of at least 2 times the all-up mass, at least 12 minutes of flight, and a budget of 500 dollars for the parts | the client's brief, `machines/brief` |
| px-38 to px-40 | The view's three goals: the full thrust is at least the brief's multiple of the all-up mass, the drone flies for at least the brief's minutes, and the parts cost at most the budget | nothing: each follows or does not |
| px-41 to px-49 | The engineer's handbook: the all-up mass, the price, the full thrust, the peak current, the power in a hover, and the flight time from the parts' figures, and the battery's voltage against the motors' rating, the peak current against the battery's limit, and the propeller against the frame | the engineer's handbook, `machines/handbook` |
| px-50 to px-56 | The lead designer's choice of a part for each of the seven slots: frame, motors, propellers, battery, flight controller, camera, and payload | the designer's choice, `machines/designer` |
| px-57 to px-62 | What follows from those choices: 1800 g of full thrust, 56 A of peak current, 480 g all up, 483 dollars, 96 W in a hover, and 11.1 minutes of flight | nothing: each follows from its step |
| px-63 to px-71 | The steps to those six figures and to the three goals | the z3 solver, `smt-decides` |
| px-72 | The second designer's choice of the 6S 1300 mAh pack for the battery | the designer's choice |
| px-73 to px-76 | What follows from the 6S pack: 520 g all up, 496 dollars, 104 W in a hover, and 13.32 minutes of flight | nothing: each follows from its step |
| px-77 to px-83 | The steps to those four figures and to the three goals | the z3 solver |
| px-84 and px-85 | Two NOTs: the battery is not both packs, and the 6S pack's 25.2 V is not at most the motors' rating of 16.8 V | the z3 solver |

The drone's builder writes every claim with the key `builder`. px-71 is the step from 11.1 minutes to the flight goal, and the brief asks for 12 minutes. The bench test, `machines/bench`, is assigned px-12, the motor's 450 g of thrust with the propeller, which the datasheets are assigned as well. A line `praxis view name` gives each key its name, the builder's key among them.

Each of the folder's five machines proves a statement when its whole text, its line of English included, is a statement that the machine's source gives, and exits 1 on any other claim. The datasheets give the 34 figures of the parts, the brief the client's three statements, the handbook its nine rules, and the designer the eight choices of the two designers. The bench test gives one statement, the 410 g of thrust that it measured from the motor with the propeller, which the store does not hold, so the bench test exits 1 on px-12. `smt-decides` is assigned the claims with premises, the form that it checks.

The store has two named views, `default` and `datasheets`, each with the three goals px-38, px-39, and px-40, and neither sets a claim aside. Neither trusts the builder's key, so a claim that the builder writes is accepted only when a machine proves it or when it is derived. The named view `default` trusts the keys of the six machines. The named view `datasheets` trusts the keys of the datasheets, the brief, the handbook, the designer, and the z3 solver, and not the bench test's, so it shows the drone as its sources and z3 decide it, without the bench test: a claim has an `accept` there only from one of those five machines.

The statements give the drone its flight goal only on the pack that its motors cannot take: 13.32 minutes on the 6S pack, whose 25.2 V is above the motors' rating of 16.8 V, against 11.1 minutes on the 4S pack.

## The second drone

[`examples/drone-2/claims`](../examples/drone-2/claims) states a mapping hexacopter in the same vocabulary: the 680 mm hexacopter frame, with 6 arms of 340 mm, that takes propellers of at most 14 inches, the 4114 400 kV motor, a 13-inch and a 15-inch carbon propeller, the 6S 10000 mAh pack, the hexacopter autopilot, the 24 MP mapping camera, and the multispectral sensor, with a brief of 2 times the mass, 30 minutes, and 2700 dollars. Its statements give it 29.6 minutes of flight on the lead designer's 13-inch propellers and 35.52 minutes on the second designer's 15-inch propellers, and two NOTs state that the 15-inch choice cannot be true with the 13-inch choice, nor with the frame's largest propeller. Its bench test is assigned one statement, px-25, the pack's 222 Wh. Its builder writes every claim with the key `builder`, and its two named views, `default` and `datasheets`, differ as the first drone's do, each with the goals px-37, px-38, and px-39. <a href="../../logs/drone-2.txt">The log of the built store</a> is on the site.

The second drone's five machines read a claim as the first drone's do: its datasheets give its 33 figures, its brief its three statements, its handbook the same nine rules, and its designer its eight choices. Its bench test gives one statement, the 205 Wh that it measured in the pack, so it exits 1 on px-25.

## The airframe

The page `airframe` is this example's own: its source is [`examples/drone/airframe.rs`](../examples/drone/airframe.rs) with its sheet `airframe.css`, beside the file `claims`, and no program of Praxis contains it. [The airframe](23-web-interface.md#the-airframe) draws the drone from above at one scale: each arm as long as its frame states, a disc at each arm's end as wide as each propeller chosen, a dashed circle there as wide as the largest propeller that the frame takes, a ring for the thrust of each motor chosen with each propeller chosen, and each pack as long and as wide as its datasheet states, with its energy inside. An hour's dial round the drone draws each flight time as an arc and the brief's minutes as a needle, and four columns draw lift, current, voltage, and price as bars against their limits. A part in a contradiction is red where it sits, and a red line runs through the parts that cannot all be true. Each handbook rule that no column and no dial draws is a chip with the sign § and a word, such as `§ mass`. The notes at the left of the drone give [the account of a step](#the-account-of-a-step), and on the drawing a ring marks each claim that the account lists: a ring 3 px wide the claim of the action at the position, a ring 2 px wide each premise of its step, and a double ring the step's conclusion. A statement of the step that the airframe draws nowhere else, such as the mass of a part, is a rounded token in a tray under the dial for as long as the step is the subject.

### The account of a step

The notes say what the action at the position did. With a claim in focus, they say the same of the claim in focus. They have eight parts, from the top.

1. The position, as "Step 96 of 158". The log of the drone has 158 actions: the 85 with which the builder writes the claims, the 54 `sign` actions of the datasheets, the brief, the handbook, and the designer's choice, the 18 `sign` actions of the z3 solver, and the one `sign` of the bench test.
2. The kind of the claim and the key of the action, as "A figure of a part that the drone's builder wrote, proved by the suppliers' datasheets:". The key has the name that the view's file gives it. The first action on a claim reads "written by". A later `sign` of a key of a `machine` line of the view's file reads "proved by" for exit 0 and "not proved by" for exit 1, and a later `sign` of another key reads "signed by" or "refused by". With a claim in focus, the line names each key that signed the claim in the log at the position, in the same words.
3. The sentences of the claim, each whole, and each a button that puts its statement in focus. Before each sentence is the glyph of its statement's state at the position: ✓ for accepted, ○ for not accepted, ⊥ for a contradiction, ⊖ for set aside, ± for contested, and · for a statement that the log does not hold at the position. A statement is its one sentence. Where a step in the log at the position concludes the statement, the premises of one such step follow under the words "which a step concludes from": the first step that the view accepts with each of its premises, or else the first of the log. A step is its premises under "From" and its conclusion under "it follows that". A NOT is its premises under "These cannot all be true:".
4. One line that says what the view answers about the claim at the position.
5. With an accepted claim in focus, a line that counts the other claims that would stop being accepted if the claim were set aside. The probe of that change gives the count, and a notched corner marks each of them on the drawing.
6. Where the subject is the choice of a part or a figure of a part, the part's symbol, as the logic kit's relation gives it, and a button for each figure of the part.
7. A button that sets the subject aside or restores it, and a button for each step that concludes the subject and for each NOT that names it.
8. The legend: twelve marks, each drawn as the airframe draws it, with two to five words, and three sentences that say what the dial and a column draw and what a press does.

The page chooses the kind of a claim from the claim's premises and conclusion, from the logic kit's relations, and from the view's goals.

| The claim | Its kind |
|---|---|
| A statement of the relation of a slot, such as `battery` | "A choice of a part" |
| A statement that relates to a part by a relation such as `mass-1` | "A figure of a part" |
| A statement of `lift-ratio`, `minutes-wanted`, or `budget` | "A request of the client" |
| A statement of another ground equation, such as `all-up-mass` | "A figure of the drone" |
| A statement that asserts no ground equation and is a goal of the view | "A goal" |
| Any other statement that asserts no ground equation | "A rule" |
| A claim with premises and a conclusion | "A step" |
| A claim with premises and no conclusion | "A NOT" |

The line of the fourth part is one of these, with the names, the counts, and the sentences of the store in the places of the examples. For a statement the page takes the first row of the table that holds, and it writes the noun of the statement's kind where the examples write "the figure", "the choice", or "the goal".

| The claim | What the view answers at the position | The line |
|---|---|---|
| A statement | It is in the view's contradiction | "A contradiction: this view accepts the choice with “The 4S 1500 mAh pack weighs 175 g.”, “The 6S 1300 mAh pack weighs 215 g.”, and “The drone's battery is the 6S 1300 mAh pack.”, and a NOT that the z3 solver proved says that these cannot all be true." |
| A statement | It is accepted, and one trusted key signed exit 0 on it and another exit 1 | "Contested: the suppliers' datasheets proved the figure and the bench test did not prove it, and this view trusts each of those keys." |
| A statement | It is accepted, and a trusted key signed exit 0 on it | "Accepted: the suppliers' datasheets proved the figure, and this view trusts that key." |
| A statement | It is accepted, and no trusted key signed exit 0 on it | "Follows: this view accepts every premise of a step that the z3 solver proved, and the step concludes the figure." |
| A statement | It is not accepted, and it is the one premise that is not accepted of an accepted NOT | "Refuted: this view accepts “The 4S 1500 mAh pack weighs 175 g.”, “The 6S 1300 mAh pack weighs 215 g.”, and “The drone's battery is the 4S 1500 mAh pack.”, and a NOT that the z3 solver proved says that these and the choice cannot all be true." |
| A statement | It is not accepted, and a trusted key signed exit 1 on it | "Not proved: the bench test did not prove the figure, and no key that this view trusts proved it." |
| A statement | It is not accepted, and an accepted step concludes it | "Not accepted: a step that the z3 solver proved concludes the figure, and this view does not accept 1 of the step's 6 premises." |
| A statement | It is not accepted, and a step concludes it on which a trusted key signed exit 1 | "Not accepted: a step concludes the goal, and the z3 solver did not prove the step." |
| A statement | It is not accepted, and a step that no trusted key signed concludes it | "Not accepted: a step concludes the goal, and no key that this view trusts has proved the step." |
| A statement | It is not accepted, and no step concludes it | "Not accepted: the drone's builder signed the figure, and this view does not trust that key." |
| A step | It is accepted, and each of its premises is accepted | "The z3 solver proved the step, and this view accepts all 6 premises, so it accepts the conclusion." |
| A step | It is accepted, and a premise is not accepted | "The z3 solver proved the step. The conclusion follows once this view accepts every premise: here it does not accept 1 of the 6." |
| A step | It is not accepted, and a trusted key signed exit 1 on it | "Not proved: the z3 solver did not prove the step, so this view does not accept it." |
| A step | It is not accepted, and no trusted key signed it | "Stated, not yet proved: no key that this view trusts has proved the step." |
| A NOT | It is accepted, and each of its premises is accepted | "A contradiction: this view accepts all 4 sentences, and the NOT that the z3 solver proved says that they cannot all be true." |
| A NOT | It is accepted, and one of its premises is not accepted | "Refuted: this view accepts every other sentence of the NOT that the z3 solver proved, so “The drone's battery is the 6S 1300 mAh pack.” cannot be true here." |
| A NOT | It is accepted, and two or more of its premises are not accepted | "No contradiction here: this view does not accept 2 of the 4 sentences." |

The page has a line as well for each case that the table leaves out: a claim that is set aside, a claim that the log does not hold at the position, a step whose conclusion is set aside or is not in the log at the position, and a NOT on which a trusted key signed exit 1 or no trusted key signed.

The page takes each line from the core's view at the position: the claim's premises and its conclusion, the `sign` actions on it and their keys, and the sets of the accepted claims, the contested claims, the claims in a contradiction, and the claims set aside. It reads no sentence to choose a line, names a key by the name that the view's file gives it, and reads no name out of a statement. "Refuted" says that the view accepts a NOT and each of its premises but one, "not proved" says that a trusted key signed exit 1, and "follows" says that the view accepts a step and each of its premises.

### Reading the store on the page

Every statement of the store is a premise or a conclusion. The 54 premises are the statements that a machine proves by their text: the 34 figures of the datasheets, the three requests of the brief, the nine rules of the handbook, and the eight choices of the two designers. The 13 conclusions are the ten figures of the drone and the three goals, and each is accepted only where the view accepts a step that concludes it and each premise of that step. The 16 steps and the two NOTs are the claims that z3 decides. In the named view `default`, the notes read as follows at seven actions of the log.

- At the action that writes px-1, the notes say "A figure of a part, written by the drone's builder:" and "Not accepted: the drone's builder signed the figure, and this view does not trust that key." At the `sign` of the datasheets on px-1 they say "A figure of a part that the drone's builder wrote, proved by the suppliers' datasheets:" and "Accepted: the suppliers' datasheets proved the figure, and this view trusts that key." The airframe draws no mass, so the tray shows the figure as a token with the ring of the action at the position: `110 g`, and `frame 110 g` at each position at which the view accepts the choice of the 5-inch frame.
- At the `sign` of the z3 solver on px-63, the notes list six sentences under "From", the frame's 4 arms, the motor's 450 g of thrust with the propeller, the handbook's rule of the full thrust, and the choices of the frame, the motors, and the propellers, and under "it follows that" the sentence "The drone's full thrust is 1800 g." They say "The z3 solver proved the step, and this view accepts all 6 premises, so it accepts the conclusion." A reader checks the step by replacing each slot with the part chosen and multiplying 4 by 450. On the drawing a ring marks the chip `§ thrust`, the frame, the motors, the propellers, and the ring of thrust at each motor, the tray shows `frame 4 arms`, and a double ring marks the bar of 1800 g in the column `lift`.
- At the `sign` of the z3 solver on px-65, the step to the all-up mass of 480 g, the notes list 16 premises, and the tray shows the eight that the airframe draws nowhere else: `frame 110 g`, `frame 4 arms`, `motors 25 g`, `propellers 4 g`, `battery 175 g`, `controller 18 g`, `camera 32 g`, and `payload 29 g`. The sum is 110 + 4 × (25 + 4) + 175 + 18 + 32 + 29 = 480.
- At the `sign` of the z3 solver on px-71, the notes list "The client asks for at least 12 minutes of flight." and "The drone flies for 11.1 minutes." under "From" and the flight goal under "it follows that", and say "Not proved: the z3 solver did not prove the step, so this view does not accept it." With the flight goal in focus they say "Not accepted: a step concludes the goal, and the z3 solver did not prove the step."
- At the `sign` of the z3 solver on px-83, the step from 13.32 minutes on the 6S pack, the notes say "The z3 solver proved the step, and this view accepts both premises, so it accepts the conclusion.", and with the flight goal in focus they then say "Follows: this view accepts every premise of a step that the z3 solver proved, and the step concludes the goal."
- At the `sign` of the z3 solver on the NOT px-85, the notes list five sentences under "These cannot all be true:", the handbook's rule of the voltage, the choices of the 6S pack and of the motors, the pack's 25.2 V, and the motors' rating of 16.8 V, and say "A contradiction: this view accepts all 5 sentences, and the NOT that the z3 solver proved says that they cannot all be true." The line of the NOT is red and 5 px wide, from the motors' rating in the column `voltage` to the motors and the 6S pack.
- At the `sign` of the bench test on px-12, the notes say "A figure of a part that the drone's builder wrote, not proved by the bench test:" and "Contested: the suppliers' datasheets proved the figure and the bench test did not prove it, and this view trusts each of those keys."

The store leaves four things to the reader, and the page states none of them, because it computes no fact of its own.

- A step is one sentence of the propositional logic of the store, "if each of these premises, then this conclusion", and z3 decides that it is valid. Inside a step, the reader replaces a slot such as `battery` with the part that a choice names and does the step's arithmetic. The steps to the all-up mass and to the price each do seven replacements, a sum of two figures, a product by the arms, and a sum of six terms at once, and the store states none of the figures between, such as the 116 g of the four motors with their propellers.
- The handbook's rule of the flight time states the product 48 in its equation and the two figures that make it, 80 percent of the pack's energy and 60 minutes to the hour, in its English alone.
- z3 does not prove px-71, and its trace says that the premises and the denial of the flight goal can be true together. No claim of the store states that 11.1 minutes is less than 12, so the page says that the step is not proved and does not say that the goal fails on the 4S pack.
- The NOT px-84 names the two choices of the battery and the two packs' masses, 175 g and 215 g, because the store states that the two packs are different parts only by a figure in which they differ. At the end of the log both choices are accepted, so the view accepts both all-up masses, both prices, both powers in a hover, and both flight times, and no NOT joins a figure of one battery to the same figure of the other: the contradiction is marked on the two choices and the two masses, and the figures that follow from each choice are accepted.

The bench test's own figure, 410 g, is in its source and in its trace and in no claim, so the page says that the bench test did not prove the datasheet's 450 g and does not say what it measured.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. The check builds neither store, and no test reads a store's claims or its named views.
