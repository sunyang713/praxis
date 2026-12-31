# The wedding table

The wedding table is an example store in which a strategy fills one round table of ten numbered seats from what five people say about ten named guests. Each of the five people has a key, and the named view `default` trusts none of the five keys. Each statement is one bare sentence of English, and no statement is conditional. The strategy supposes a placing, and the machine `rules-of-the-table` of the example's folder proves a NOT of each placing that the other statements refute, by reading the sentences of that one claim and asking no model and no solver. The store keeps each refuted placing with its NOT. One key states a feud of two guests and another key denies it, so a reader who trusts both keys and the machine reads a contradiction, and no claim of the store says which of the two keys is wrong. The store shows three things that Praxis does: a supposition is an ordinary statement under a key that the reader does not have to trust; a refutation is a NOT that a machine proves, and it stays in the log; and two keys that disagree are a contradiction only in a view that trusts both.

<a href="../../logs/wedding.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it.

## The store

[`examples/wedding/claims`](../examples/wedding/claims) is the whole store: one file of `praxis` commands, which one rule of the root `Makefile` runs in a copy of the folder `examples/wedding` before it runs `praxis verify` on the store. No step of the build asks a model. The strategy and the machine are Python scripts that import the standard library alone, and the build runs each with `python3`. The file makes five keys, names each in the view file, and writes 28 statements and one NOT.

| Key | Name in the view | Claims |
|---|---|---|
| `planner` | the planner | px-1 to px-10, the ten facts of the table; the NOT px-29; and each claim that the strategy writes |
| `bride` | the bride | px-11 to px-20, the guest list, and px-21 and px-22, two wishes |
| `groom` | the groom | px-23 and px-24, two wishes of his family |
| `mother` | the mother | px-25, px-26, and px-27, three feuds |
| `uncle` | the uncle | px-28, the denial of the feud px-26 |

A statement has one of six forms.

| Form | Example | Statements of the text |
|---|---|---|
| A fact of the table | "Seat 3 is beside seat 4." | px-1 to px-10: each seat from 1 to 9 is beside the next seat, and seat 10 is beside seat 1 |
| A fact of the list | "Ada is a guest." | px-11 to px-20: Ada, Ben, Carl, Dan, Eve, Fay, Gus, Hal, Ivy, and Jo |
| A wish | "Ada is to sit beside Ben." | px-21 and px-22, Ada beside Ben and Ada beside Eve; px-23 and px-24, Fay beside Gus and Dan beside Hal |
| A feud | "Carl and Dan are not to sit side by side." | px-25, Ben and Carl; px-26, Carl and Dan; px-27, Carl and Ivy |
| A denial of a feud | "Carl and Dan have no quarrel." | px-28 |
| A placing | "Ada sits in seat 3." | None: the strategy writes each placing |

Carl is the uncle, and Dan is his brother. The mother's key writes the feud px-26, and the uncle's key writes its denial px-28. The NOT px-29 has those two statements as its premises, and `praxis work px-29` has the machine prove it. The last line of the file runs the strategy with the planner's key.

The named view `default` trusts the key of the machine alone, names it the rules of the table, and assigns it the claims with premises. It has no goal and sets nothing aside. At the end of the log it accepts the 12 claims with premises, each on the machine's `sign`, and no statement, so it reads no contradiction. A reader chooses whom to believe by trusting keys:

- A reader who trusts the mother's key, the uncle's key, and the machine's key accepts px-26, px-28, and the NOT px-29, and reads a contradiction.
- A reader who trusts the planner's key accepts every placing, the refuted placings among them, and reads a contradiction at each NOT whose other premises the reader also accepts.

## The strategy

The strategy is one Python script, [`examples/wedding/strategy.py`](../examples/wedding/strategy.py), which the last line of the file `claims` runs and which an install does not contain. It reads and writes the store only by running the `praxis` command. It reads the statements once, with `praxis query '(minus * aside)'`, whatever key signed each, since the named view accepts none of them: a statement that the named view sets aside is no statement to the strategy. It knows a fact of the table, a guest, a wish, and a feud by the form of its sentence, and it reads no denial, so it seats the table by every feud that the store states. It keeps the table in its own memory for the length of one run, and a run takes turns until every guest of the list has a seat or the strategy is stuck. Each turn has these steps:

