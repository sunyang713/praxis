# The wardrobe

The wardrobe is an example store that decides what the wearer wears on each day of one week, from the week's forecasts, the wearer's twelve garments, the wearer's calendar, and the wearer's rules. Each reading of a forecast, each fact of a garment, each entry of the calendar, and each rule is a statement that a machine proves and a key signs. Each piece of a day's outfit, such as "On Wednesday 17 March 2027 the wearer wears the green jumper on the torso", is a statement that a claim with premises concludes from the readings, facts, entries, rules, and pieces of other days that z3 needs, so a piece is accepted only while all of those are. A strategy, `wardrobe`, writes the week's pieces one at a time, each the piece that z3 finds forced, so the log's order is the order of deciding, and the machine `smt-decides` proves each step with z3 and asks no model. The days are coupled: a top or what is worn on the legs is worn on no two days before the evening of the laundry, and the shoes of one day rest the next, so a piece of Monday can force a piece of Thursday. Two forecasters disagree about Wednesday, so trust decides which week the wearer dresses for; the airport station revises Sunday later in the log, so Sunday's earlier outfit stops being accepted; and the wish for the green jumper on St Patrick's Day cannot hold under the harbour office's sunny Wednesday, which is a contradiction. The view `wardrobe` of [the web interface](23-web-interface.md#the-wardrobe) draws the week as a band of sky over a figure for each day, dressed in the pieces that the store holds for the day.

## The store

[`examples/wardrobe/claims`](../examples/wardrobe/claims) is the store's text, and `examples/make` builds the store and the store's view file from that text alone. No step of the build asks a model. A statement of the file continues on each line that begins with a space. Each statement is [SMT-LIB](35-smt-lib.md) with its line of English in a comment on its first line, and the statements declare the sort `Garment`, the functions `top`, `bottom` and `shoes` from a day to a garment, and each fact of a garment as a function of the garment, identically wherever they use them:

```smt2
; The navy jumper has warmth 4.
(declare-sort Garment 0)
(declare-const navy-jumper Garment)
(declare-fun warmth (Garment) Int)
(assert (= (warmth navy-jumper) 4))
```

The text holds 157 statements:

- px-1 to px-7 name the days of the week, Monday 15 to Sunday 21 March 2027, as `(= (date 1) 20270315)`.
- px-8 to px-56 are the airport station's forecast: for each day, the temperature at 8:00, 12:00, 16:00 and 20:00 in degrees Celsius, the rain in millimetres, the wind in kilometres an hour, and the hours of sun, as `(= (temp 3 8) 7)` and `(= (rain 3) 9)`.
- px-57 to px-63 are the harbour office's readings of Wednesday, where it disagrees with the airport station: 10 degrees at 8:00 and 17 at 16:00, no rain, and 6 hours of sun, against 7 and 10 degrees, 9 mm of rain, and no sun. The harbour office gives the airport station's readings of the other six days.
- px-64 to px-69 are the airport station's update of Sunday, issued on Thursday: 8 to 12 degrees in place of 11 to 16, a wind of 15 km/h, and 2 hours of sun in place of 7.
- px-70 to px-73 are the calendar's appointments, each with its hour: the board of the credit union on Tuesday at 10:00 and a friend's sixtieth birthday on Saturday at 19:00, both formal; a run of 8 km on Thursday at 7:00, which is sport; and a walk of 15 km over the moor on Sunday at 11:00, outdoors. px-74 puts the laundry on the evening of Wednesday, day 3.
- px-75 to px-146 are six facts of each of the twelve garments: where it is worn, its warmth from 0 to 4, whether it keeps water out, its formality from 0 to 3, its colour, and whether it is clean on Monday morning. The tops are a white shirt, a blue shirt that is in the wash on Monday morning, a navy jumper, a green jumper, and a grey tee; for the legs, grey trousers, black jeans, blue jeans of denim, and khaki chinos; and for the feet, brogues, boots that keep water out, and trainers.
- px-147 is the wardrobe: the twelve garments are different, and on each day the wearer wears one of the five tops, one of the four for the legs, and one of the three pairs of shoes.
- px-148 to px-155 are the rules, each one statement over the seven days. Warm enough: the warmth of the top and of what is worn on the legs, with the temperature at 8:00 and at 20:00, comes to at least 12, and to at least 15 in a wind of 30 km/h or more. Not too warm: with the temperature at 12:00 and at 16:00, it comes to at most 22, and to at most 19 with 6 hours of sun or more. Dry feet: on a day with 2 mm of rain or more, or with an appointment outdoors, the shoes keep water out. Dressed for the day: at a formal appointment the top, what is worn on the legs, and the shoes each have formality 3, and for sport the top and the shoes each have formality 0. Colours that go: no day joins navy with black, brown with black, green with denim, or blue with green. Nothing worn twice before a laundry day: a top or what is worn on the legs is worn on no two days unless the evening of the laundry falls between them, and what is in the wash on Monday morning is worn only after that evening. Shoes rest a day: the shoes of one day are not worn on the next. Wishes worn: what the wearer wants to wear on a day is that day's top, what is worn on its legs, or its shoes.
- px-156 and px-157 are the wishes: the green jumper on St Patrick's Day, Wednesday, and the blue shirt at Saturday's dinner.

The text then has these steps:

- `run machines/airport other px-8 … px-63` and `run machines/harbour other px-8 … px-63` have each forecaster check every reading of the week, so each proves its own readings of Wednesday and does not prove the other's.
- `run machines/calendar key`, `run machines/labels key`, `run machines/rules key` and `run machines/wishes key` have the wearer's calendar, the garments' labels, the wearer's rules and the wearer's wishes prove the other statements.
- `strategy wardrobe smt-decides key` dresses the week.
- `run machines/airport-update other px-64 … px-69` has the airport station's update prove the new readings of Sunday, `aside px-50 px-51 px-52 px-53 px-55 px-56` sets the readings that they replace aside in the view file, and a second `strategy wardrobe smt-decides key` dresses Sunday again.
- `name` gives each key and each machine its name in the view file: the wearer, the forecast desk, the airport station, the harbour office, the airport station's update of Thursday, the wearer's calendar, the wardrobe's labels, the wearer's rules, the wearer's wishes, and the z3 solver.

## Two forecasters

Each forecaster proves its own readings of Wednesday and does not prove the other's, so the 14 readings of Wednesday each have an `accept` and a `reject` in the view file, and all 14 are contested and accepted. The strategy never mixes the two Wednesdays: where two trusted machines each prove a contested claim, it dresses one week for each of them, trusting that machine and not the other, and the days on which the two forecasters agree are written once. Each piece that Wednesday's weather decides therefore rests on one forecaster's readings. On the airport station's Wednesday, cold and wet, the green jumper that the wearer wishes for is warm enough. On the harbour office's Wednesday, 17 degrees with 6 hours of sun, the warmth of the outfit can come to 2 at most and must come to 2 at least, so the grey tee and the khaki chinos are forced, and the wish for the green jumper cannot hold.

## The contradiction

In the harbour office's week, z3 finds that the facts and the wishes cannot all be true, and the strategy writes the NOT of z3's minimal unsat core: the harbour office's readings of Wednesday, the rules that they break, the warmth of the garments, and the wish. `smt-decides` proves the NOT, and all its premises are accepted in the view file, so it is a contradiction, which ends when a person stops trusting the harbour office, or sets aside the wish or one of the readings. The strategy then dresses the harbour office's week without that wish. The wish, the rule that a wish is worn, and the wardrobe alone imply the green jumper on Wednesday, so that piece stays derived under either forecaster, beside the grey tee under the harbour office.

## The revision of Sunday

The airport station's update makes Sunday colder: 8 degrees at 8:00 in place of 11, and 2 hours of sun in place of 7. The view file sets the six readings that it replaces aside, so each piece of Sunday whose step rests on them stops being accepted, and the second run of the strategy dresses Sunday again from the new readings. The outfit of the old Sunday came to a warmth of 3 at most, and the new Sunday needs 4 at least, so at least one of Sunday's pieces changes, and the old piece stays in the log, no longer accepted.

## The strategy

`wardrobe` is a program of this repository, `src/bin/wardrobe.rs`, which `make install` puts in `libexec/praxis/` beside the machines. It is a strategy in the sense of [SPEC's loop of claiming](../SPEC.md#the-loop-of-claiming): it writes claims, and a machine proves each of them, so an error in the strategy can leave a claim unwritten and cannot make a claim accepted, and no view trusts the strategy. It links z3 through the crate `praxis-z3`, asks no model, and reads no network. Each run of `wardrobe` is one turn:

1. It reads the store in the view file through the core's view, with the accepted and the contested claims and the relations of [the logic kit](36-logic-kit.md).
2. It forms the weeks. Where two or more trusted machines each prove a contested claim, there is one week for each of them, in the order of their first `sign`, which trusts that machine and none of the others; otherwise there is one week.
3. In each week, for each accepted NOT whose premises are all accepted, it sets aside, in that week alone, the wishes among the NOT's premises, or, where no wish is among them, the readings and the appointments of the NOT's days, and it dresses no piece of those days.
4. It parses each accepted statement of the week as SMT-LIB and asks z3 whether the facts, and then the facts and the wishes, can all be true. Where they cannot, it writes the NOT of z3's minimal unsat core.
5. Otherwise it takes each day, each of the top, the legs and the feet that no accepted piece of the week decides, and each garment of that layer, in the order of their numbers, and asks z3 whether the facts and the accepted pieces force that garment there. The first garment forced is the turn's: the strategy writes the piece and the claim that z3's minimal core implies it, prints the claim's id on standard output, and prints the week, the day, the garment, the count of premises, and the time of the reads and of z3 on standard error.
6. Where nothing is forced, it does the same with the wishes among the known statements, the days of a wish first, and the piece is chosen with the wishes.
7. When no week has a piece left to decide, it writes nothing and prints `dressed:` with the count of the pieces of each week on standard error.

`examples/make` runs `smt-decides` on each claim that a turn prints before it starts the next turn, so the log holds, for each piece, the piece's `claim`, the step's `claim`, and the step's `sign`, in the order in which the strategy decided them.

Each turn of the strategy and each `praxis run` reads the store's view, and the core's computation of the set `needed` takes the transitive closure of the Horn graph. The week's pieces form a chain as long as the week, through the laundry and the shoes' rest, so the core computes the closure by adding, at each round, only the pairs that extend a pair that the round before added, and a round's cost follows the pairs that it adds.

## The machines

Eight machines prove the store's claims, and none asks a model.

- `airport`, `harbour` and `airport-update` each prove a reading when the assertion of the statement is one of the readings that the forecaster's source gives, and exit 1 on any other reading of the temperature, the rain, the wind, or the sun. Each exits 77 on any other claim.
- `calendar`, `labels` and `wishes` each prove a statement when its assertion is one of the dates and entries, the facts of a garment, or the wishes that the machine's source gives, exit 1 on any other statement of that kind, and exit 77 on any other claim.
- `rules` proves a statement when its whole text, its line of English included, is one of the nine rules that its source gives, and exits 77 on any other claim.
- `smt-decides` decides each claim with premises by [the exit of SMT-LIB statements](35-smt-lib.md#the-exit). It proves each step that the strategy writes, and the NOT.

The view file trusts the eight machines and both keys of the build, names each, sets the six replaced readings of Sunday aside, and has no goal. It trusts no strategy, since acceptance reads only `sign` actions.

## The relations that the view reads

[The logic kit](36-logic-kit.md) relates a statement that asserts `(= (temp 3 8) 7)` to `3` by `temp-1`, to `8` by `temp-2`, and to `7` by `temp`, and relates the statements of `date`, `rain`, `wind`, `sun`, `formal`, `sport`, `outdoor`, `wants`, `top`, `bottom` and `shoes` by the same rule, with the day as the first argument. A statement that asserts `(= (warmth navy-jumper) 4)` relates to `navy-jumper` by `warmth-1` and to `4` by `warmth`, and so do the statements of `layer`, `water`, `formality`, `colour` and `clean`. `laundry` relates the statement of the laundry to its day. A rule asserts no ground equation, so the kit relates it by none of these relations. A query names the relations as it names `premise`: `(image (converse top-1) "3")` lists the tops of Wednesday. The strategy and the view read the same statements, the strategy by parsing them and the view by these relations.

## The view `wardrobe`

The view `wardrobe` of [the web interface](23-web-interface.md#the-wardrobe) is offered for a store whose statements have the relations `date`, `temp`, `layer`, `warmth` and `formality`, and such a store opens on it. It is one module of the application, `scene/src/views/wardrobe.rs` with its sheet `wardrobe.css`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view). It has no state of its own, decides no acceptance, and chooses nothing: each piece that it draws on a day is a statement of the store.

- The week is a band of sky across the top: the readings of the temperature are dots on a line through each day, the rain is streaks, the wind strokes, and the sun a disc as wide as its hours, with a flag at the hour of each appointment and a line at the evening of the laundry.
- Under each day stands a figure in the pieces that the store holds for that day, each drawn from its garment's facts: longer sleeves and more knit lines for warmth, a collar for formality, and a tall shoe that keeps water out. On Wednesday, the two forecasters' tops stand side by side. A diamond marks each wish and each piece that a wish chose.
- Under the figures are the rules as tabs, and under them each garment hangs on the rail over its label, with its warmth, its water, its formality, its cleanness, and its colour by name. On the day of the subject, each garment worn that day moves to the large figure on the stand, each garment worn since the last laundry moves to the laundry basket, and shoes worn the day before rest, so a garment travels between the days and the laundry as the position moves.
- With a piece in focus, a ring marks each premise of the step that concludes it, a thread runs from each premise in the sky or on a day to the piece, and a line under the week says why the piece is worn that day: forced, or chosen with a wish, by the premises counted by kind.
- Dropping the trust of one forecaster in the row of the trust redresses the week in that forecaster's pieces: without the harbour office, nothing is contested or in a contradiction, and Wednesday wears the green jumper; without the airport station, Wednesday wears the grey tee beside the green jumper that the wish alone asks for, and the two are in a contradiction.

The site has the same application, the store's log, and its view file, so the wardrobe of the published store is that of a served one.

## The second wardrobe

[`examples/wardrobe-2/claims`](../examples/wardrobe-2/claims) is another person's week in the same vocabulary: a cellist at a summer festival by a lake, from Monday 12 to Sunday 18 July 2027, with one forecaster, the lakeside station, and no correction. The cellist runs round the lake on Tuesday, plays the festival's opening concert on Thursday and its closing gala on Saturday, both formal, and plays tennis on Sunday; Friday has 12 mm of rain; the laundry is on Thursday evening; and the twelve garments are a linen shirt, a silk shirt in the wash on Monday morning, a red polo shirt, a green cotton jumper, a running vest, linen trousers, running shorts, orange chinos, jeans, tan loafers, navy espadrilles, and trail shoes that keep water out. Its rules are those of the first wardrobe with a summer's thresholds, a warmth of at least 17 and at most 33, and its own colours that do not go: red with orange, tan with denim, yellow with orange, and green with denim. The text holds 143 statements. The rules force 20 of the week's 21 pieces, and the one wish, the silk shirt at the gala, chooses Saturday's top, which the rules leave between the silk shirt and the linen shirt. `examples/make` builds it with the same strategy, and the view draws it unchanged, since it reads the logic kit's relations and not the store's name.

## The tests

The tests of `machines-tests/tests/wui.rs` build the example stores with `examples/make` and read the built program through `praxis wui --scene`.

| Test | Asserts |
|---|---|
| `the_wardrobe_draws_its_week_at_each_position_and_keeps_each_place` | Both wardrobes at five positions, from the first action to the last: 7 days, 12 garments on their tags, and 9 rules; each day, each reading of the temperature, and each tag at one place; and no number of a claim and no hash in any text or title |
| `the_wardrobe_draws_each_beat_of_a_piece_and_the_week_at_its_end` | Before the first piece, the 72 facts and the 9 rules accepted and the 14 readings of Wednesday contested; at the piece's `claim`, the piece not yet accepted on its day and its garment on the stand; at its step's `claim`, each premise ringed and faint threads; at the step's `sign`, the piece derived and the threads live; and at the end, a derived piece on each layer of each day, a contradiction, and Sunday's earlier top no longer accepted |
| `the_premises_that_the_wardrobe_draws_for_a_piece_in_focus_are_those_of_its_step` | For the first, a middle, and the last accepted piece of each wardrobe in focus, the claims that the week rings are the premises of the step that supports the piece, the piece has the focus, and the line under the week says that it is forced or chosen, with no number of a claim |
| `the_wardrobe_applies_to_both_wardrobes_by_their_vocabulary_and_draws_each` | Both wardrobes open on the wardrobe, the one view that their vocabulary offers, with 21 derived pieces or more and a piece that a wish chose; the second wardrobe's 21 pieces are all derived; and the Sudoku is not offered the wardrobe |
| `the_wardrobe_dresses_the_week_that_trust_chooses_and_marks_the_dispute` | Trusting both forecasters, the 14 readings of Wednesday contested, a contradiction, and Wednesday in the green jumper and in the grey tee; without the harbour office, nothing contested or in a contradiction and the grey tee no longer accepted; without the airport station, the grey tee and the green jumper both derived, and the contradiction |

The test `the_forecasters_of_the_wardrobe_each_prove_their_own_readings_and_no_other` of `machines-tests/tests/demos.rs` runs each forecaster through `praxis run` on the airport station's reading of Wednesday at 8:00, on the harbour office's, and on a fact of a garment, and asserts that each proves its own reading, does not prove the other's, and checks no fact of a garment. The other tests of `machines-tests/tests/wui.rs` draw both wardrobes with every other example store: at three positions in both orders, with each claim of a short list in focus and no hash or number of a claim outside the hood, and with names for every machine and key of the view file.
