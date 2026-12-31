# The wedding table

The wedding table is an example store in which a strategy fills one round table of ten numbered seats from what five people say about ten named guests. Each of the five people has a key, and the named view `default` trusts none of the five keys. Each statement is one bare sentence of English, and no statement is conditional. The strategy supposes a placing, and the machine `rules-of-the-table` of the example's folder proves a NOT of each placing that the other statements refute, by reading the sentences of that one claim and asking no model and no solver. The store keeps each refuted placing with its NOT. One key states a feud of two guests and another key denies it, so a reader who trusts both keys and the machine reads a contradiction, and no claim of the store says which of the two keys is wrong. The store shows three things that Praxis does: a supposition is an ordinary statement under a key that the reader does not have to trust; a refutation is a NOT that a machine proves, and it stays in the log; and two keys that disagree are a contradiction only in a view that trusts both.

<a href="../../logs/wedding.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it.

## The store

[`examples/wedding/claims`](../examples/wedding/claims) is the whole example: one file of `praxis` commands, which one rule of the root `Makefile` runs in a copy of the folder `examples/wedding` before it runs `praxis verify` on the store. No step of the build asks a model. The strategy and the machine are Python scripts that import the standard library alone, and the build runs each with `python3`. The file makes five keys, names each in the view file, and writes 28 statements and one NOT.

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

## In the web interface

The page of the web interface for this example is not yet built. No file of the example is a page, and the store opens on [the hood](23-web-interface.md#the-hood), the graph of its claims, in `praxis wui` and in the examples' application.

## The tests

`make site` builds the store from nothing by running its file `claims`, which runs the script `strategy.py`, and runs `praxis verify` on the store. Two tests of the folder `machines-tests/tests` read the example:

- `each_machine_of_a_rule_proves_one_correct_use_of_its_rule_and_no_other_claim` of `syllogism.rs` runs the machine on one claim of each of the five forms, each of which it proves, and on six claims that it does not prove: two guests in two seats, a feud whose guests sit apart, a feud and the denial for two other guests, a wish with the taken seat as its conclusion, a wish with no third guest, and a statement without premises.
- `the_file_claims_seats_the_ten_guests_and_the_rules_prove_each_link` of `wedding.rs` runs the file `claims` in a copy of the example's folder, and reads the 46 statements of the store, the 18 placings among them, and that the named view `default` accepts each claim with premises. It then runs the strategy in a second named view that sets the feud px-26 aside, and reads the two placings that the second table adds.
