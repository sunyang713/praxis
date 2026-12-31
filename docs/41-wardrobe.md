# The wardrobe

The wardrobe is an example store that decides what the wearer wears on each day of one week, from the week's forecasts, the wearer's twelve garments, the wearer's calendar, and the wearer's rules. Each statement is one bare sentence of English, and no statement is a formula. Five keys sign the facts, each the key of a person or of a source: the airport station, the harbour office, the wearer's calendar, the wardrobe's labels, and the wearer, who signs the rules and the wishes. Each rule is a ground sentence: one sentence for the rule as it applies to one day, to one pair of days, or to one pair of colours. A strategy, a Python script, writes every other sentence with the valet's key, which no view trusts, and the machine `rules-of-the-wardrobe` of the example's folder proves each step by reading the forms of the step's sentences. The machine proves a step only when it is one use of one rule, a step has at most six premises, and the build calls no solver and fetches no package. A day's outfit is reached by elimination: a rule denies a garment in a place on a day, and when the denials of a place leave one garment, a step concludes that the wearer wears it. Two forecasters disagree about Wednesday, so a view that trusts both reads a contradiction for each pair of their readings. Under the harbour office's Wednesday a rule denies the green jumper that the wearer wishes for, which is a contradiction of two sentences. The airport station revises Sunday later in the log, so the first top of Sunday stops being accepted. [The web interface](23-web-interface.md) opens the store on [the score](23-web-interface.md#the-score), a sheet with a row for each garment and a column for each day.

The logs of the built stores, <a href="../../logs/wardrobe.txt">of the first wardrobe</a> and <a href="../../logs/wardrobe-2.txt">of the second</a>, are the text that `praxis log` prints for each; `make site` writes that text into the site, and no file of the tree contains it.

Both weeks, with their forecasts, garments, calendars, and rules, are invented for the examples.

## The store

[`examples/wardrobe/claims`](../examples/wardrobe/claims) is the whole store: one file of `praxis` commands, which one rule of the root `Makefile` runs in a copy of the folder `examples/wardrobe` before it runs `praxis verify` on the store. No step of the build asks a model or a solver, and no step reads the network. The strategy and the machine are Python scripts that import the standard library alone, and the build runs each with `python3`. The file makes six keys, names each in the view file, writes 141 statements, and runs the strategy three times. It then writes the six readings of the airport station's update and runs the strategy, sets aside the six readings that the update replaces, and runs the strategy once more.

| Key | Name in the view | Statements |
|---|---|---|
| `airport` | the airport station | px-1 to px-45: for each day, the temperature at 8:00, 12:00, 16:00, and 20:00, the wind, and the sun, and the rain of Monday, Wednesday, and Friday. Later in the file, the six readings of its update of Sunday |
| `harbour` | the harbour office | px-46 to px-52: seven readings of Wednesday |
| `calendar` | the wearer's calendar | px-53 to px-57: four appointments and the evening of the laundry |
| `labels` | the wardrobe's labels | px-58 to px-83: 9 warmths, 11 formalities, 4 colours, and the 2 pairs of shoes that water gets into |
| `wearer` | the wearer | px-84 to px-141: the garment in the wash, the lists, the rules, and the two wishes |
| `valet` | the valet | Each claim that the strategy writes |

Each statement names everything that it is about: a day by its date, a garment by its name, and the place of a garment by one of three words, `top`, `legwear`, and `footwear`. The text has statements of 21 forms.

