# The drone

The drone is an example store of a configurator: the parts of a small camera drone with their figures, the rules that join the figures, the parts that two designers chose, and what follows from each choice, with each step proved by z3 through `smt-decides`. [`examples/drone/claims`](../examples/drone/claims) is the example's store: one file of `praxis` commands that calls no model. A reader with `praxis` installed runs the file line by line in a copy of the folder `examples/drone`, which contains the example's five machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. <a href="../../logs/drone.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. `make site` also copies into the site, as plain text, each file that writes the claims: <a href="../../sources/drone/claims.txt">`examples/drone/claims`</a> and <a href="../../sources/drone-2/claims.txt">`examples/drone-2/claims`</a>. The page `airframe` of [the examples' application](23-web-interface.md#the-examples-application), which [the airframe](23-web-interface.md#the-airframe) describes, draws the drone from above to scale from the parts chosen.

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

The page `airframe` is this example's own: its source is [`examples/drone/airframe.rs`](../examples/drone/airframe.rs) with its sheet `airframe.css`, beside the file `claims`, and no program of Praxis contains it. [The airframe](23-web-interface.md#the-airframe) draws the drone from above at one scale: each arm as long as its frame states, a disc at each arm's end as wide as each propeller chosen, a dashed circle there as wide as the largest propeller that the frame takes, a ring for the thrust of each motor chosen with each propeller chosen, and each pack as long and as wide as its datasheet states, with its energy inside. An hour's dial round the drone draws each flight time as an arc and the brief's minutes as a needle, and four columns draw lift, current, voltage, and price as bars against their limits. A part in a contradiction is red where it sits, a red line runs through the parts that cannot all be true, and with a claim in focus the paragraph under the drone says why it is accepted or is not, in the drone's terms, and offers to set it aside, with the probe of what that would stop accepting.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. The check builds neither store, and no test reads a store's claims or its named views.
