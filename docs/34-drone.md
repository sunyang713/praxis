# The drone

The drone is an example store of a configurator in which every statement is one bare sentence of English and every step is one use of one rule. Seven keys sign its claims: the suppliers sign the figures of the parts, the client the brief, the engineer the rules of the handbook, each of two designers a choice of parts, the bench test one measured figure, and the drone's builder each figure that follows, each step, and each NOT. The machine `rules-of-the-handbook` of the example's folder proves a step by reading the forms of its sentences, and it proves only one carrying of a figure from a part to the drone, one sum, one product, one quotient, or one comparison of a figure with a limit. The store calls no solver, asks no model, and fetches no package. [`examples/drone/claims`](../examples/drone/claims) is the whole store: one file of `praxis` commands, which one rule of the root `Makefile` runs in a copy of the folder `examples/drone` before it runs `praxis verify` on the store. <a href="../../logs/drone.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. The page `airframe` of [the examples' application](23-web-interface.md#the-examples-application), which [the airframe](23-web-interface.md#the-airframe) describes, draws the drone from above.

The parts, their figures, and the briefs of both drones are invented for the examples.

## The store

| Key | Name in the view | Claims |
|---|---|---|
| `suppliers` | the suppliers | px-1 to px-29, the figures of eight parts |
| `client` | the client | px-30, px-31, and px-32, the brief |
| `engineer` | the engineer | px-33 to px-44, the twelve rules of the handbook |
| `lead` | the lead designer | px-51 to px-57, a part for each of the seven slots |
| `second` | the second designer | px-156, the 6S pack for the battery, and a `sign` of exit 0 on each of the lead designer's six other choices |
| `bench` | the bench test | px-201, the thrust that it measured |
| `builder` | the drone's builder | The six goals px-45 to px-50, and each figure, each step, and each NOT from px-58 on |

A statement has one of eight forms, and the machine and the page know a statement by its form.

| Form | Example |
|---|---|
| A figure of a part | "The 5-inch frame weighs 110 g." |
| A figure of a motor with a propeller | "The 2004 1700 kV motor with the 5-inch tri-blade propeller gives 450 g of thrust at full throttle." |
| A choice of a part | "The drone's battery is the 4S 1500 mAh pack." |
| A request of the client | "The client asks for at least 12 minutes of flight." |
| A rule of the handbook | "One motor with its propeller weighs the mass of the motor plus the mass of the propeller." |
| A figure of the drone | "The drone's battery weighs 175 g.", "The mass budget comes to 226 g after the motors and propellers.", "The drone's all-up mass is 480 g." |
| A goal | "The drone flies for at least the minutes that the client asks for." |
| The denial of a goal | "The drone flies for less than the minutes that the client asks for." |

The six goals are the client's three, that the full thrust is at least the client's multiple of the all-up mass, that the drone flies for at least the minutes asked for, and that the parts cost at most the budget, and the handbook's three, that the battery's full voltage is at most the voltage for which the motors are rated, that the peak current is at most the current that the battery gives without a pause, and that the propellers are at most as wide as the largest propeller that the frame takes. No key that a view trusts signs a goal: a goal is accepted where a step concludes it from accepted figures.

| Claims | What they are |
|---|---|
| px-58 to px-155 | The lead designer's drone: 46 figures, each directly before the step that concludes it, five steps that conclude a goal, and the NOT px-141 |
| px-156 to px-200 | The second designer's drone: the choice px-156, 13 figures with their steps, four steps that conclude a goal, and 14 NOTs |
| px-201 to px-210 | The bench test: its figure px-201, two figures with their steps, two steps that conclude the goal of the lift, and three NOTs |

The store has 210 claims: 120 statements and 90 claims with premises, of which 72 have a conclusion and 18 are NOTs. A step has two or three premises, and a NOT has two. Its log has 306 actions: the 210 that write the claims, the 90 `sign` actions of the rules of the handbook, and the six `sign` actions of the second designer.

### The lead designer's drone

Each figure of the drone follows by one step, and each figure between is a statement of its own.

