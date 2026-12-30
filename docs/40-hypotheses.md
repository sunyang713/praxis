# Competing hypotheses

The stores `hypotheses` and `hypotheses-2` are two analyses of competing hypotheses, the method that Richards J. Heuer Jr. set out for intelligence analysts [1]. The analyst states every hypothesis that could explain an event, gathers the evidence, and asks of each item and each hypothesis whether they are inconsistent. A hypothesis that accepted evidence contradicts is refuted, and the conclusion is the hypothesis that survives refutation, whatever evidence agrees with the others. In these stores the strategy, a Python script, asks z3 for each inconsistency and writes the claim of refutation with the premises of z3's unsat core, z3 decides the claim again in the machine `smt-decides`, which proves it, and the core computes which hypotheses stand. The page `elimination` of [the examples' application](23-web-interface.md#the-examples-application), which [the elimination](23-web-interface.md#the-elimination) describes, draws both stores as a clock face on whose rim the evidence arrives and from which it cuts the hypotheses that it contradicts.

```mermaid
flowchart LR
  E["An item of evidence: (= (observed Q) V)"]
  F["A fact that hypothesis K entails: (= (entails K N) F)"]
  R["Each cause entails its facts"]
  C("A refutation")
  D["Hypothesis K is not the cause: (= (cause K) false)"]
  O["Exactly one hypothesis is the cause"]
  L("An elimination")
  H["Hypothesis J is the cause: (= (cause J) true)"]
  E --> C
  F --> C
  R --> C
  C -.-> D
  D -->|"one for each K other than J"| L
  O --> L
  L -.-> H
```

A rectangle is a statement and a rounded box a claim with premises, as in [the diagrams](README.md#the-diagrams) of these pages; a solid line runs from each premise and a dashed line to the conclusion. A refutation needs no statement that supports the hypothesis it refutes, and an elimination needs only refutations, so a hypothesis is accepted only when every other one is refuted, and an item that agrees with a hypothesis is a premise of no claim about it.

## The investigation

[`examples/hypotheses/claims`](../examples/hypotheses/claims) is an invented investigation, of no real aircraft and no real person. A regional turboprop lost power on its left engine four minutes after takeoff, at 7,800 feet in the climb, and its crew shut the engine down and landed. The investigation board states five hypotheses, a rule that exactly one of them is the cause, and four facts that each hypothesis entails:

| K | Hypothesis | The facts that it entails |
|---|---|---|
| 1 | A bird strike stopped the left engine. | A bang that the crew heard; a fan blade with impact damage; bird remains in the engine; the fan slowing before the fuel flow fell |
| 2 | Water in the fuel starved the left engine. | 200 ppm of water or more in the left tank's fuel, and in the refuelling truck's; 3 swings of the fuel flow or more in the last minute; no flame from the engine |
| 3 | A failed fuel pump starved the left engine. | The fuel flow falling a second or more before the fan slowed; a fuel flow under 300 kg/h; the fuel metering valve 80 percent open or more; a sheared drive shaft in the pump |
| 4 | A fault of its control shut the left engine down. | A fault code in the control's memory; the valve closed to 10 percent or less; a fault that a bench test reproduces; a fuel flow under 300 kg/h |
| 5 | Ice in the intake put out the left engine. | An outside air temperature of 5 degrees C or less; cloud at the aircraft's height; an alert of the ice detector; a fuel flow of 600 kg/h or more |

27 items of evidence then arrive from ten sources, one at a time, in the order in which the investigation received them, so the position in the log is the investigation's clock. Each source is a machine of `examples/hypotheses/machines/` that proves the statements that the source reported, each by its whole text, and no other statement, as the Sudoku's `printed` proves its printed cells. `board`, the investigation board, proves the two rules and the twenty facts. No machine proves a hypothesis or a denial: a denial is accepted only as the conclusion of a refutation, and a hypothesis only as the conclusion of an elimination.

| Source | Machine | Items |
|---|---|---|
| The captain, a witness in the cockpit | `captain` | 2 |
| The maintenance records, the airline's logs | `maintenance` | 3 |
| The airline's quick-access recorder, read out on the day with the airline's scales | `quick-recorder` | 2 |
| A witness under the climb, on the ground | `ground-witness` | 1 |
| The tower's camera, whose footage shows no flame | `tower-camera` | 1, and a `sign` of exit 1 on the witness's item |
| The weather office | `weather-office` | 2 |
| The cockpit voice recorder | `voice-recorder` | 2 |
| The flight data recorder, read out at the laboratory with its maker's scales | `flight-recorder` | 6 |
| The fuel laboratory | `fuel-lab` | 3 |
| The engine maker, the vendor that tore the engine down and read its control | `engine-maker` | 5 |

The items, in the order of the log, and the hypotheses that z3 finds each contradicts:

| Item | Source | Refutes |
|---|---|---|
| One engine, the left, lost power. | the captain | none |
| The crew heard no bang as the left engine lost power. | the captain | 1 |
| The borescope inspection found no bird remains in the left engine. | the maintenance records | 1 |
| The left engine gave 91 percent torque before the loss. | the quick-access recorder | none |
| The left engine's fuel flow was 880 kg/h at the loss. | the quick-access recorder | 3 and 4 |
| A flame came from the left engine at the loss. | the witness; the tower's camera does not prove it | 2 |
| The aircraft turned back to the airport 2 minutes after the loss. | the tower's camera | none |
| No cloud lay at the aircraft's height. | the weather office | 5 |
| The left fuel pump had run 6900 hours since its overhaul. | the maintenance records | none |
| Two reports of birds near the airport came in that day. | the weather office | none |
| The voice recording holds no fire warning. | the cockpit voice recorder | none |
| The aircraft was at 7800 feet at the loss. | the flight data recorder | none |
| The fuel flow fell 4 seconds before the fan slowed. | the flight data recorder | 1 |
| The left engine's fuel flow was 190 kg/h at the loss. | the flight data recorder | 5, and it cannot be true together with the 880 kg/h |
| The fuel flow did not swing in the minute before the loss. | the flight data recorder | 2 |
| The outside air temperature was 11 degrees C at the loss. | the flight data recorder | 5 |
| The ice detector gave no alert. | the flight data recorder | 5 |
| The crew tried one relight of the left engine. | the cockpit voice recorder | none |
| The left tank's fuel held 40 ppm of water. | the fuel laboratory | 2 |
| The refuelling truck's fuel held 35 ppm of water. | the fuel laboratory | 2 |
| The left engine's fuel filter held 14 mg of metal. | the fuel laboratory | none |
| The left tank was drained of water the day before the loss. | the maintenance records | none |
| The teardown found no fan blade with impact damage. | the engine maker | 1 |
| The teardown found the left fuel pump's drive shaft sheared. | the engine maker | none |
| The engine control's memory holds no fault code. | the engine maker | 4 |
| The control held the fuel metering valve 96 percent open at the loss. | the engine maker | 4 |
| The engine control's bench test reproduced no fault. | the engine maker | 4 |

Eleven items refute nothing. Three of them agree with a hypothesis, the pump's 6,900 hours, its sheared drive shaft, and the birds near the airport, and decide nothing, which is the method's point: an item that fits a hypothesis gives it no standing. Three items show how the store treats sources that err or disagree:

- **A contested item.** The witness saw a flame, and the tower's camera's machine, run on the same statement, does not prove it, so the item is contested. It still cuts hypothesis 2, which three other items cut as well, so not trusting the witness changes nothing that stands.
- **A revised item.** The quick-access recorder read the fuel flow at the loss as 880 kg/h, which refutes hypotheses 3 and 4. The flight data recorder, read later with its maker's scales, gives 190 kg/h, and the strategy writes the NOT that the two readings cannot both be true. The named view `default` sets the first reading aside, the correction of [SPEC](../SPEC.md#setting-a-claim-aside): a new claim and the setting aside of the old one.
- **One source alone.** The engine maker's three items are the only accepted evidence against hypothesis 4. The conclusion therefore rests on trusting the engine maker, the one source with an interest in the answer, and the view says so when the conclusion is in focus.

The example is one file of `praxis` commands, as the second investigation's is. Its first lines make the key `investigator`, the key of the accident's investigator, which no named view trusts, and the investigator writes every claim with that key. The file trusts each source's key in the named view `default`, and assigns the source its items, where the source's first item arrives. <a href="../../logs/hypotheses.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. `make site` also copies into the site, as plain text, each file that writes the claims: <a href="../../sources/hypotheses/claims.txt">`examples/hypotheses/claims`</a>, <a href="../../sources/hypotheses/strategy.py.txt">`examples/hypotheses/strategy.py`</a>, and <a href="../../sources/hypotheses-2/claims.txt">`examples/hypotheses-2/claims`</a>.

## The vocabulary

Each statement is [SMT-LIB](35-smt-lib.md) with one assertion and a line of English, and the strategy and the view read the store by four forms of assertion. The view reads the forms through the relations of [the logic kit](36-logic-kit.md) and reads the text of no claim. The strategy lists the hypotheses, the denials, the rules, the facts, and the items through the same relations, with `praxis query`, and hands z3 the text of each statement, which `praxis context` prints.

| Assertion | Means | The kit's relations |
|---|---|---|
| `(= (cause K) true)` | Hypothesis K is the cause | `cause` gives `true`, and `cause-1` gives K |
| `(= (cause K) false)` | Hypothesis K is not the cause: its denial | `cause` gives `false`, and `cause-1` gives K |
| `(= (entails K N) F)` | The N-th fact that hypothesis K entails is F | `entails-1` gives K, and `entails-2` gives N |
| `(= (observed "Q") V)` | The quantity Q was observed to be V: an item of evidence | `observed` gives V, and `observed-1` gives Q |

A statement that uses `cause` and asserts none of the four is a rule. The store holds two: that exactly one of the hypotheses is the cause, an `or` of the five and a `not` of each pair, and that the hypothesis that is the cause entails each of its facts, a conjunction of `(=> (cause K) (entails K N))` over the twenty facts. The second rule is written without a quantifier, as [SMT-LIB statements](35-smt-lib.md#claims-that-z3-decides-in-milliseconds) advises for a finite domain. A fact and an item, with that rule, decide a refutation:

```smt2
; The engine control's memory holds no fault code.
(declare-fun observed (String) Int)
(assert (= (observed "fault codes in the engine control's memory") 0))
```

```smt2
; A control fault entails a fault code in the engine control's memory.
(declare-fun entails (Int Int) Bool)
(declare-fun observed (String) Int)
(assert (= (entails 4 1) (>= (observed "fault codes in the engine control's memory") 1)))
```

```smt2
; No fault of its control shut the left engine down.
(declare-fun cause (Int) Bool)
(assert (= (cause 4) false))
```

z3 finds no case in which the item, the fact, and the rule hold and hypothesis 4 is the cause, so `smt-decides` proves the claim that the three imply the denial.

## The strategy

The strategy is one Python script, [`examples/hypotheses/strategy.py`](../examples/hypotheses/strategy.py), which the file `claims` runs and which an install does not contain. It links no crate of Praxis: it reads and writes the store only by running the `praxis` command, as the script of [the Sudoku](28-sudoku.md#the-strategy) does, so each of its reads and writes is a command that a newcomer can type. It brings its own solver, as [a strategy does](20-writing-a-strategy.md#a-strategy-brings-its-own-solver): the first line of the script runs it through `uv` with one exact version of `z3-solver`, z3's package for Python, which `uv` installs for the run. It asks no model and needs no trust, since a machine proves each claim that it writes. A run of the script has these steps:

1. It runs `praxis query '(image (converse cause) "true")'`, which lists the hypotheses in the named view `default`, since its line of the file names no other view, and the same query with `"false"`, which lists the denials. It runs `praxis query '(image (converse uses) "cause")'` and the same query for `entails` and for `observed`: a statement that uses `cause` or `entails` and is no hypothesis and no denial is a rule or a fact, and a statement that uses `observed` and not `entails` is an item. It runs `praxis context` on each of these statements, which prints the statement's whole text, and z3 parses the text.
2. For each hypothesis, it asks z3 whether the rules, the facts, and the denials of the other hypotheses, which are the denials that can hold with the hypothesis, can all hold where the hypothesis is false. Where they cannot, it writes the claim that the statements of z3's unsat core, the other denials and the rule of one cause, imply the hypothesis: an elimination. It asks z3 whether the rules, the facts, and all the denials can hold together, and where they cannot it writes the NOT of the unsat core, all the denials and that rule.
3. For each item in the log, accepted or not, and each denial, it asks z3 whether the item, the rules, and the facts can all hold where the denial is false. Where they cannot and the unsat core names the item, it writes the claim that the core's statements imply the denial: the item, a fact that the item's number fails, as 0 fails `(>= (observed "Q") 1)`, and the rule that contains `(=> (cause K) (entails K N))`.
4. For each two items, it asks z3 whether both can hold, and where they cannot, as where they give one quantity two different numbers, it writes the NOT of the two.
5. It writes each claim with `praxis claim` in every run, since writing a claim that the same key has written adds no action and prints the claim's id, and it runs `praxis work` on the claims, which runs `smt-decides` on each claim on which the machine's key has no `sign`. z3 in the script finds each claim, and z3 in `smt-decides` decides it, so a claim that the script writes in error stays unproved and is not accepted. Where no statement asserts that a hypothesis is the cause, the view has no relation `cause`, `praxis query` fails, and the script exits 2 with that command's line on standard error.

The file writes no claim with premises: after each item and its source's `sign`, the line `./strategy.py --key investigator` runs the strategy, which reads the store through the named view `default`. That view trusts the keys of the sources and of z3 and not the investigator's key, so the strategy reads what the sources and z3 proved and not what the investigator's key signed, and it has `smt-decides` prove each claim that it writes. The cut that an item makes therefore enters the log right after the item, and the timeline plays the investigation in the order in which it learned. The store holds 83 claims, of which the strategy wrote 24, and 157 actions.

## What the view's file accepts

The store has one named view, `default`, which sets the first reading of the fuel flow aside. It trusts the keys of the twelve machines and not the investigator's key: a claim that the investigator's key wrote is signed and is an intent of what should be true, and it is accepted there only on a machine's `sign` or by derivation. The table states what the view accepts.

| View | Stand | Refuted |
|---|---|---|
| The named view `default`, at the last action before the first item | All five | None |
| The named view `default`, before the engine maker's first `sign` | 3 and 4 | 1, 2, and 5 |
| The named view `default`, at the end | 3, which the elimination concludes | 1, 2, 4, and 5 |
| The engine maker not trusted, at the end | 3 and 4 | 1, 2, and 5 |
| The witness not trusted, at the end | 3, concluded, and no item is contested | 1, 2, 4, and 5 |
| The 880 kg/h restored, at the end | None: the denials and the rule of one cause are in a contradiction, and so are the two readings | All five |

## The second investigation

[`examples/hypotheses-2/claims`](../examples/hypotheses-2/claims) is a smaller invented investigation in the same vocabulary, of no real service: an online shop's checkout service failed 31 percent of its requests for forty minutes. The example is one file of `praxis` commands: a reader with `praxis` installed runs the file line by line in a copy of the folder `examples/hypotheses-2`, which contains the example's six machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. The incident's investigator writes every claim with the key `investigator`: four hypotheses, a broken deploy, the database running out of connections, a failed payment provider, and an expired certificate, with three facts each, and ten items from five sources, the service's metrics, the deploy log, the on-call engineer, the payment provider, and the load balancer's log. The incident review, `machines/review`, is assigned the two rules and the facts, and each source is assigned its items. After each item, a line of the file runs the first investigation's script, `../hypotheses/strategy.py`, with the investigator's key, so the strategy reads the store through the named view `default`, and the strategy runs `smt-decides` on each claim that it writes.

The store has one named view, `default`. It trusts the keys of the seven machines and not the investigator's key, so it shows the investigation as its sources and z3 decide it: a claim has an `accept` there only from a machine. <a href="../../logs/hypotheses-2.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. The view `elimination` draws the store unchanged, since it reads the vocabulary and not the store's name.

## The view

The page `elimination` is this example's own: its source is [`examples/hypotheses/elimination.rs`](../examples/hypotheses/elimination.rs) with its sheet `elimination.css`, beside the file `claims`, and no program of Praxis contains it. The classic presentation of the method is a matrix of every item against every hypothesis, most of whose cells say that an item is consistent, which decides nothing. The view `elimination` draws no matrix: it draws only what the store proves, the refutations, and it draws each where its geometry carries its meaning.

- **The space of possibility.** The hypotheses are mutually exclusive and exhaustive, so they share one disc. Each is a body at its own angle; a body whose denial is not accepted stands at the inner radius, and a refuted body falls to the outer radius. When exactly one stands and the elimination concludes it, it moves to the centre. The distance from the centre is therefore a hypothesis's standing, readable at a glance, and the figure contracts to its answer as the log plays.
- **A body is what it entails.** A body's shape is a polygon with a side for each fact that the hypothesis entails, so a hypothesis that commits to more facts offers more sides to cut. A refutation breaks the side of the fact that failed, with a slash.
- **The clock.** The rim is the investigation's clock: each item has a mark at its place in the order of the whole log, clockwise from the top, and the rules sit at the top, where the investigation began. A short hand outside the rim points at the item of the action at the position.
- **Diagnostic evidence is larger.** An item's mark grows with the number of hypotheses that it refutes, from a dot for an item that fits them all to the largest mark for an item that separates them. The view counts refutations that the store holds and scores nothing.
- **Each cut traces to its source.** A line runs from an item to the side that it breaks. Not trusting a source, or setting an item aside, takes its cuts away and returns what they cut to the inner radius, with the motion of the change.
- **The focus explains itself.** With a claim in focus, the lines under the dial say why, in the store's words: which items cut a hypothesis, from which source, against which fact, and which machine proved the cut; what a standing hypothesis has survived; what the conclusion rests on, and which source, not trusted, would let another hypothesis stand again, which the probe computes. The premises of the subject are ringed, and the focus changes no other mark.

The view's codes, each a shape as well as a colour:

| What | Code |
|---|---|
| An item accepted | A solid disc in `--ink` |
| An item not accepted | A hollow disc with a dashed edge in `--faint` |
| An item set aside | A hollow disc struck through in `--muted` |
| An item contested | A dashed ring in `--mixed`, its left half filled with `--tint` |
| An item in a contradiction | A 3 px ring in `--no` |
| A cut | A 1.5 px line in `--ink`, and its side broken with a slash; a cut whose item is contested is dashed in `--mixed`; a cut that is not live is a dashed 1 px line in `--faint`, and its side stays whole |
| Two items that cannot both be true | An arc outside the rim, dotted in `--faint`, and 2 px in `--no` while both are accepted |
| A hypothesis that stands | A dashed frame in `--faint` at the inner radius |
| A hypothesis concluded | A 2 px frame in `--ink`, 5 px at its left, at the centre, its text bold |
| A hypothesis refuted | No frame, at the outer radius, its text in `--muted`, its denial a solid disc at the centre of its shape |
| The hub | The NOT of all the denials and the rule of one cause, counting the hypotheses that stand: dashed while unproved, solid when accepted, in `--no` in a contradiction, and hidden under a concluded hypothesis |
| The focus | A 1 px ring in `--focus`; each premise of the subject ringed in `--muted` |

A body moves to its circle over `--enter`, eased out, and a cut that becomes live is drawn from its item to its body over `--enter`; under `prefers-reduced-motion` both are instant, and the rings of the marks of a change still fade, as [Colour and motion](37-colour-and-motion.md#the-applications-palette) states.

## The tests

`make site` builds each investigation's store from nothing by running its file `claims`, which runs the script `strategy.py`, runs `praxis verify` on it, and writes its log for the site. The check builds neither store, no test reads the claims of either investigation, and no test runs the script.

No test draws the view in a browser. A person reads the layout, the size of the dial on its stage, the motion, the order in which the keyboard reaches the buttons, forced colours, and the greyscale rendering.

---

[1] Heuer, "Psychology of Intelligence Analysis", Center for the Study of Intelligence, Central Intelligence Agency, 1999, chapter 8, "Analysis of Competing Hypotheses" (not fetched when this page was written)