| Form | Example | Statements of the text |
|---|---|---|
| A reading of the temperature | "At 8:00 on Monday 15 March 2027 the temperature is 7 degrees Celsius." | 28 of the airport station, 4 of the harbour office, and 4 of the update |
| A reading of the rain | "On Monday 15 March 2027, 2 mm of rain falls." | 3 of the airport station, and the harbour office's "On Wednesday 17 March 2027 no rain falls." |
| A reading of the wind | "On Monday 15 March 2027 the wind blows at 10 km/h." | 7 of the airport station, 1 of the harbour office, and 1 of the update |
| A reading of the sun | "On Thursday 18 March 2027 the sun shines for 6 hours." | 7 of the airport station, one of them "On Wednesday 17 March 2027 the sun does not shine.", 1 of the harbour office, and 1 of the update |
| An appointment | "On Tuesday 16 March 2027 at 10:00 the wearer meets the board of the credit union, a formal appointment." | 4: the board on Tuesday and a friend's sixtieth birthday on Saturday, both formal; a run of 8 km on Thursday, "which is sport"; and a walk of 15 km on Sunday, "an appointment outdoors" |
| The laundry | "The wearer does the laundry on the evening of Wednesday 17 March 2027." | 1 |
| A warmth | "The warmth of the navy jumper is 4." | 9: each top and each garment of the legwear, from 1 to 4 |
| A formality | "The formality of the brogues is 3." | 11, from 0 to 3 |
| A colour | "The colour of the boots is brown." | 4 |
| Footwear that water gets into | "Water gets into the brogues." | 2: the brogues and the trainers |
| A garment in the wash | "Until the laundry is done, the blue shirt is in the wash and cannot be worn." | 1 |
| The list of a place | "On Monday 15 March 2027 the wearer's footwear is one of the brogues, the boots or the trainers." | 20: the top, the legwear, and the footwear of each day but the top of Saturday |
| The rule of the cold | "On Monday 15 March 2027 the warmth of the top and of the legwear, with the temperature at 8:00 and at 20:00, comes to at least 12, and to at least 15 when the wind blows at 30 km/h or more." | 7, one for each day |
| The rule of the heat | "On Monday 15 March 2027 the warmth of the top and of the legwear, with the temperature at 12:00 and at 16:00, comes to at most 22, and to at most 19 when the sun shines for 6 hours or more." | 7, one for each day |
| The rule of dry feet | "On Monday 15 March 2027 the footwear keeps water out if 2 mm of rain or more falls or the wearer has an appointment outdoors." | 4: Monday, Wednesday, Friday, and Sunday |
| The rule of dress | "On Tuesday 16 March 2027 the top, the legwear and the footwear each have formality 3 at a formal appointment, and the top and the footwear each have formality 0 for sport." | 3: Tuesday, Thursday, and Saturday |
| The rule of two colours | "The wearer does not wear brown with black on one day." | 2: brown with black, and green with denim |
| The rule of two days | "No top and no legwear is worn on both Monday 15 March 2027 and Tuesday 16 March 2027 unless the laundry is done between them." | 8 |
| The rule of rest | "No footwear is worn on both Tuesday 16 March 2027 and Wednesday 17 March 2027." | 2: Tuesday with Wednesday, and Wednesday with Thursday |
| The rule of a wish | "On Wednesday 17 March 2027 the wearer wears what the wearer wants." | 2: Wednesday and Saturday |
| A wish | "On Wednesday 17 March 2027 the wearer wants the green jumper as the top." | 2: the green jumper on Wednesday, and the blue shirt as the top of Saturday |

The tops are the white shirt, the blue shirt, the navy jumper, the green jumper, and the grey tee. The legwear is the grey trousers, the black jeans, the blue jeans, and the khaki chinos. The footwear is the brogues, the boots, and the trainers.

The strategy writes statements of six more forms, each the conclusion of a step.

| Form | Example |
|---|---|
| A least warmth | "On Monday 15 March 2027 the top and the legwear have a warmth of at least 5 together." |
| A most warmth | "On Thursday 18 March 2027 the top and the legwear have a warmth of at most 3 together." |
| A garment that is worn | "On Monday 15 March 2027 the wearer's footwear is the boots." |
| A garment that is not worn | "On Monday 15 March 2027 the wearer's footwear is not the brogues." |
| A conditional sentence | "If on Friday 19 March 2027 the wearer's top is the white shirt, the wearer's legwear is not the blue jeans." |
| A verdict | "On Monday 15 March 2027 the wearer is warm enough." and "On Monday 15 March 2027 the wearer is not too warm." |