1. A figure of a part and the choice of the part give the figure of the drone's slot: "The drone's frame is the 5-inch frame." and "The 5-inch frame has 4 arms." give "The drone's frame has 4 arms.". A figure of a motor with a propeller and the two choices give the figure of each of the drone's motors with its propeller. The store has 24 such steps for the lead designer's parts.
2. The full thrust is 450 g times 4 arms, 1800 g, and the peak current is 14 A times 4, 56 A.
3. The all-up mass is seven steps: 25 g plus 4 g is 29 g for one motor with its propeller, 29 g times 4 is 116 g for the motors and propellers, and the mass budget adds one figure to the sum before it: 110 g plus 116 g is 226 g, then 244 g after the flight controller, 276 g after the camera, 305 g after the payload, and 480 g with the battery.
4. The price is the same seven steps: 22 dollars, 88 dollars, and the price list of 138, 208, 358, 448, and 483 dollars.
5. The flight time is four steps: 480 g divided by 5 g for each watt is 96 W in a hover, 80 percent of 22.2 Wh is 17.76 Wh, 17.76 Wh is 1065.6 watt-minutes, and 1065.6 watt-minutes divided by 96 W is 11.1 minutes.
6. The client's multiple, 2, times 480 g is the thrust that the client asks for, 960 g.
7. Six comparisons end the chain. Five conclude a goal: 1800 g is at least 960 g, 483 dollars is at most 500 dollars, 16.8 V is at most 16.8 V, 56 A is at most 75 A, and 5 inches is at most 5.1 inches. The sixth concludes a denial: from "The drone flies for 11.1 minutes." and "The client asks for at least 12 minutes of flight." the step px-140 concludes px-139, "The drone flies for less than the minutes that the client asks for.", and the NOT px-141 says that the goal px-46 and px-139 cannot both be true.

### The second designer's drone and the bench test

The second designer keeps six of the lead designer's parts, by a `sign` of exit 0 on each of those choices, and chooses the 6S 1300 mAh pack. Thirteen figures follow as the lead designer's do: the battery's 215 g, 48 dollars, 25.2 V, 58.5 A, and 28.86 Wh, an all-up mass of 520 g, a price of 496 dollars, 104 W in a hover, 23.088 Wh, 1385.28 watt-minutes, 13.32 minutes of flight, a thrust of 1040 g that the client asks for, and px-194, "The battery's full voltage is more than the voltage for which the motors are rated.", from 25.2 V and 16.8 V. Four steps conclude the goals of the lift, of the flight time, of the price, and of the current, and the NOT px-196 says that the goal of the voltage and px-194 cannot both be true. So each drone meets five of the six goals: the lead designer's fails the flight time, and the second designer's fails the voltage.

The NOT px-157 says that the two choices of the battery cannot both be true, and twelve NOTs say the same of the two values of each figure that the two packs give: the battery's five figures, the all-up mass, the price, the power in a hover, the two figures of the energy, the flight time, and the thrust asked for.

The bench test signs px-201, 410 g of thrust from the motor with the propeller, where the suppliers sign 450 g, px-11. Two figures follow, 410 g for each of the drone's motors and a full thrust of 1640 g, and two steps conclude the goal of the lift from 1640 g and each of the two thrusts asked for. Three NOTs say that 450 g and 410 g, and each of the two pairs of figures that follow from them, cannot both be true.

### The views

The store has two named views, `default` and `second`, each with the six goals and with nothing set aside. Both trust the keys of the suppliers, the client, the engineer, and the machine, and neither trusts the builder's key or the bench test's. `default` trusts the lead designer's key, and `second` the second designer's.

| View | What it accepts |
|---|---|
| `default` | The lead designer's drone and five goals, with no contradiction. The goal of the flight time is refuted: the view accepts px-139 and the NOT px-141. Each figure of the 6S pack and the bench test's 410 g are refuted in the same way, each by the NOT that joins it to the figure that the view accepts |
| `second` | The second designer's drone and five goals, with no contradiction. The goal of the voltage is refuted: the view accepts px-194 and the NOT px-196 |
| A view that trusts both designers | Both drones and all six goals, and a contradiction: the two choices of the battery, each pair of figures, the goal of the flight time with px-139, and the goal of the voltage with px-194 |
| A view that trusts the bench test as well | The contradiction of 450 g and 410 g, and of the figures that follow from each |

