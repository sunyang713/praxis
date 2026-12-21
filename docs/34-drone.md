# The drone

The drone is an example store of a configurator: the parts of a small camera drone with their figures, the rules that join the figures, the parts that two designers chose, and what follows from each choice, with each step proved by z3 through `smt-decides`. [`examples/drone/claims`](../examples/drone/claims) is the whole store as text, and `examples/make` builds it, with its view file beside it, and calls no model. [The web interface](23-web-interface.md) opens it on [the airframe](23-web-interface.md#the-airframe), which draws the drone from above to scale from the parts chosen.

## The store

Every statement is SMT-LIB with its English as its first line, so [the logic kit](36-logic-kit.md) relates each statement to its symbols and its values: `(assert (= (mass |the 5-inch frame|) 110))` relates to `the 5-inch frame` by `mass-1` and to `110` by `mass`, and `(assert (= battery |the 4S 1500 mAh pack|))` relates to `the 4S 1500 mAh pack` by `battery`.

| Claims | What they state | Proved by |
|---|---|---|
| px-1 to px-34 | The figures of eight parts, one figure to a statement: the 5-inch frame, the 2004 1700 kV motor, the 5-inch tri-blade propeller, the 4S 1500 mAh pack, the 6S 1300 mAh pack, the F4 flight stack, the HD camera, and the gas sensor, with their masses and prices, the frame's 4 arms of 110 mm and its largest propeller of 5.1 inches, the motor's rating of 16.8 V, the propeller's 5 inches, the thrust, the current, and the grams for each watt of the motor with the propeller, and each pack's voltage, current, energy, length, and width | the suppliers' datasheets, `machines/datasheets`, under the lead designer's key |
| px-35 to px-37 | The client's brief: a full thrust of at least 2 times the all-up mass, at least 12 minutes of flight, and a budget of 500 dollars for the parts | the client's brief, `machines/brief` |
| px-38 to px-40 | The view's three goals: the full thrust is at least the brief's multiple of the all-up mass, the drone flies for at least the brief's minutes, and the parts cost at most the budget | nothing: each follows or does not |
| px-41 to px-49 | The engineer's handbook: the all-up mass, the price, the full thrust, the peak current, the power in a hover, and the flight time from the parts' figures, and the battery's voltage against the motors' rating, the peak current against the battery's limit, and the propeller against the frame | the engineer's handbook, `machines/handbook` |
| px-50 to px-56 | The lead designer's choice of a part for each of the seven slots: frame, motors, propellers, battery, flight controller, camera, and payload | the designer's choice, `machines/designer` |
| px-57 to px-62 | What follows from those choices: 1800 g of full thrust, 56 A of peak current, 480 g all up, 483 dollars, 96 W in a hover, and 11.1 minutes of flight | nothing: each follows from its step |
| px-63 to px-71 | The steps to those six figures and to the three goals | the z3 solver, `smt-decides`, under the lead designer's key |
| px-72 | The second designer's choice of the 6S 1300 mAh pack for the battery | the designer's choice, under the second designer's key |
| px-73 to px-76 | What follows from the 6S pack: 520 g all up, 496 dollars, 104 W in a hover, and 13.32 minutes of flight | nothing: each follows from its step |
| px-77 to px-83 | The steps to those four figures and to the three goals | the z3 solver, under the second designer's key |
| px-84 and px-85 | Two NOTs: the battery is not both packs, and the 6S pack's 25.2 V is not at most the motors' rating of 16.8 V | the z3 solver, under the second designer's key |

z3 refuses px-71, the step from 11.1 minutes to the flight goal, because 11.1 is less than the 12 minutes that the brief asks for. The bench test, `machines/bench`, signs px-12, the motor's 450 g of thrust with the propeller, with exit 1 under the second designer's key, so px-12 is contested. Each machine and each key has the name that a `name` line of the text gives it. The log has 489 actions: a `claim` for each of the 85 claims, 73 `sign`s that prove or refuse, and 331 declines. After the goals, the text runs each of the six machines on each of the 64 claims that the goals need and on which the machine has no `sign`, and each machine exits 77 on each claim outside its form: the datasheets on a statement that gives no part's figure, the brief on a statement that is not the client's, the handbook on a statement that is no rule over the slots' parts, the designer on a statement that chooses no part for a slot, the bench on a statement that gives no thrust, `smt-decides` on each statement, and the other five on each claim with premises. A decline proves, refuses, and contests nothing, so the view at the end is the view at position 158, and it has no work left.

| Position | What the view accepts |
|---|---|
| 109, after the lead designer's choices | The parts, the brief, the handbook, and the seven choices; no figure of the drone follows yet, and the three goals are open |
| 133, after z3's steps on the 4S pack | The six figures of the 4S design, and the lift goal and the price goal; the flight goal stays open |
| 158, after the bench test | The figures of the 6S design and the flight goal, which follows from 13.32 minutes; the two packs and their masses, the motors and their rating, the 6S pack's voltage, and the handbook's voltage rule are in a contradiction, and px-12 is contested |
| 489, the end | The same as at 158: the 331 declines change nothing that is accepted, contested, or in a contradiction, and the view has no work left |

The drone meets its flight goal only on the pack that its motors cannot take. Setting px-72 aside ends both contradictions and stops px-39, the flight goal, and px-73 to px-76 being accepted. Setting px-53 aside ends the contradiction of the two packs and leaves the 6S pack in a contradiction with the motors.

## The second drone

[`examples/drone-2/claims`](../examples/drone-2/claims) states a mapping hexacopter in the same vocabulary: the 680 mm hexacopter frame, with 6 arms of 340 mm, that takes propellers of at most 14 inches, the 4114 400 kV motor, a 13-inch and a 15-inch carbon propeller, the 6S 10000 mAh pack, the hexacopter autopilot, the 24 MP mapping camera, and the multispectral sensor, with a brief of 2 times the mass, 30 minutes, and 2700 dollars. On the lead designer's 13-inch propellers it flies for 29.6 minutes, and z3 refuses the step to the flight goal. On the second designer's 15-inch propellers it flies for 35.52 minutes and meets all three goals, and z3 proves that the 15-inch choice cannot be true with the 13-inch choice, nor with the frame's largest propeller. The bench test contests the pack's 222 Wh. The log has 88 claims and 509 actions, 347 of them the declines of the six machines on the 67 claims that its goals need; its bench test declines each statement but a pack's energy.

## The airframe

[The airframe](23-web-interface.md#the-airframe) is the drone's own view. It draws the drone from above at one scale: each arm as long as its frame states, a disc at each arm's end as wide as each propeller chosen, a dashed circle there as wide as the largest propeller that the frame takes, a ring for the thrust of each motor chosen with each propeller chosen, and each pack as long and as wide as its datasheet states, with its energy inside. An hour's dial round the drone draws each flight time as an arc and the brief's minutes as a needle, and four columns draw lift, current, voltage, and price as bars against their limits. A part in a contradiction is red where it sits, a red line runs through the parts that cannot all be true, and with a claim in focus the paragraph under the drone says why it is accepted or is not, in the drone's terms, and offers to set it aside, with the probe of what that would stop accepting.

## The tests

No test reads the two drones. `make demo` builds both for the site.