1. When a wish forces a seat, the turn writes that placing and the claim that concludes it, and runs the machine on the claim. A wish forces a seat when one guest of the wish has a seat, a third guest sits in one of the two seats beside it, and the other guest of the wish does not sit in the seat that is left.
2. When no wish forces a seat, the turn supposes: it takes the first guest of the list without a seat and the lowest empty seat that no earlier turn refuted for that guest, and writes the placing with the planner's key. Where a guest of one of the guest's wishes has a seat, the strategy tries only the seats beside that seat.
3. The strategy then looks for a dead end. A placing reaches one at once when a guest with whom the placed guest has a feud sits in a seat beside it. Otherwise the strategy follows in its memory the placings that the wishes force after the supposed one, until one of them puts a guest in a taken seat, in a second seat, or beside a guest of a feud.
4. At a dead end the turn writes the claims that the dead end needs: each forced placing that the dead end rests on, with the claim that concludes it, and the NOT. It runs the machine on each of those claims with `praxis work`, and when the named view accepts each of them, the placing is refuted, and the next turn supposes the next seat.
5. A supposed placing that reaches no dead end stays, and the turn writes no claim with premises for it.
6. When every seat that is left for a guest is refuted, or the machine does not prove a claim of a turn, the strategy prints `stuck:` and the reason on standard error and exits 1, and the build fails. It takes back no placing that stays.

A run of the file refutes six placings before the table is full.

| Supposed placing | Why it is refuted |
|---|---|
| Carl in seat 3 | The feud px-25 of Ben and Carl: Ben sits in seat 2 |
| Dan in seat 3 | The feud px-26 of Carl and Dan: Carl sits in seat 4 |
| Dan in seat 5 | The feud px-26 of Carl and Dan: Carl sits in seat 4 |
| Fay in seat 3 | The wish px-23 puts Gus in seat 4, where Carl sits |
| Fay in seat 5 | The wish px-23 puts Gus in seat 6, where Dan sits |
| Ivy in seat 3 | The feud px-27 of Carl and Ivy: Carl sits in seat 4 |

The run ends with Ada in seat 1, Ben in seat 2, Jo in seat 3, Carl in seat 4, Hal in seat 5, Dan in seat 6, Fay in seat 7, Gus in seat 8, Ivy in seat 9, and Eve in seat 10. Three of those placings are forced by a wish: Eve in seat 10, Hal in seat 5, and Gus in seat 8. Both refutations of a seat for Dan rest on the mother's feud px-26. In a named view that sets px-26 aside, the same script seats another table, which differs in two seats: Dan in seat 5 and Hal in seat 6. That table seats Carl and Dan side by side, so it is valid only for a reader who does not accept the feud px-26, and the table of the built store is valid with the feud and without it.

The run writes 29 claims after the 29 of the text, so the store has 58 claims: 46 statements, 18 of them placings, and 12 claims with premises, of which 7 are NOTs and 5 have a conclusion. The log has 70 actions, the 58 that write the claims and the 12 `sign` actions of the machine. One run of the file `claims` took 50 seconds on the Mac that built this page's figures, most of it in the signatures.

## The machine

`rules-of-the-table` is a Python script, [`examples/wedding/machines/rules-of-the-table`](../examples/wedding/machines/rules-of-the-table), that reads the premises and the conclusion of one claim and nothing else of the store. It knows the six forms of sentence, each by its whole text, and it proves a claim of five forms.

| Form | Premises | Conclusion |
|---|---|---|
| Two guests in one seat | Two placings of different guests in one seat | None |
| One guest in two seats | Two placings of one guest in different seats | None |
| A feud seated together | A feud of two guests, a placing of each, and the fact that the two seats are beside each other | None |
| A feud and its denial | A feud of two guests and the denial for the same two guests | None |
| A wish that forces a seat | A wish of two guests, a placing of one of them, the two facts that name the seats beside that seat, and a placing of a third guest in one of those seats | The other guest of the wish sits in the seat that is left |

The fifth form rests on one rule that the machine's text has and no statement states: a seat of a round table is beside two seats. The machine exits 1 on every other claim: a statement without premises, a claim with a sentence of another form, and a claim whose premises have none of the five forms. It reads a pair of guests and a pair of seats in either order. It proves a NOT whatever key signed its premises, so the NOT px-29 says that the feud and its denial cannot both be true, and says of neither that it is false.

## The view `seating`