### What the machine's text holds

A rule of the handbook that defines a figure is a statement of the store and a premise of each step that uses it, so a reader reads the rule beside the figures. Five rules are in the machine's text and in no statement, as the rule that a seat of a round table is beside two seats is in [the wedding table's machine](42-wedding.md#the-machine):

- A figure of a part is the figure of the drone's slot for which the part is chosen.
- A figure has one value.
- A slot has one part.
- A goal's sentence states its own comparison, so a step of a comparison has the figure and the limit as its premises and no rule.
- The order of the mass budget and of the price list. The rule's sentence lists the six figures in order, and the machine has the same order in its text, which no test compares with the sentence.

An earlier text of this store stated each step in SMT-LIB and had z3 decide it. Four things that it left out are statements here. The failure of the flight time is the accepted statement px-139 with the NOT px-141. The two choices of the battery are the premises of the NOT px-157, and each pair of figures that they give is the pair of premises of a NOT. The bench test's 410 g is the claim px-201. Each rule of the handbook is a premise of a step, and each statement of the store is a premise or a conclusion of some claim. The earlier text also stated how far each arm holds its motor from the frame's centre and how long and how wide each pack is. No step used those five figures, so this text states none of them, and the page draws each arm and each pack at a size of its own.

The store has no proof by refutation: each denial of a goal follows by one comparison of two accepted figures, so no step rests on a NOT.

## The machine

`rules-of-the-handbook` is a Python script, [`examples/drone/machines/rules-of-the-handbook`](../examples/drone/machines/rules-of-the-handbook), that imports the standard library alone. It reads the premises and the conclusion of one claim and nothing else of the store, knows each sentence by its form and each rule, goal, and denial by its whole text, and computes with exact fractions. It proves a claim of eight forms.

| Form | Premises | Conclusion |
|---|---|---|
| A figure of a slot | The choice of a part for a slot and a figure of that part | The same figure of the drone's slot |
| A figure of each motor with its propeller | The choices of the motors and of the propellers and a figure of that motor with that propeller | The same figure of each of the drone's motors with its propeller |
| A rule of the handbook | The rule and the one or two figures that it names | The figure that the rule defines: their sum, their product, or their quotient, or the product of the one figure and the number in the rule's sentence |
| The thrust asked for | The client's multiple and the all-up mass | Their product |
| A comparison | A figure and its limit | The goal where the figure is within the limit, and the denial of the goal where it is not |
| Two values | Two statements of one figure with different values | None |
| Two parts | Two choices of different parts for one slot | None |
| A goal and its denial | A goal and the denial of that goal | None |

The machine exits 1 on every other claim: a statement without premises, a claim with a sentence of another form, a sum that its figures do not have, a sum of the budget that leaves a figure of the list out, and a product from a figure of a part, which is two steps. It proves a NOT whatever key signed its premises.

## The second drone

[`examples/drone-2/claims`](../examples/drone-2/claims) states a mapping hexacopter with the same keys, the same forms of sentence, the same twelve rules, the same six goals, and the same machine: the 680 mm hexacopter frame, with 6 arms, that takes propellers of at most 14 inches, the 4114 400 kV motor, a 13-inch and a 15-inch carbon propeller, the 6S 10000 mAh pack, the hexacopter autopilot, the 24 MP mapping camera, and the multispectral sensor, with a brief of 2 times the mass, 30 minutes, and 2700 dollars. Its 30 figures of the parts are px-1 to px-30, its goals px-46 to px-51, and the lead designer's choices px-52 to px-58. <a href="../../logs/drone-2.txt">The log of the built store</a> is on the site.

The lead designer's 13-inch propellers give an all-up mass of 3240 g, a price of 2602 dollars, 360 W in a hover, and 29.6 minutes of flight, so the goal of the flight time is refuted by px-140 and the NOT px-142, and the other five goals follow. The second designer keeps the other six parts and chooses the 15-inch propellers, px-157. The propellers come early in the mass budget and in the price list, so 25 figures follow, each joined to the lead designer's figure by a NOT: 3270 g, 2650 dollars, 300 W, and 35.52 minutes among them. Four steps conclude the goals of the lift, of the flight time, of the price, and of the current, and px-238, "The propellers are wider than the largest propeller that the frame takes.", follows from 15 inches and 14 inches, with the NOT px-240 over the goal of the propellers. The bench test signs px-241, 205 Wh in the pack where the suppliers sign 222 Wh, and four figures follow: 205 Wh for the drone's battery, 164 Wh, 9840 watt-minutes, and, on the second designer's 300 W, 32.8 minutes of flight, from which a step concludes the goal of the flight time.

The store has 256 claims, 136 statements and 120 claims with premises, and its log has 382 actions. Its two named views differ as the first drone's do. The store states no flight time of the lead designer's hexacopter by the bench test's figure: 9840 watt-minutes divided by 360 W is 27 and a third minutes, which no figure of the store's form states, since a figure is a whole number or a decimal.

## The airframe

The page `airframe` is this example's own: its source is [`examples/drone/airframe.rs`](../examples/drone/airframe.rs) with its sheet `airframe.css`, beside the file `claims`, and no program of Praxis contains it. [The airframe](23-web-interface.md#the-airframe) draws the drone from above: the arms of each frame chosen, a disc at each arm's end as wide as each propeller chosen, a dashed circle there as wide as the largest propeller that the frame takes, a ring for the thrust of each motor chosen with each propeller chosen, and each pack with its energy inside. An hour's dial round the drone draws each flight time as an arc and the client's minutes as a needle, and four columns draw lift, current, voltage, and price as bars against their limits. A part in a contradiction is red where it sits, and a red line runs through the claims that cannot all be true. Each rule of the handbook is a chip with the sign § and a word, such as `§ mass`. The notes at the left of the drone give [the account of a step](#the-account-of-a-step), and on the drawing a ring marks each claim that the account lists: a ring 3 px wide the claim of the action at the position, a ring 2 px wide each premise of its step, and a double ring the step's conclusion. A statement of the step that the airframe draws nowhere else, such as the mass of a part, is a rounded token in a tray under the dial for as long as the step is the subject.

The page finds each statement by its whole sentence. The file [`examples/drone/render`](../examples/drone/render) names the page and gives it the names of the eight parts, as `part-1 5-inch frame`, and the figures to try, each under the word of its unit, as `gram-16 480` and `minute-2 11.1`. The page writes a sentence from a form, a name, and a figure, and a statement with that whole text is the choice, the figure, or the request that the form names. It writes each rule, each goal, and each denial whole. It parses no statement, and a statement whose figure the file does not list has no mark. The second drone's folder has a file of its own.

### The account of a step

The notes say what the action at the position did. With a claim in focus, they say the same of the claim in focus. They have eight parts, from the top.

1. The position, as "Step 96 of 306".
2. The kind of the claim and the key of the action, as "A step that the drone's builder wrote, proved by the rules of the handbook:". The key has the name that the view's file gives it. The first action on a claim reads "written by". A later `sign` of a key of a `machine` line of the view's file reads "proved by" for exit 0 and "not proved by" for exit 1, and a later `sign` of another key reads "signed by" or "refused by". With a claim in focus, the line names each key that signed the claim in the log at the position, in the same words.
3. The sentences of the claim, each whole, and each a button that puts its statement in focus. Before each sentence is the glyph of its statement's state at the position: ✓ for accepted, ○ for not accepted, ⊥ for a contradiction, ⊖ for set aside, ± for contested, and · for a statement that the log does not hold at the position. A statement is its one sentence. Where a step in the log at the position concludes the statement, the premises of one such step follow under the words "which a step concludes from": the first step that the view accepts with each of its premises, or else the first of the log. A step is its premises under "From" and its conclusion under "it follows that". A NOT is its premises under "These cannot all be true:".
4. One line that says what the view answers about the claim at the position.
5. With an accepted claim in focus, a line that counts the other claims that would stop being accepted if the claim were set aside. The probe of that change gives the count, and a notched corner marks each of them on the drawing.
6. Where the subject is the choice of a part or a figure of a part, the part's name and a button for each figure of the part.
7. A button that sets the subject aside or restores it, and a button for each step that concludes the subject and for each NOT that names it.
8. The legend: twelve marks, each drawn as the airframe draws it, with two to five words, and three sentences that say what the dial and a column draw and what a press does.

The page chooses the kind of a claim from the claim's premises and conclusion, from the form under which it found the statement, and from the view's goals.

| The claim | Its kind |
|---|---|
| A statement with the sentence of a choice | "A choice of a part" |
| A statement with the sentence of a figure of a part, or of a motor with a propeller | "A figure of a part" |
| A statement with the sentence of the client's multiple, of the thrust asked for, of the minutes asked for, or of the budget | "A request of the client" |
| A statement with the sentence of the denial of a goal | "A failure of a goal" |
| A statement with the sentence of another figure | "A figure of the drone" |
| A statement that the page finds as no figure and that is a goal of the view | "A goal" |
| Any other statement | "A rule" |
| A claim with premises and a conclusion | "A step" |
| A claim with premises and no conclusion | "A NOT" |

The line of the fourth part is one of these, with the names, the counts, and the sentences of the store in the places of the examples. For a statement the page takes the first row of the table that holds, and it writes the noun of the statement's kind where the examples write "the figure", "the choice", or "the goal".

| The claim | What the view answers at the position | The line |
|---|---|---|
| A statement | It is in the view's contradiction | "A contradiction: this view accepts the choice and “The drone's battery is the 6S 1300 mAh pack.”, and a NOT that the rules of the handbook proved says that the two cannot both be true." |
| A statement | It is accepted, and a trusted key signed exit 0 on it | "Accepted: the suppliers signed the figure, and this view trusts that key." |
| A statement | It is accepted, and no trusted key signed exit 0 on it | "Follows: this view accepts every premise of a step that the rules of the handbook proved, and the step concludes the figure." |
| A statement | It is not accepted, and it is the one premise that is not accepted of an accepted NOT | "Refuted: this view accepts “The drone flies for less than the minutes that the client asks for.”, and a NOT that the rules of the handbook proved says that the two cannot both be true." |
| A statement | It is not accepted, and an accepted step concludes it | "Not accepted: a step that the rules of the handbook proved concludes the figure, and this view does not accept 1 of the step's 3 premises." |
| A statement | It is not accepted, and a step that no trusted key signed concludes it | "Not accepted: a step concludes the figure, and no key that this view trusts has proved the step." |
| A statement | It is not accepted, and no step concludes it | "Not accepted: the drone's builder signed the figure, and this view does not trust that key." |
| A step | It is accepted, and each of its premises is accepted | "The rules of the handbook proved the step, and this view accepts all 3 premises, so it accepts the conclusion." |
| A step | It is accepted, and a premise is not accepted | "The rules of the handbook proved the step. The conclusion follows once this view accepts every premise: here it does not accept 1 of the 3." |
| A step | It is not accepted, and no trusted key signed it | "Stated, not yet proved: no key that this view trusts has proved the step." |
| A NOT | It is accepted, and each of its premises is accepted | "A contradiction: this view accepts both sentences, and the NOT that the rules of the handbook proved says that they cannot all be true." |
| A NOT | It is accepted, and one of its premises is not accepted | "Refuted: this view accepts every other sentence of the NOT that the rules of the handbook proved, so “The drone's battery is the 6S 1300 mAh pack.” cannot be true here." |

The page has a line as well for each case that the table leaves out: a contested claim, a claim that is set aside, a claim that the log does not hold at the position, a claim on which a trusted key signed exit 1, a step whose conclusion is set aside, and a NOT of which two or more premises are not accepted or on which no trusted key signed.

The page takes each line from the core's view at the position: the claim's premises and its conclusion, the `sign` actions on it and their keys, and the sets of the accepted claims, the contested claims, the claims in a contradiction, and the claims set aside. It reads no sentence to choose a line, names a key by the name that the view's file gives it, and reads no name out of a statement. "Refuted" says that the view accepts a NOT and each of its premises but one, and "follows" says that the view accepts a step and each of its premises.

### Reading the store on the page

In the named view `default`, the notes read as follows at six actions of the log.

- At the action that writes px-1, the notes say "A figure of a part, written by the suppliers:" and "Accepted: the suppliers signed the figure, and this view trusts that key." The airframe draws no mass, so the tray shows the figure as a token with the ring of the action at the position: `110 g`, and `frame 110 g` at each position at which the view accepts the choice of the 5-inch frame.
- At the action that writes px-58, "The drone's frame has 4 arms.", the notes say "A figure of the drone, written by the drone's builder:" and "Not accepted: the drone's builder signed the figure, and this view does not trust that key." At the `sign` of the rules of the handbook on the step px-59, the notes list the choice of the frame and "The 5-inch frame has 4 arms." under "From" and px-58 under "it follows that", and say "The rules of the handbook proved the step, and this view accepts both premises, so it accepts the conclusion." On the drawing a ring marks the frame's arms and its chip, and the tray shows `frame 4 arms` with a ring and `4 frame arms` with a double ring.
- At the `sign` of the rules of the handbook on px-63, the notes list three sentences under "From", the rule of the full thrust, the 450 g of each of the drone's motors with its propeller, and the frame's 4 arms, and under "it follows that" the sentence "The drone's full thrust is 1800 g." A reader checks the step by multiplying 450 by 4. A ring marks the chip `§ thrust`, and a double ring marks the bar of 1800 g in the column `lift`.
- At the `sign` of the rules of the handbook on px-95, the last step of the mass budget, the notes list the rule of the budget, "The mass budget comes to 305 g after the payload.", and "The drone's battery weighs 175 g." under "From", and "The drone's all-up mass is 480 g." under "it follows that". The sum is 305 + 175 = 480, and the six steps before it state each sum between.
- At the `sign` of the rules of the handbook on px-140, the notes list "The drone flies for 11.1 minutes." and "The client asks for at least 12 minutes of flight." under "From" and px-139 under "it follows that". At the `sign` on the NOT px-141 they say "Refuted: this view accepts every other sentence of the NOT that the rules of the handbook proved, so “The drone flies for at least the minutes that the client asks for.” cannot be true here.", and with the goal in focus they say "Refuted: this view accepts “The drone flies for less than the minutes that the client asks for.”, and a NOT that the rules of the handbook proved says that the two cannot both be true."
- At the `sign` of the rules of the handbook on the NOT px-157, the notes list the two choices of the battery under "These cannot all be true:" and say "Refuted: this view accepts every other sentence of the NOT that the rules of the handbook proved, so “The drone's battery is the 6S 1300 mAh pack.” cannot be true here." In a view that trusts both designers they say "A contradiction: this view accepts both sentences, and the NOT that the rules of the handbook proved says that they cannot all be true.", and the line of the NOT is red between the two packs.

A reader checks each step from its sentences: a step has two or three premises and one operation. Two things remain for the reader. The page shows a step and does not say by which of the machine's eight forms the machine proved it. The file `render` lists the figures that the page tries, so the page draws a figure of a new claim only after a line of the file lists it.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. Three tests of `machines-tests/tests/drone.rs` read the example:

- `the_rules_of_the_handbook_prove_one_use_of_one_rule_and_no_other_claim` runs the machine on 17 claims that it proves, one or more of each of its eight forms, and on 13 that it does not prove, among them a figure of a slot from a choice of another part, a sum that the figures do not have, a sum of the budget out of order, a product from a figure of a part, a goal that the figures do not meet, a NOT of one value written twice, and a statement without premises.
- `the_second_drone_has_the_rules_of_the_first` reads that the two folders have one text of the machine.
- `the_files_claims_build_the_two_drones_and_the_rules_prove_each_step` runs each file `claims` in a copy of its folder. It reads that each statement is a premise or a conclusion of some claim, that the named view `default` accepts each claim with premises, that neither named view reads a contradiction, and that each named view accepts five goals and not the sixth. It has `examples-wui --scene` draw the airframe of each store at the end of the log and reads the position, a flight time, a rule's chip, and the chip of the goal of the propellers. In a view of the first drone that trusts both designers, it reads the two choices of the battery and the two all-up masses in a contradiction, and with the bench test trusted as well, the four figures of the thrust.