A rule of the wearer holds for every day, every pair of days, or every pair of colours, and the text states the rule once for each day or pair that a step uses, and for no other. It states the rule of two days for 8 of the 9 pairs of days that no laundry separates, the rule of rest for 2 of the 6 pairs of neighbouring days, the list of a place for 20 of the 21 places, the formality of 11 of the 12 garments, and the rain of the days on which rain falls. A step or a NOT uses every statement of the store: [the test](#the-tests) asserts that each statement is a premise or the conclusion of a claim.

## The strategy

The strategy is one Python script, [`examples/wardrobe/strategy.py`](../examples/wardrobe/strategy.py), which the file `claims` runs and which an install does not contain. It is a strategy in the sense of [SPEC's loop of claiming](../SPEC.md#the-loop-of-claiming): it writes claims, and a machine proves each of them, so an error in the strategy can leave a claim unwritten and cannot make a claim accepted, and no view trusts the key that the strategy writes with. It reads and writes the store only by running the `praxis` command. It knows a sentence by its form, and it reads the forms with the machine's own function: it loads the file `machines/rules-of-the-wardrobe` beside it and calls the function `read` of that file, so the strategy and the machine read each sentence alike. It asks no model and no solver. A run of the script takes turns until a turn finds no step, and a turn writes one claim. Each turn has these steps:

1. It runs `praxis query accepted`, which reads the named view of its option `--view`, or the named view `default`, and `praxis query '(minus * (image (converse premise) *))'`, which lists each statement of the store with its number.
2. Where the view accepts the sentence that a garment is worn in a place on a day and the sentence that it is not, the turn writes the NOT of the two sentences, unless a claim of the store has both as premises. From then on the run reads the answer of a query of the form `(accepted (minus * S))`, where S is each such sentence of a garment that is worn, so no later step of the run rests on that sentence or on a sentence that follows from it.
3. Where the view accepts two readings of one quantity that differ, the turn writes the NOT of the two readings, unless a claim of the store has both as premises. The strategy uses neither reading, and it uses no bound of a day for which the view accepts two bounds of one kind.
4. Otherwise the turn writes the first step that it finds, in this order: a least or a most warmth of a day; the garment of a wish; the denial of a garment that the view accepts as worn; the one garment that the denials of a place leave; the denial of a garment of a place that has no accepted garment; a conditional sentence and, once the store has each conditional sentence that it needs, the denial that they give; and a verdict. It seeks the denial of a garment by the rules in one order: the wash, the formality, the water, the colours, the two days, the rest, too warm alone, and too cold or too warm with the garment of the other place.
5. The turn writes the step's conclusion as a statement where the store does not hold it, writes the claim, and runs `praxis work` on the claim, so the log holds each step with the `sign` of the machine directly after it.
6. A turn that finds no step prints `dressed:` and each garment that the view accepts as worn on standard error, and the run exits 0. A turn that finds a step that an earlier turn of the run wrote prints `stuck:` on standard error, since the machine has not proved that step, and the run exits 1, and the build fails.

The file `claims` runs the script five times with the key `valet`.

| Run | Named view | What the run writes |
|---|---|---|
| 1 | `airport` | The bounds of each day, the garment of each wish, the outfit of each day, and the two verdicts of each day |
| 2 | `harbour` | The two bounds of the harbour office's Wednesday, the denial of the green jumper on Wednesday, the NOT of that denial and the wished green jumper, and the outfit and the verdicts of that Wednesday |
| 3 | `default` | The seven NOTs of the readings of Wednesday on which the two forecasters differ, and each step that the view lacks once no step rests on the wished green jumper |
| 4 | `airport` | The six NOTs of the readings of Sunday that the update replaces |
| 5 | `airport` | The bounds, the top, and the verdicts of the new Sunday |

A place is settled by elimination. On Monday 2 mm of rain falls, so the rule of dry feet denies the brogues and the trainers, each by one step, and a third step concludes the boots from the list of the three and the two denials. Where no rule denies a garment outright, the strategy supposes it. On Friday the day's least warmth is 6, and the white shirt is too cold with the blue jeans and too cold with the khaki chinos. Two steps conclude the two conditional sentences, such as "If on Friday 19 March 2027 the wearer's top is the white shirt, the wearer's legwear is not the blue jeans.", each from the least warmth and the two warmths, which the view accepts. A third step concludes that the top is not the white shirt, from the list of Friday's legwear, the two accepted denials of the grey trousers and the black jeans, and the two conditional sentences. No step rests on the supposed sentence itself, which no claim of the store concludes.

## The machine

`rules-of-the-wardrobe` is a Python script, [`examples/wardrobe/machines/rules-of-the-wardrobe`](../examples/wardrobe/machines/rules-of-the-wardrobe), that reads the premises and the conclusion of one claim and nothing else of the store. It knows each form of sentence by its whole text, reads the numbers, the dates, and the names out of the sentences, and proves a claim that is one use of one of these rules.

| Rule | Premises | Conclusion |
|---|---|---|
| The least warmth | The rule of the cold of a day, the day's temperatures at the rule's two hours, and the day's wind | The day's least warmth: the rule's figure less the lower temperature |
| The most warmth | The rule of the heat of a day, the day's temperatures at the rule's two hours, and the day's sun | The day's most warmth: the rule's figure less the higher temperature |
| A wish granted | A wish and the rule of a wish of its day | The garment is worn in the place of the wish |
| In the wash | A garment in the wash and the laundry | The garment is not worn on a day up to the day of the laundry |
| Not dressed for a formal appointment | The rule of dress of a day, a formal appointment of the day, and a formality that is not the rule's | The garment is not worn on that day |
| Not dressed for sport | The rule of dress of a day, the day's sport, and a formality that is not the rule's | The garment is not the top and not the footwear of that day |
| Water gets in on a day of rain | The rule of dry feet of a day, a reading of the day's rain of the rule's amount or more, and a garment that water gets into | The garment is not the footwear of that day |
| Water gets in outdoors | The rule of dry feet of a day, an appointment outdoors of the day, and a garment that water gets into | The garment is not the footwear of that day |
| Worn on another day | The rule of two days, the laundry, whose evening is not between the two days, and a garment that is the top or the legwear of one of the days | The garment is not worn in that place on the other day |
| Footwear rests | The rule of rest of two days and the footwear of one of them | The garment is not the footwear of the other day |
| Two colours | The rule of two colours, a garment that is worn on a day, its colour, and the colour of a second garment | The second garment is not worn on that day |
| Too warm alone | A most warmth of a day and a warmth above it | The garment is not the top and not the legwear of that day |
| Too cold or too warm with a garment | A least or a most warmth of a day, the top or the legwear of the day, and the warmths of that garment and of a second | The second garment is not worn in the other of the two places |
| Too cold or too warm together | A least or a most warmth of a day and the warmths of two garments | A conditional sentence: if one is the top, the other is not the legwear, or the same with the places exchanged |
| Nothing is left | The list of a place, the denial of some of its garments, and for each other garment of the list a conditional sentence with one supposed sentence | The supposed sentence's garment is not worn in its place |
| The one left | The list of a place and the denial of each of its garments but one | That garment is worn in the place |
| A verdict | A least or a most warmth of a day, the top and the legwear of the day, and their two warmths | The wearer is warm enough, or is not too warm, on that day |
| Two readings | Two readings of one quantity, of one day and one hour, that differ | None |
| Worn and not worn | The sentence that a garment is worn in a place on a day, and the sentence that it is not | None |

The rule "nothing is left" has the most premises, the list and one sentence for each of its garments: six for a list of five tops. The machine exits 1 on every other claim: a statement without premises, a claim with a sentence of another form, and a claim whose sentences are a use of none of the rules. It proves a NOT whatever key signed its premises, so the NOT of two readings says that the two cannot both be true, and says of neither that it is false.

## The named views

The store has three named views, and each trusts the key of the machine and assigns it the claims with premises.

| Named view | Other keys that it trusts | What it accepts at the end of the log |
|---|---|---|
| `airport` | The airport station, the calendar, the labels, and the wearer | The 21 garments of the airport station's week, and no contradiction. It sets the six replaced readings of Sunday aside |
| `harbour` | The harbour office, the calendar, the labels, and the wearer | Each sentence that needs no reading of the airport station, the harbour office's Wednesday with the grey tee, and one contradiction: the wished green jumper and its denial |
| `default` | Both forecasters, the calendar, the labels, and the wearer | The 21 garments of the airport station's week and the grey tee on Wednesday. Each of its contradictions is about Wednesday. It sets the six replaced readings of Sunday aside |

The airport station's week, at the end of the log:

| Day | Top | Legwear | Footwear |
|---|---|---|---|
| Monday 15 March 2027 | the navy jumper | the blue jeans | the boots |
| Tuesday 16 March 2027 | the white shirt | the grey trousers | the brogues |
| Wednesday 17 March 2027 | the green jumper | the khaki chinos | the boots |
| Thursday 18 March 2027 | the grey tee | the black jeans | the trainers |
| Friday 19 March 2027 | the navy jumper | the blue jeans | the boots |
| Saturday 20 March 2027 | the blue shirt | the grey trousers | the brogues |
| Sunday 21 March 2027 | the green jumper | the khaki chinos | the boots |

- **Two forecasters.** The harbour office reads Wednesday at 10, 15, 17, and 12 degrees with no rain, a wind of 10 km/h, and 6 hours of sun, against the airport station's 7, 9, 10, and 8 degrees, 9 mm of rain, a wind of 25 km/h, and no sun. Each of the seven pairs is the two premises of a NOT, and a view that trusts both keys reads seven contradictions. The harbour office gives no reading of another day, so the named view `harbour` has no bound of another day.
- **The wish.** The harbour office's readings give Wednesday a most warmth of 2, and the warmth of the green jumper is 4, so the rule "too warm alone" denies it. The wish and the rule of a wish conclude that the top of Wednesday is the green jumper, so the two sentences are the premises of a NOT, and a view that trusts the harbour office and the wearer reads a contradiction. It ends when a reader stops trusting the harbour office or sets the wish aside. The denials leave the grey tee, which that view accepts as well.
- **The revision of Sunday.** The airport station's update reads Sunday at 8, 11, 12, and 9 degrees with a wind of 15 km/h and 2 hours of sun, in place of 11, 15, 16, and 12 degrees, 5 km/h, and 7 hours. Each new reading and the reading that it replaces are the premises of a NOT, and the file sets the six older readings aside. The first Sunday had a most warmth of 3, and its top was the white shirt. The new Sunday has a least warmth of 4, the white shirt is too cold with the khaki chinos, and the denials leave the green jumper. The sentence of the white shirt stays in the log, and no view that sets the older readings aside accepts it.

## In the web interface

The page `score` is this example's own: its source is [`examples/wardrobe/score.rs`](../examples/wardrobe/score.rs) with its sheet `score.css`, beside the file `claims`, and no program of Praxis contains it. `praxis wui` opens each wardrobe on [the hood](23-web-interface.md#the-hood). In [the examples' application](23-web-interface.md#the-examples-application), with which `make site` writes the site, both wardrobes open on [the score](23-web-interface.md#the-score) and have the hood under it. The file [`examples/wardrobe/render`](../examples/wardrobe/render) names the page and gives it the days, the hours, and the garments of the store, from which the page writes each sentence that it looks up. The notes at the left of the sheet give the account of the step at the position: its kind and the key that wrote it, its sentences whole with the state of each, and one line that says what the view answers about it.

## The second wardrobe

[`examples/wardrobe-2/claims`](../examples/wardrobe-2/claims) is another person's week in the same forms of sentence: a cellist at a summer festival by a lake, from Monday 12 to Sunday 18 July 2027, with one forecaster, the lakeside station, and no update. The cellist runs round the lake on Tuesday, plays the festival's opening concert on Thursday and its closing gala on Saturday, both formal, and plays tennis on Sunday; Friday has 12 mm of rain; and the laundry is on Thursday evening. The tops are the linen shirt, the silk shirt, which is in the wash until the laundry, the polo shirt, the cotton jumper, and the running vest; the legwear is the linen trousers, the running shorts, the chinos, and the jeans; and the footwear is the loafers, the espadrilles, and the trail shoes. Its rules of warmth have a summer's figures, at least 17 and at most 33, or 30 in the sun, and its rules of two colours are red with orange, tan with denim, yellow with orange, and green with denim. The text holds 133 statements under four keys, `lakeside`, `diary`, `labels`, and `cellist`, and the file runs the first wardrobe's script, `../wardrobe/strategy.py`, once, with the key `valet` and through the named view `default`, which trusts those four keys and the first wardrobe's machine, `../wardrobe/machines/rules-of-the-wardrobe`. The store has no file of a machine of its own and no NOT.

| Day | Top | Legwear | Footwear |
|---|---|---|---|
| Monday 12 July 2027 | the polo shirt | the jeans | the espadrilles |
| Tuesday 13 July 2027 | the running vest | the running shorts | the trail shoes |
| Wednesday 14 July 2027 | the cotton jumper | the chinos | the espadrilles |
| Thursday 15 July 2027 | the linen shirt | the linen trousers | the loafers |
| Friday 16 July 2027 | the cotton jumper | the chinos | the trail shoes |
| Saturday 17 July 2027 | the silk shirt | the linen trousers | the loafers |
| Sunday 18 July 2027 | the running vest | the running shorts | the trail shoes |

The one wish, the silk shirt as the top of the gala's Saturday, settles the one place that the rules leave open, between the silk shirt and the linen shirt.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, and runs `praxis verify` on each. The test `the_rules_prove_one_use_of_one_rule_and_the_two_files_claims_dress_each_week` of `machines-tests/tests/wardrobe.rs` reads the example in two parts:

- It runs the machine on 31 claims: 19 claims that the machine proves, one use of each rule, and 12 claims that it does not prove, among them a least warmth of another sum, a garment in the wash on a day after the laundry, a formality that is the rule's, the legwear of a day of sport, a garment worn on two days that the laundry separates, a list with two garments left, a list with one garment that nothing denies, two readings of two hours, and a statement without premises.
- It runs each file `claims` in a copy of the two folders, both at one time, and reads that each statement of each store is a premise or the conclusion of a claim, and that the named view `default` accepts each claim with premises. It reads the 21 garments of the airport station's week in the named view `airport` and no other garment there, the same 21 and the grey tee of Wednesday in the named view `default`, no contradiction in `airport`, the one contradiction of `harbour`, and that each contradiction of `default` is about Wednesday. It reads that the store holds the white shirt of the first Sunday and that `default` does not accept it, and that `default` accepts a conditional sentence about Friday. It reads the 21 garments of the second wardrobe and no contradiction there.

`make check` took 327 seconds before this test and 726 seconds with it on the Mac that ran both, and most of the difference is the signatures of the two builds. No test draws the score.
