# Competing hypotheses

The stores `hypotheses` and `hypotheses-2` are two analyses of competing hypotheses, the method that Richards J. Heuer Jr. set out for intelligence analysts [1]. The analyst states every hypothesis that could explain an event, gathers the evidence, and asks of each item and each hypothesis whether the two are inconsistent, and the conclusion is the hypothesis that no accepted evidence refutes. In these stores every statement is one bare sentence of English, and none is a formula. An investigator's key writes each hypothesis, a board's key writes the alternatives and what each hypothesis predicts, as conditional sentences, and each source signs its observations with a key of its own name. A strategy, a Python script that imports the standard library alone, writes each step from sentences that its view accepts, and the machine `rules-of-inference` of the example's folder proves a claim only where the claim is one use of one of six named rules, on two premises at most. The stores call no solver and fetch no package, so they build where no network is. The page `elimination` of [the examples' application](23-web-interface.md#the-examples-application), which [the elimination](23-web-interface.md#the-elimination) describes, draws each store with an account of the step at the position.

```mermaid
flowchart LR
  O["A reading: Q was 40 ppm. (a source)"]
  C("Comparison")
  N["It is not the case that Q was at least 200 ppm."]
  P["If H, then Q was at least 200 ppm. (the board)"]
  T("Modus tollens")
  D["It is not the case that H."]
  A["Either H, or J, or K. (the board)"]
  E("Elimination")
  L["Either J, or K."]
  H["H. (the investigator)"]
  X(["NOT"])
  O --> C
  C -.-> N
  P --> T
  N --> T
  T -.-> D
  A --> E
  D --> E
  E -.-> L
  H --> X
  D --> X
```

A rectangle is a statement and a rounded box a claim with premises, as in [the diagrams](README.md#the-diagrams) of these pages; a solid line runs from each premise and a dashed line to the conclusion. The diagram is one elimination of a hypothesis H: a source's reading denies what the board says H predicts, modus tollens concludes the denial of H, the denial removes H from the alternatives, and a NOT says that H and its denial cannot both be true. Each premise of each step is a sentence that the view accepts, so the denial of H is a derived statement, which the step of elimination has as a premise. No statement that agrees with a hypothesis is a premise of a claim about it: a hypothesis is accepted only when a step of elimination concludes it from the denials of the others.

## The sentences

The machine and the strategy read four forms of sentence, each by its whole text, and they read a sentence of any other text whole, as a sentence with no parts. In the forms, `p` stands for a sentence `P.` without its full stop and with a small first letter.

| Form | Example | Reading |
|---|---|---|
| A denial | "It is not the case that cloud lay at the aircraft's height." | It denies "Cloud lay at the aircraft's height.", and the two sentences deny each other |
| A conditional sentence | "If ice in the intake put out the left engine, then cloud lay at the aircraft's height." | Its first part is "Ice in the intake put out the left engine." and its second part "Cloud lay at the aircraft's height." |
| Alternatives | "Either the flow fell, or the fan slowed." | Two or more sentences after "Either", with ", or " between them |
| A reading, and a bound | "The water in the left tank's fuel was 40 ppm.", and "The water in the left tank's fuel was at least 200 ppm." | A quantity, a whole number, and a unit; a bound has "at least", "at most", or "less than" before the number |

A conditional sentence is a statement, the form in which [SPEC](../SPEC.md#claims-with-premises) has an implication serve as a premise. A hypothesis, such as "A failed fuel pump starved the left engine.", has none of the four forms.

## The rules

`rules-of-inference` is a Python script, [`examples/hypotheses/machines/rules-of-inference`](../examples/hypotheses/machines/rules-of-inference), that reads the premises and the conclusion of one claim and nothing else of the store. It asks no model and no solver. It proves a claim that is one use of one of six rules and exits 1 on every other claim: a statement without premises, a claim of three premises or more, and a claim of one or two premises that is no use of a rule. Its trace names the rule that it used. The examples are claims of the first investigation.

| Rule | Premises | Conclusion |
|---|---|---|
| Modus tollens | "If a bird strike stopped the left engine, then the crew heard a bang as the left engine lost power." and "It is not the case that the crew heard a bang as the left engine lost power." | "It is not the case that a bird strike stopped the left engine." |
| The chain rule | "If a fault of its control shut the left engine down, then the opening of the fuel metering valve at the loss was at most 10 percent." and "If the opening of the fuel metering valve at the loss was at most 10 percent, then the left engine's fuel flow at the loss was less than 300 kg/h." | "If a fault of its control shut the left engine down, then the left engine's fuel flow at the loss was less than 300 kg/h." |
| Elimination | "Either a failed fuel pump starved the left engine, or a fault of its control shut the left engine down." and "It is not the case that a fault of its control shut the left engine down." | "A failed fuel pump starved the left engine." |
| Comparison | "The water in the left tank's fuel was 40 ppm." | "It is not the case that the water in the left tank's fuel was at least 200 ppm." |
| Two sentences that deny each other | "Ice in the intake put out the left engine." and "It is not the case that ice in the intake put out the left engine." | None: a NOT |
| Two readings | "The left engine's fuel flow at the loss was 880 kg/h." and "The left engine's fuel flow at the loss was 190 kg/h." | None: a NOT |

Modus tollens takes a conditional sentence and a sentence that denies its second part, and concludes the denial of its first part. Where the second part is itself a denial, as in "If water in the fuel starved the left engine, then it is not the case that a flame came from the left engine at the loss.", the sentence "A flame came from the left engine at the loss." denies it. The chain rule takes two conditional sentences with the same middle sentence and concludes a third. Elimination takes alternatives and a sentence that denies one of them, and concludes the alternatives that are left, or the one sentence that is left. Comparison takes one reading and concludes the denial of a bound on the same quantity in the same unit that the reading's number does not meet: a reading of 40 does not meet "at least 200", a reading of 96 does not meet "at most 10", and a reading of 880 does not meet "less than 300". The machine proves a NOT of two sentences that deny each other, and a NOT of two readings of one quantity in one unit with different numbers.

## The investigation

[`examples/hypotheses/claims`](../examples/hypotheses/claims) is an invented investigation, of no real aircraft and no real person. A regional turboprop lost power on its left engine four minutes after takeoff, in the climb, and its crew shut the engine down and landed. The file is one file of `praxis` commands, which one rule of the root `Makefile` runs in a copy of the folder `examples/hypotheses` before it runs `praxis verify` on the store. It makes eleven keys and names each in the view file. The key `investigator`, the accident's investigator, writes the five hypotheses, px-1 to px-5, and each claim that the strategy writes. The key `board`, the investigation board, writes px-6, the alternatives, and the seventeen conditional sentences px-7 to px-23.

| K | Hypothesis | The second parts of the board's conditional sentences |
|---|---|---|
| 1 | A bird strike stopped the left engine. | The crew heard a bang as the left engine lost power; the teardown found a fan blade with impact damage; the borescope inspection found bird remains in the left engine; the time by which the fuel flow fell before the fan slowed was at most 0 seconds |
| 2 | Water in the fuel starved the left engine. | The water in the left tank's fuel was at least 200 ppm; the water in the refuelling truck's fuel was at least 200 ppm; the number of swings of the fuel flow in the minute before the loss was at least 3; it is not the case that a flame came from the left engine at the loss |
| 3 | A failed fuel pump starved the left engine. | The left engine's fuel flow at the loss was less than 300 kg/h |
| 4 | A fault of its control shut the left engine down. | The engine control's memory holds a fault code; the opening of the fuel metering valve at the loss was at most 10 percent; the engine control's bench test reproduced a fault |
| 5 | Ice in the intake put out the left engine. | The outside air temperature at the loss was at most 5 degrees C; cloud lay at the aircraft's height; the ice detector gave an alert; the left engine's fuel flow at the loss was at least 600 kg/h |

The seventeenth conditional sentence, px-19, has no hypothesis as its first part: "If the opening of the fuel metering valve at the loss was at most 10 percent, then the left engine's fuel flow at the loss was less than 300 kg/h." The first run of the strategy concludes from it, by the chain rule, px-24: that a fault of the control predicts a fuel flow of less than 300 kg/h. The alternatives, px-6, are one sentence: "Either a bird strike stopped the left engine, or water in the fuel starved the left engine, or a failed fuel pump starved the left engine, or a fault of its control shut the left engine down, or ice in the intake put out the left engine."

Sixteen observations then arrive from nine sources, one at a time, and after each the file runs the strategy, so the position in the log is the investigation's clock. Each source signs its own observations with its own key.

| Observation | Key, and its name in the view | Denies |
|---|---|---|
| It is not the case that the crew heard a bang as the left engine lost power. | `captain`, the captain | 1 |
| It is not the case that the borescope inspection found bird remains in the left engine. | `maintenance`, the maintenance records | 1 |
| The left engine's fuel flow at the loss was 880 kg/h. | `quick-recorder`, the airline's quick-access recorder | 3 and 4 |
| A flame came from the left engine at the loss. | `ground-witness`, a witness under the climb | 2 |
| It is not the case that cloud lay at the aircraft's height. | `weather-office`, the weather office | 5 |
| The time by which the fuel flow fell before the fan slowed was 4 seconds. | `flight-recorder`, the flight data recorder | 1 |
| The left engine's fuel flow at the loss was 190 kg/h. | `flight-recorder` | 5 |
| The number of swings of the fuel flow in the minute before the loss was 0. | `flight-recorder` | 2 |
| The outside air temperature at the loss was 11 degrees C. | `flight-recorder` | 5 |
| It is not the case that the ice detector gave an alert. | `flight-recorder` | 5 |
| The water in the left tank's fuel was 40 ppm. | `fuel-lab`, the fuel laboratory | 2 |
| The water in the refuelling truck's fuel was 35 ppm. | `fuel-lab` | 2 |
| It is not the case that the teardown found a fan blade with impact damage. | `engine-maker`, the engine maker | 1 |
| It is not the case that the engine control's memory holds a fault code. | `engine-maker` | 4 |
| The opening of the fuel metering valve at the loss was 96 percent. | `engine-maker` | 4 |
| It is not the case that the engine control's bench test reproduced a fault. | `engine-maker` | 4 |

An observation that is a denial is the second premise of a step of modus tollens. An observation that is a reading is the one premise of a step of comparison, whose conclusion is that second premise. Seventeen steps of modus tollens therefore conclude the five denials: four for each of hypotheses 1, 2, 4, and 5, and one for hypothesis 3. Three observations show how the store treats sources that err or disagree:

- **A contested observation.** The witness's key writes that a flame came from the left engine, and the key `tower-camera`, the tower's camera, signs exit 1 on that statement, so the statement is contested in a view that trusts both keys. It is still accepted there, and it denies hypothesis 2, which three other observations deny as well.
- **A revised reading.** The quick-access recorder gives the fuel flow at the loss as 880 kg/h, which denies hypotheses 3 and 4. The flight data recorder later gives 190 kg/h, and the strategy writes the NOT of the two readings, which the machine proves. The next line of the file sets the first reading aside in the named view `default`, the correction of [SPEC](../SPEC.md#setting-a-claim-aside): a new claim and the setting aside of the old one. Each step that rests on the first reading stays in the log, proved, and concludes nothing in that view.
- **One source alone.** The engine maker's three observations are the only accepted evidence against hypothesis 4, so the conclusion rests on trusting the engine maker, the one source with an interest in the answer.

The store holds no sentence that no claim uses. The eleven items of the earlier store that contradicted no hypothesis, such as the 6,900 hours of the fuel pump, are not in it, and neither are the predictions that no observation contradicts, so hypothesis 3 has one conditional sentence. The file writes 39 statements: the five hypotheses, the alternatives, the seventeen conditional sentences, and the sixteen observations. By the rules of [the strategy](#the-strategy), a run of the file adds 19 statements and 39 claims with premises: one step of the chain rule, eight of comparison, seventeen of modus tollens, and seven of elimination, five NOTs of a hypothesis and its denial, and the NOT of the two readings. That is 97 claims and 137 actions: one that writes each claim, one `sign` of the machine on each claim with premises, and the `sign` of the tower's camera. <a href="../../logs/hypotheses.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it.

## The strategy

The strategy is one Python script, [`examples/hypotheses/strategy.py`](../examples/hypotheses/strategy.py), which the file `claims` runs after each observation and which an install does not contain. It reads and writes the store only by running the `praxis` command, as the script of [the wedding table](42-wedding.md#the-strategy) does. It knows the four forms of sentence as the machine does, by their whole text. It searches nothing: each claim that it writes is one use of one rule on sentences that its view accepts, and it writes no step on a supposed sentence. A run takes turns until a turn finds nothing to write. Each turn has these steps:

1. It runs `praxis query '*'`, which lists each claim with its state in the named view `default`, since its line of the file names no other view. That view trusts the board's key, the sources' keys, and the machine's key, and it leaves out the investigator's key, with which the strategy writes. The hypotheses are the alternatives of the widest accepted sentence of alternatives.
2. For each accepted conditional sentence whose first part is a hypothesis and each accepted conditional sentence whose first part is its second part, it wants a step of the chain rule, unless the view accepts the step's conclusion.
3. For each accepted conditional sentence whose first part is a hypothesis and whose second part is a bound, and each accepted reading that does not meet the bound, it wants a step of comparison from the reading to the denial of the bound.
4. For each such conditional sentence and each accepted sentence that denies its second part, it wants a step of modus tollens to the denial of the hypothesis. Two observations that deny one hypothesis give two steps with one conclusion, which are two proofs of the denial.
5. For each hypothesis whose denial the view accepts, it wants the NOT of the hypothesis and the denial.
6. It takes the accepted sentence of the fewest alternatives, the earliest of several, and the first of its alternatives whose denial the view accepts, and wants the step of elimination from the two.
7. For each two accepted readings of one quantity in one unit with different numbers, it wants the NOT of the two.
8. It writes each wanted claim that the store lacks, and each sentence of such a claim that the store lacks, with `praxis claim` and the investigator's key, and runs `praxis work` on the claims, which runs the machine on each. The next turn reads the view again and ends the run with `stuck:` and exit 1 where the machine did not prove a claim of the turn before.

A run ends with exit 0 and one line on standard error: the hypotheses that the view accepts, or the count and the sentences of the hypotheses whose denials it does not accept. The view in which the strategy reads changes as the file runs. Until the file sets the first reading aside, that reading denies hypotheses 3 and 4, so after the witness's observation the steps of elimination leave ice as the last alternative, and the weather office's observation then denies ice: the view of that moment holds a hypothesis and its denial, a contradiction. After the setting aside, the steps that rest on the first reading conclude nothing, and the strategy removes the denied alternatives again from the four that are left without hypothesis 1. The store therefore keeps seven steps of elimination on two paths, and five sentences of alternatives that they conclude.

| Step of elimination | Premises | Conclusion |
|---|---|---|
| At the captain's observation | The five alternatives; the denial of 1 | Alternatives 2, 3, 4, and 5 |
| At the first reading | Alternatives 2, 3, 4, and 5; the denial of 3 | Alternatives 2, 4, and 5 |
| At the first reading | Alternatives 2, 4, and 5; the denial of 4 | Alternatives 2 and 5 |
| At the witness's observation | Alternatives 2 and 5; the denial of 2 | Hypothesis 5 |
| After the setting aside | Alternatives 2, 3, 4, and 5; the denial of 2 | Alternatives 3, 4, and 5 |
| After the setting aside | Alternatives 3, 4, and 5; the denial of 5 | Alternatives 3 and 4 |
| At the engine maker's second observation | Alternatives 3 and 4; the denial of 4 | Hypothesis 3 |

## What a view accepts

The store has one named view, `default`. It trusts the key of the board, the keys of the nine sources and of the tower's camera, and the key of the machine, names each key, assigns the machine the claims with premises, and sets the first reading of the fuel flow aside. It leaves out the investigator's key: a hypothesis under that key is a supposition, and the view accepts a hypothesis only by derivation.

| View, at the end of the log | Accepted hypotheses | What else it reads |
|---|---|---|
| The named view `default` | 3, which the last step of elimination concludes | The denials of 1, 2, 4, and 5, and no contradiction |
| `default` without the witness's observation | 3 | The swings of the fuel flow and the two samples of fuel still deny 2 |
| `default` without the engine maker's three observations against 4 | None | The alternatives 3 and 4 are left |
| `default` with the first reading restored | 3 and 5 | Each of the two is in a contradiction with its denial, and the two readings are in a contradiction |

In the view with the first reading restored, the view accepts each premise of each step of the store: the strategy wrote each step on sentences that its view accepted at the time.

## What no sentence states

A reader follows each step from its two or three sentences. Four things are in no sentence of the store:

- The alternatives are one sentence of five parts, since "one of these five" is one proposition. A step of elimination removes one part, and the first such step has that sentence of five parts as a premise.
- No sentence states that at most one hypothesis is true. The store concludes a hypothesis from the denials of the others, and it would conclude a second hypothesis in the same way.
- The arithmetic of a comparison is in the machine's text: no sentence states that 40 is less than 200. The step has one premise, the reading, and the machine compares the two numbers of the claim's two sentences.
- The rule by which a step holds. The machine's `sign` says that the claim is one use of one of its six rules, and its trace, which Praxis does not store, names the rule.

## The second investigation

[`examples/hypotheses-2/claims`](../examples/hypotheses-2/claims) is a smaller invented investigation in the same forms of sentence, of no real service: an online shop's checkout service failed 31 percent of its requests for forty minutes. Its file runs the first investigation's script, `../hypotheses/strategy.py`, and adds the first investigation's machine, `../hypotheses/machines/rules-of-inference`, to its named view, so the two stores have one machine and one strategy, and the Makefile builds the first store before the second. The key `investigator` writes four hypotheses, px-1 to px-4: a deploy broke the checkout service, the checkout database ran out of connections, the payment provider's service failed, and the checkout service's certificate expired. The key `review`, the incident review, writes the alternatives, px-5, and eight conditional sentences, px-6 to px-13: two for the deploy, three for the payment provider, and three for the certificate. Four keys sign eight observations: `metrics`, `on-call`, `payment-provider`, and `load-balancer`.

| Observation | Key | Denies |
|---|---|---|
| The share of checkout requests that failed was 31 percent. | `metrics` | 4, which predicts at least 100 percent |
| It is not the case that a rollback ended the errors. | `on-call` | 1 |
| The count of errors on the servers that ran the previous version was 412. | `metrics` | 1, which predicts at most 0 |
| It is not the case that the payment provider's status page showed an incident that day. | `payment-provider` | 3 |
| The count of errors on the checkouts that took no payment was 57. | `metrics` | 3, which predicts at most 0 |
| It is not the case that the load balancer logged a failed TLS handshake. | `load-balancer` | 4 |
| The number of days left on the certificate at the first error was 64. | `on-call` | 4, which predicts at most 0 |
| It is not the case that a call to the payment provider timed out. | `metrics` | 3 |

Three steps of elimination conclude hypothesis 2 at the fourth observation, and each later observation adds a second or a third proof of a denial. The file writes 21 statements, and by the rules of the strategy a run adds 9 statements and 18 claims with premises: four steps of comparison, eight of modus tollens, three of elimination, and three NOTs of a hypothesis and its denial. The board's review states no conditional sentence of hypothesis 2, since no observation of the store contradicts one. <a href="../../logs/hypotheses-2.txt">The log of the built store</a> is the text that `praxis log` prints for it.

## The view

The page `elimination` is this example's own: its source is [`examples/hypotheses/elimination.rs`](../examples/hypotheses/elimination.rs) with its sheet `elimination.css`, beside the file `claims`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view). No program of Praxis contains it. The file [`examples/hypotheses/render`](../examples/hypotheses/render) names the page and gives it its parts by the numbers of their statements: `hypothesis-1` to `hypothesis-5`, `alternatives`, and `prediction-K-N` for the N-th conditional sentence of hypothesis K, among them px-19 and px-24 for hypothesis 4. The page writes each of those words itself, for K and N from 1 to 9, and looks the word up among the parts. It finds every other claim by the premises and the conclusions of the store's claims: the denial of a hypothesis is the other premise of a NOT of two premises with the hypothesis, an observation is a statement that no step concludes and that the file does not name, and a sentence of alternatives is the conclusion of a step from another sentence of alternatives and the denial of one of its hypotheses. The page parses no statement, computes no fact of its own, and tests no rule.

- **The clock.** A circle at the left is the investigation's clock, with a numbered disc for each observation in the order of its arrival, clockwise from the top. A square on its corner inside the circle, beside a reading's disc, is the sentence that a step of comparison concludes from the reading.
- **The hypotheses.** Each hypothesis is a row at the right: a small square for each of its conditional sentences, the mark ¬ of its denial, the sign ⊥ of the NOT of the hypothesis and its denial, and the hypothesis's whole sentence. The sentence is struck through while the view accepts the denial, and bold with a bar at its left while the view accepts the hypothesis.
- **The steps.** A line from a disc to the square on its corner is a step of comparison, and a line from a disc or from such a square to the square of a conditional sentence is a step of modus tollens: the observation at one end denies what the conditional sentence at the other end predicts. A line is solid where the view accepts the step and each of its premises, and dashed elsewhere. A line between two discs with the sign ⊥ at its middle is the NOT of two readings.
- **The alternatives.** At the right of the hypotheses, each sentence of alternatives is a vertical line with the count of its alternatives at its top and a dot in the row of each hypothesis that is one of them, in the order of the log, so the lines show the alternatives growing fewer.
- **The step.** The mark of each premise and of the conclusion of the step at the position has a ring, the mark of the claim of the action at the position a heavier ring, and the line of the step is heavier.

Each mark is in the code of its claim's state at the position, as [Colour and motion](37-colour-and-motion.md#the-applications-palette) states: a solid line in `--ink` for an accepted claim, a dashed line in `--faint` for a claim that is not accepted, a dotted line for a claim set aside, a dashed line in `--mixed` with a half in `--tint` for a contested claim, and a line in `--no` for a claim in a contradiction. A claim that the log does not hold at the position keeps its place hidden.

### The account of a step

The notes at the left of the drawing have five parts, and the first four change with the position.

1. The position, as "Step 40 of 137".
2. The kind of the subject and the key of the action, as "A step, proved by the rules of inference:". The subject is the claim in focus, or with no claim in focus the claim of the action at the position. The kind is the kind under which the page found the claim: a hypothesis, the alternatives, the alternatives that are left, a conditional sentence, an observation, the denial of a hypothesis, or what one observation rules out. Another statement is "A statement", a claim with premises and a conclusion is "A step", and a claim with premises and no conclusion is "A NOT". The key has the name that the view's file gives it. The first action on a claim reads "written by". A later `sign` of exit 0 reads "proved by" for a key of a `machine` line of the view's file and "signed by" for another key, and a `sign` of exit 1 reads "run and not proved by" for a machine's key and "judged not proved by" for another key.
3. The sentences of the subject, each whole, and each a button that puts its claim in focus. Before each sentence is the glyph of its claim's state at the position: ✓ for accepted, ○ for not accepted, ⊥ for a contradiction, ⊖ for set aside, ± for contested, and · for a claim that the log does not hold at the position. A statement is its one sentence. Where no trusted key signed exit 0 on the statement and a step concludes it, the premises of that step follow under the words "which a step concludes from": of several such steps, the first that the view accepts with each of its premises. A step is its premises under "From" and its conclusion under "it follows that". A NOT is its premises under "These cannot all be true:".
4. One line that says what the view answers about the subject at the position.
5. The legend, which the shell draws in [the legend's panel](23-web-interface.md#the-legend): eight marks, each drawn as the plane draws it. A line under it in the notes says that a press on a mark or a sentence gives its reasons.

The line of the fourth part is one of these, with the names, the counts, and the sentences of the store in the places of the examples.

| The subject | What the view answers at the position | The line |
|---|---|---|
| A statement | A trusted key signed exit 0 on it | "Accepted: this view trusts the captain, who signed the observation." |
| A statement | It is accepted, and no trusted key signed exit 0 on it | "Concluded: the rules of inference proved a step to the denial, and the view accepts both premises of that step." |
| A statement | It is accepted and contested | "Contested, and still accepted: a witness under the climb signed the observation, and the tower's camera judged it not proved." |
| A statement | It is accepted, and the view accepts each premise of an accepted NOT over it | "A contradiction: the view accepts the hypothesis and “It is not the case that ice in the intake put out the left engine.”, and a proved NOT says that they cannot all be true." |
| A statement | It is the one premise that is not accepted of an accepted NOT | "Refuted: the view accepts “It is not the case that a bird strike stopped the left engine.”, and a proved NOT says that the hypothesis cannot be true with it." |
| A statement | It is not accepted, and an accepted step concludes it | "Not concluded here: a proved step concludes the denial, and the view does not accept 1 of its 2 premises." |
| A statement | It is not accepted, and no step concludes it | "Supposed, not accepted: this view does not trust the accident's investigator, who signed the hypothesis." |
| A statement | The view sets it aside | "Set aside: this view leaves the observation out, so no step concludes anything from it here." |
| A step | It is accepted, and each of its premises is accepted | "In force: the view accepts both premises, so it accepts the conclusion." |
| A step | It is accepted, and a premise is not accepted | "Proved, and not in force here: the view does not accept 1 of the 2 premises, so the step concludes nothing here." |
| A NOT | It is accepted, and each of its premises is accepted | "A contradiction: the view accepts both sentences, and they cannot all be true." |
| A NOT | It is accepted, and one premise is not accepted | "Refuted: the view accepts “It is not the case that a bird strike stopped the left engine.”, so the hypothesis “A bird strike stopped the left engine.” cannot be true here." |
| A step or a NOT | It is not accepted | "Written, not yet proved: no key that this view trusts has signed the step." |

The page has a line as well for a claim that the log does not hold at the position, for a statement that no key signed, for a statement whose step no trusted key has proved, and for a NOT of which two premises are not accepted. It takes each line from the core's view at the position: the claim's premises and its conclusion, the `sign` actions on it and their keys, and the sets of the accepted claims, the contested claims, the claims in a contradiction, and the claims set aside. It reads no sentence to choose a line, so "refuted" says that the view accepts a NOT and each of its premises but one.

### Reading the store on the page

- In the named view `default`, at the action that writes the captain's observation, the disc 1 enters the clock with a 2 px ring, and the notes say "Accepted: this view trusts the captain, who signed the observation." At the `sign` of the machine on the step of modus tollens, a solid line joins the disc to the first square of the first hypothesis, and the notes list the conditional sentence and the observation under "From" and the denial under "it follows that". At the `sign` of the machine on the NOT of the hypothesis and its denial, the hypothesis's sentence is struck through, and the notes say that the hypothesis is refuted.
- At the actions on the first reading of the fuel flow, the view sets the reading aside at every position, since a named view has one value for the whole log. The disc 3 is dotted, the lines from its square on its corner to the squares of hypotheses 3 and 4 are dashed, and the notes of each step that rests on it say "Proved, and not in force here".
- With the first reading restored, by a press that takes it out of the claims set aside, those lines are solid, the sentences of hypotheses 3 and 5 are in `--no` at the end of the log, and the line between the discs 3 and 7 is 2 px in `--no` with the sign ⊥ at its middle.
- Dropping the trust in the engine maker's key leaves the discs 13 to 16 dashed, and at the end of the log the sentences of hypotheses 3 and 4 are neither struck through nor bold: the last sentence of alternatives has two dots.

No browser has drawn the page, and no test reads its scene. A person reads the layout, the size of the drawing on its stage, the order in which the keyboard reaches the buttons, forced colours, and the greyscale rendering.

## The tests

`make site` builds each investigation's store from nothing by running its file `claims`, which runs the script `strategy.py`, runs `praxis verify` on it, and writes its log for the site. Two tests of `machines-tests/tests/hypotheses.rs` read the example:

- `the_rules_of_inference_prove_one_use_of_each_rule_and_no_other_claim` runs the machine on eleven claims that it proves, one or more for each of the six rules, and on thirteen claims that it does not prove, among them a conditional sentence with its second part as the other premise, a conditional sentence with the denial of its first part, two conditional sentences with no middle sentence, alternatives with the denial of a sentence that is no alternative, a bound that the reading meets, a bound in another unit, and a statement without premises.
- `each_file_claims_concludes_one_hypothesis_by_steps_that_the_rules_prove` copies the folders of the two investigations and runs each file `claims`, with no network. For each store it reads that the named view `default` accepts the one hypothesis and no other, reads no contradiction, accepts each claim with premises, which the machine proved, and that each statement is a premise or the conclusion of a claim. For the first store it reads that px-24 is the sentence that the chain rule concludes, that the view concludes the failed fuel pump without the witness's observation and does not conclude it without the engine maker's three observations, and, in a named view that sets no reading aside, that each premise of each step is accepted and that hypotheses 3 and 5 are in a contradiction.

---

[1] Heuer, "Psychology of Intelligence Analysis", Center for the Study of Intelligence, Central Intelligence Agency, 1999, chapter 8, "Analysis of Competing Hypotheses" (not fetched when this page was written)