The page `seating` is this example's own: its source is [`examples/wedding/seating.rs`](../examples/wedding/seating.rs) with its sheet `seating.css`, beside the file `claims`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view). No program of Praxis contains it. `praxis wui` opens the store on [the hood](23-web-interface.md#the-hood), the graph of its claims. [The examples' application](23-web-interface.md#the-examples-application), with which `make site` writes the site, offers the page for a store in which some statement is the sentence of a fact of the table, and the wedding table opens on it. The page draws the table from above. It has no state of its own, seats no guest, and tests no rule of the table: each mark is computed from the core's view at the position and at the end of the log, the log's order, the text of the store's statements, and the parts of the store's [`render` file](23-web-interface.md#the-render-file).

The page finds its statements as [the Sudoku's page](28-sudoku.md#the-view-deduction) does: it writes each sentence that it looks for and looks the sentence up among the statements of the store. It writes "Seat A is beside seat B." for A and B from 1 to 24, and the numbers of the sentences that it finds are the seats. A seat's number is a word that the page can count to, and a guest's name is a word that only the store has. The file [`examples/wedding/render`](../examples/wedding/render) therefore names the page and gives it ten parts, each the name of a guest with the number of the statement that the guest is a guest, such as `Ada px-11`. For each two guests G and H of those parts and each seat N, the page writes "G is to sit beside H.", "G and H are not to sit side by side.", and "G sits in seat N.", and a statement with that whole text is the wish, the feud, or the placing. The page parses no statement, and it draws no mark for a denial of a feud.

### The marks of the page

- **The table.** The table is the plane of [the stage](23-web-interface.md#the-stage) itself, with no box, no ground, and no frame of its own. The plane is 432 points across and 240 down. The circle has a radius of 100 points about the point 130 across and 120 down, and it is 72 lines of the plane's own drawing, each 1 px wide in `--rule`. The seats stand evenly on the circle in the order of their numbers, the lowest at the top and the others clockwise, so the ten seats of the store are 36 degrees apart and no seat moves as the position changes.
- **The seats.** A seat is a disc of 20 CSS pixels with the seat's number, and it is the button of the fact of the table that names the seat first, as seat 3 is the button of "Seat 3 is beside seat 4.". The disc is in the code of the fact's state: a solid line in `--ink` for an accepted fact, a dashed line in `--faint` for a fact not yet accepted, a dotted line for a fact set aside, a dashed line in `--mixed` for a contested fact, and a line in `--no` for a fact in a contradiction. A fact that the log does not hold at the position keeps its place hidden.
- **The guests.** A name at a seat is the button of an accepted placing of that guest in that seat, bold where a key signed it and of regular weight where it is derived. The page places a guest only where a placing is accepted, so a guest with two accepted placings has a name at each of the two seats. A name at the right of the circle is the button of the guest's statement of the list, for a guest with no accepted placing at the position. The names at the right stand in columns of five under the words "no seat accepted", each guest in the place that the order of the names fixes.
- **A placing that is tried.** A hollow name is a claim that is not accepted. A hollow name at a seat is a placing that is in the log at the position and not accepted, and that the subject is or rests on: the subject is the claim in focus, or with no claim in focus the claim of the action at the position, and the subject rests on its premises and its conclusion. Beside the hollow name, the sign ⊥ is the button of a NOT in the log at the position that has the placing as a premise: the subject where the subject is such a NOT, and otherwise the first such NOT of the log. The sign has a solid line once the machine has proved the NOT and a dashed line before. The names of one seat are a column outside the circle, in the order of the log, whose nearest edge is 14 CSS pixels from the seat's centre.
- **The wishes.** An arc outside the circle draws an accepted wish that two accepted placings meet: the wish is accepted, each of its two guests has an accepted placing, and an accepted fact of the table says that the two seats are beside each other. The page reads that fact and measures no distance between two seats. The arc is six lines of the plane's own drawing, 2 px wide in `--ink`, 6 points outside the circle over the middle half of the way between the two seats, with a round button of 10 CSS pixels at its middle.
- **The feuds.** A chord draws an accepted feud between two seats where its two guests have a name each, solid or hollow, in different seats. The chord is one line of the plane's own drawing with a button of 10 CSS pixels, a square on its corner, a quarter, a half, or three quarters of the way along it for the first, the second, or the third feud of the store. The chord is 1 px wide in `--ink`. Where a NOT in the log at the position has the feud and the two placings as premises and is accepted, the chord is 2 px wide, and where the claims that the NOT rests on are all accepted as well, the chord is in `--no`, the code of a contradiction. The page asks the core which NOTs hold, by `read.upheld()`, and tests no two seats for being side by side.
- **The focus.** A press on a disc, a name, a sign, or the button of an arc or a chord puts the focus on its claim. The mark of the claim in focus has a ring or a line in `--focus`, each premise of the subject has a 1 px ring in `--muted` or a line 3 px wide, and the mark of the claim of the action at the position has a bar or a heavier line in `--ink`. The first line of the notes says what the subject is and what its state is at the position, and the second says in a few sentences what each mark means.
- **The zoom.** The sheet divides by `--zoom`, the camera's scale that the renderer writes on the plane. Each disc, name, sign, and button is scaled by 1 / `--zoom` about the point of the plane that it marks, and the marks of one seat are scaled together about the seat's centre, so every distance between two marks of one seat is the same at every scale. The circle, each arc, and each chord are lines of the plane 1 / `--zoom` as wide. Zooming in moves the seats apart under marks of one size.

### Size

The sheet gives the notes the narrower of 40 characters and 22 hundredths of the window's width. A window of 1000 by 700 points gives the stage about 780 by 502 CSS pixels, and the plane opens at the scale 1.62 with 40 CSS pixels at its left and right, so the drawing fills the stage's width and 389 of its 502 CSS pixels of height. At that scale the circle has a radius of 162 CSS pixels and two neighbouring seats are 100 CSS pixels apart. A name is a cell of 48 by 18 CSS pixels with 14 px text, and a sign adds 18 CSS pixels to the width of its seat's column. The column of five names with a sign at seat 3, the most that this store states of one seat, reaches from 23 to 113 CSS pixels above the table's middle line and 244 CSS pixels to the right of the table's centre; a column of five names at seat 4 would begin 23 CSS pixels below the middle line, and the names at the right begin 259 CSS pixels from the centre, in rows 58 CSS pixels apart and columns 113 apart. The same column at seat 8 or 9 ends 244 CSS pixels to the left of the centre, and the stage's left edge is 251 from it. The top and the bottom seats have 89 CSS pixels to the stage's edge, room for four names. The button of an arc is 10 CSS pixels outside the circle, and the three buttons of the chords of two neighbouring seats are 25 CSS pixels apart.

A window of 2544 by 1281 points gives the stage about 1075 CSS pixels of height, and the plane opens at the scale 4.1 with 40 CSS pixels above and below it, so the drawing fills the stage's height and about 1790 CSS pixels of its width. At that scale the circle has a radius of 414 CSS pixels, two neighbouring seats are 256 CSS pixels apart, and the marks of each seat have the sizes and the distances of the smaller window.

The page reads no width of a name from a browser: these sizes take a name of 14 px text to be at most 38 CSS pixels wide, which holds for the ten names of the store, of at most four letters. A longer name is drawn whole and reaches past its cell. No browser has drawn the page yet, and no test reads its scene.

### Reading the store on the page

- In the named view `default`, which trusts the machine alone, no placing is accepted. The ten guests stand at the right of the circle, hollow, and the ten discs are dashed. The page draws no arc and no chord.
- Trusting the planner's key accepts the ten facts and the 18 placings, the refuted placings among them, so seat 3 has five names. Trusting the bride's and the groom's keys as well draws an arc for each wish that two of those placings meet, and trusting the mother's key draws a chord for each of her feuds between each two seats of its guests, in `--no` where the placings are a feud seated together.
- Dropping the trust in the mother's key then removes exactly the chords of px-25, px-26, and px-27, the statements of her key, and leaves each name and each arc in place.
- Stepping through the log in a view that trusts the mother's key and not the planner's shows the table being tried. At the action that writes "Carl sits in seat 3.", a hollow Carl enters seat 3. At the action that writes the NOT of that placing, a hollow Ben enters seat 2, the chord of the feud px-25 appears between the two seats, and each of the two names has a dashed sign ⊥. At the `sign` of the machine on the NOT, the chord is 2 px wide and the signs are solid. At the next action, which writes the next placing, the two names and the chord leave.

## The tests

`make site` builds the store from nothing by running its file `claims`, which runs the script `strategy.py`, and runs `praxis verify` on the store. Two tests of the folder `machines-tests/tests` read the example:

- `each_machine_of_a_rule_proves_one_correct_use_of_its_rule_and_no_other_claim` of `syllogism.rs` runs the machine on one claim of each of the five forms, each of which it proves, and on six claims that it does not prove: two guests in two seats, a feud whose guests sit apart, a feud and the denial for two other guests, a wish with the taken seat as its conclusion, a wish with no third guest, and a statement without premises.
- `the_file_claims_seats_the_ten_guests_and_the_rules_prove_each_link` of `wedding.rs` runs the file `claims` in a copy of the example's folder, and reads the 46 statements of the store, the 18 placings among them, and that the named view `default` accepts each claim with premises. It then runs the strategy in a second named view that sets the feud px-26 aside, and reads the two placings that the second table adds.
