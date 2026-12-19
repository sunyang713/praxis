# The Sudoku

The Sudoku is an example store in which a strategy solves a printed puzzle by asking z3 for one cell at a time, and a machine that computes proves each step. Its text states the rule, the 34 cells that the puzzle prints, and the goal, and the build deduces the other 47 cells. Its statements are [SMT-LIB](35-smt-lib.md), the machine `smt-decides` proves each step with z3 and asks no model, and the view `deduction` of [the web interface](23-web-interface.md) draws the store as the puzzle's board, each digit a claim, from the named relations of [the logic kit](36-logic-kit.md). The log is in the order of deduction, so the timeline fills the board in one cell at a time, in the order in which the strategy deduced the cells, and opens each cell on the premises that force it. The board shows three things that Praxis does: a strategy writes claims and needs no trust, since a machine proves each of them; a statement is derived from accepted statements, down to the printed cells; and a goal is accepted when the claims that it needs are accepted.

## The store

[`examples/sudoku/claims`](../examples/sudoku/claims) is the store's text, and `examples/make` builds the store and the store's view file from that text alone. No step of the build asks a model, and z3 is linked into `smt-decides` and into the strategy, so the build needs no `claude` and no `z3` on `PATH`. A statement of the file continues on each line that begins with a space. The text holds 36 statements and seven more steps:

- `run machines/printed key px-1 … px-35` has the machine `printed` prove the rule and the 34 printed cells.
- `goal px-36` makes px-36 the goal of the view file.
- `strategy sudoku smt-decides key` runs the strategy `sudoku`, has `smt-decides` prove each claim that the strategy prints, and runs the strategy again, until the strategy prints no claim.
- `name key the player`, `name other a second player`, `name machines/printed the printed puzzle`, and `name smt-decides the z3 solver` give the build's two keys and the two machines their names in the view file, which [the web interface](23-web-interface.md) shows in place of each hash.

The store contains 83 statements and 48 claims with a conclusion, 131 claims in all, and its log holds 214 actions: 131 `claim` actions, the 35 `sign` actions of `printed`, and the 48 `sign` actions of `smt-decides`.

Each cell is a statement that declares the function `cell` from a row and a column to a digit, and that gives its English in a comment on its first line, as [SMT-LIB statements](35-smt-lib.md#a-line-of-english) asks:

```smt2
; The cell at row 7, column 2 of the puzzle holds 3.
(declare-fun cell (Int Int) Int)
(assert (= (cell 7 2) 3))
```

- px-1 is the rule, one statement with one assertion: each of the 81 cells equals one of the nine digits, `(or (= (cell R C) 1) … (= (cell R C) 9))`, and `distinct` holds of the nine cells of each row, each column, and each box of three rows and three columns. Its English is "In the puzzle, each cell holds one digit from 1 to 9, and the nine cells of each row, each column, and each box of three rows and three columns hold nine different digits."
- px-2 to px-35 are the 34 cells that the puzzle prints, row by row, each of the form above.
- px-36 is the goal, one statement with one assertion: the assertion of the rule and an equation for each printed cell. Its English is "The 81 cells of the puzzle hold a solution of it: each cell holds one digit from 1 to 9, the nine cells of each row, each column, and each box of three rows and three columns hold nine different digits, and each cell that the puzzle prints holds its printed digit."
- px-37 to px-129, the odd numbers, are the 47 cells that the strategy deduces, in the order of deduction. px-38 to px-130, the even numbers, are the steps: each concludes the cell numbered just before it from the premises that z3 needed.
- px-131 concludes the goal px-36 from the 81 cells.

The text states no deduced cell and no claim with premises. The strategy writes those claims, so the store records a solve, and not a solution that its text writes down.

## The strategy

`sudoku` is a program of this repository, `src/bin/sudoku.rs`, which `make install` puts in `libexec/praxis/` beside the machines. It is a strategy in the sense of [SPEC's loop of claiming](../SPEC.md#the-loop-of-claiming): it writes claims, and a machine proves each of them, so an error in the strategy can leave a claim unwritten and cannot make a claim accepted, and no view trusts the strategy. It links z3 through the crate `praxis-z3`, asks no model, and reads no network. Each run of `sudoku` is one turn:

1. It reads the store in the view file through the core's functions, and reads the cells from the logic kit's relations `cell-1`, `cell-2`, and `cell`. A cell is empty when no accepted statement gives its digit.
2. When every goal of the view is accepted, it writes nothing, prints `solved: the goal px-36 is accepted` on standard error, and exits 0.
3. When a cell is empty, it gives z3 the accepted statements other than the goal, which are the rule and the accepted cells. It takes the empty cells row by row, and the digits 1 to 9 in each cell, and asks z3 whether those statements imply that the cell holds the digit. The first cell and digit that z3 proves are the turn's, and z3's unsat core, which the setting `smt.core.minimize` of `praxis-z3` makes minimal, gives the step's premises. The strategy writes the cell and the claim that the premises imply the cell, prints the claim's id on standard output, and prints the cell, the count of premises, and z3's time on standard error.
4. When no cell is empty, it gives z3 the 81 accepted cells alone, asks whether they imply the goal, and writes the claim that z3's core implies the goal. The rule is no premise of that claim, so the goal needs every cell.
5. When z3 forces no empty cell, it writes nothing, prints `stuck:` and the count of the empty cells on standard error, and exits 1, and the build fails.

`examples/make` runs `smt-decides` on each claim that a turn prints before it starts the next turn. The loop of claiming and the loop of work of SPEC therefore stay two programs that meet only in the store, and the log holds, for each deduced cell, the cell's `claim`, the step's `claim`, and the step's `sign`, after the 36 statements of the text and the 35 `sign` actions of `printed`.

The puzzle has one solution, and z3 decides each question completely, so the rule and the printed cells force every empty cell from the first turn, and z3 forces the first empty cell that the strategy asks about at each turn. The order in which the strategy considers the cells, row by row, is therefore the order of deduction, and no build of this puzzle reaches step 5. The premises differ from step to step: px-38 concludes that row 1, column 3 holds 4 from the rule and 7 printed cells, 37 of the 47 steps have the rule and 8 cells as premises, and the two largest, px-52 and px-66, have the rule and 22 cells.

The same text builds the same log on every build. z3 runs with the seed 0, and the strategy considers the cells and the digits in one order and gives z3 the statements in the order of their numbers, so two builds write the same 131 claims and the same 214 actions in the same order. The actions of two builds differ only in their keys, their predecessors, and their signatures, which each build's own keys make.

## The machines

Two machines prove the store's claims, and neither asks a model.

- `printed` proves the rule and the 34 printed cells, each by the whole text of its statement, its line of English included, and proves no other statement. It exits 77 on a claim with premises.
- `smt-decides` computes: z3 decides each claim with premises by [the exit of SMT-LIB statements](35-smt-lib.md#the-exit). `examples/make` takes it from the folder that `praxis help --machines` prints, the folder of the build or of the install, so the view trusts it by the hash of its own bytes. It proves each of the 48 claims with premises, so each of the 47 deduced cells and the goal are derived.

The rule writes each cell's digits as nine equations and not as the bounds `(<= 1 (cell R C) 9)`. A minimal unsat core costs one satisfiable check for each premise that it keeps, both when the strategy asks z3 for a step's premises and when `smt-decides` proves the step, and in each of those checks z3 has to find a whole grid that keeps the rule and the other premises. With the bounds, an earlier build of the Sudoku spent 1,437 seconds in its 50 runs of `smt-decides`, 38 of them at the limit of 30 seconds. With the nine equations, z3 answers each question in milliseconds, and `examples/make` builds the Sudoku in 27 seconds, most of it in the 83 runs of `praxis run`. [SMT-LIB statements](35-smt-lib.md#the-sudokus-solve) gives the figures of each step.

The view file trusts the two machines and both keys of the build, names each, sets nothing aside, and has the goal px-36. It trusts no strategy, since acceptance reads only `sign` actions.

| View | Accepted statements |
|---|---|
| The view file, at the end of the log | 83: the rule, the 34 printed cells, the 47 deduced cells, and the goal px-36 |
| The view file, at position 107, half the log | 47: the rule, the 34 printed cells, and the first 12 deduced cells |
| The view file, at position 71, after the last `sign` of `printed` | 35: the rule and the printed cells |
| The machine `smt-decides` not trusted | 35: the rule and the printed cells |

## The relations that the board reads

A board needs each claim's place, which the log does not contain. SPEC's kits supply it: "A *named relation* is a relation that a kit computes and an interface adds to a query", and "acceptance does not depend on it". [The logic kit](36-logic-kit.md), `kit/src/logic.rs`, reads each statement with the parser of `smt-decides`. It relates a statement that asserts `(= (cell R C) D)` to R by `cell-1`, to C by `cell-2`, and to D by `cell`, and relates each statement to its line of English by `reading`. A view carries the named relations that an interface adds beside the core's four, and the web interface adds the kit's to every view that it reads, so a query names them as it names `premise`: `(image (converse cell-1) "3")` lists the 9 statements about row 3, and `(image cell "px-23")` answers `3`. A member that is no claim, such as a digit, is a member of a query's answer as a machine is. The page of the logic kit states every relation, and more queries that traverse the Sudoku. The strategy reads the cells by the same three relations.

## The view `deduction`

The view `deduction` of [the web interface](23-web-interface.md#the-deduction) is offered for a store whose statements have the relations `cell-1`, `cell-2`, and `cell`, and such a store opens on it. It is one module of the application, `scene/src/views/deduction.rs` with its sheet `deduction.css`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view). It has no state of its own and solves nothing: each mark is computed from the core's view at the position and at the end of the log, its provenance and probe, the log's order, and the logic kit's relations.

- The board has a cell for each pair of a row and a column that the relations name in the whole log, so no cell moves as the position changes. The rule, px-1, draws the box lines, and the goal, px-36, draws the frame around the board; each is a button that puts the focus on its claim.
- A cell with no statement in the log at the position shows a dot for each digit that the accepted cells of its row, column, and box leave it, in that digit's place on a keypad. After the printed cells, row 2, column 1 has one dot, the 2, while the strategy, which takes the cells row by row, deduces row 1, column 3 first.
- A printed digit is bold, and a deduced digit is of regular weight, with a bar at its cell's left as tall as its depth in the Horn graph over the deepest cell's, so the board reads as a map of how far each deduction lies from the printed cells.
- With no claim in focus, the cell of the action at the position opens as the timeline moves, in three beats for each deduced cell. At its `claim`, its digit appears hollow. At the `claim` of its step, its digit moves to its place in a keypad, the other eight digits appear small and struck, a ring marks each premise, and a line is drawn from each premise in the cell's row, column, or box to the digit that it rules out, faint while the step is unproved. At the `sign` of the step, the lines turn solid and the digit is derived. A digit that no premise in the cell's row, column, or box holds is struck with a dotted line, and the premises beyond them have dashed rings: z3's minimal core names the cells that a step needed, and the board shows which of them act on the cell directly and which act through the rule. A line under the board says the same in words.
- A click on a digit puts the focus on its claim and opens its cell the same way, at any position at which its step is in the log, and the pane says why the digit is accepted. With an accepted claim in focus, each cell that would stop being accepted if the claim were set aside has a notched corner, and the line under the board counts them, so a printed cell in focus shows the region of the board that rests on it. Setting the claim aside then draws those digits hollow, and the marks of the change ring each one.
- At the end of the log, the action is the `sign` of px-131, so the goal's frame carries the mark of the action, and each of the 81 cells is ringed as a premise of the step.
- Lifting [the hood](23-web-interface.md#the-hood) shows the graph of the claims at the same position, with the same focus, trust, and claims set aside.

The site has the same application, the Sudoku's log, and its view's file, so each row of the table above is read from the published store as from a served one, by the timeline and by the toggles of the trust.

## The second puzzle

[`examples/sudoku-2/claims`](../examples/sudoku-2/claims) is a second puzzle under the same rule, with 26 printed cells in a pattern that a half turn of the board maps onto itself. It has one solution, and the two rules that a person applies first, a cell with one digit left and a digit with one place left in a row, column, or box, stop with 46 of its 55 empty cells unfilled. `examples/make` builds it with the same steps as the Sudoku: its own machine `printed`, the goal px-28, the strategy `sudoku`, and `smt-decides`. The store holds 139 claims, which are the rule, the 26 printed cells, the goal, 55 deduced cells, their 55 steps, and the claim that the 81 cells imply the goal, and its log holds 222 actions.

The view `deduction` draws it unchanged, since it reads the logic kit's relations and not the store's name. Row 1, column 1, the first cell that the strategy deduces, has four digits that its row, column, and box leave, 2, 3, 6, and 7, so its step rests on cells beyond them: they have dashed rings, and the 2, the 6, and the 7 are struck with dotted lines.

## The tests

The tests of `machines-tests/tests/sudoku.rs` copy `examples/make` and `examples/sudoku` alone into a folder, build the Sudoku there with `examples/make`, and read the built program.

| Test | Asserts |
|---|---|
| `the_sudoku_builds_from_its_text_in_under_a_minute_and_smt_decides_proves_each_step_in_under_a_second` | The text holds 36 statements and no claim with premises; the build takes under 60 seconds; `smt-decides` proves each step in under a second, and does not prove the first step without any one of its premises; and the goal is accepted at the end. The test runs alone, by the override of `.config/nextest.toml`, so the time is the build's own |
| `the_sudoku_builds_the_same_log_claim_for_claim_on_two_builds` | Two builds write the same 131 claims and the same 214 actions in the same order, but for the actions' keys, predecessors, and signatures |
| `each_cell_that_the_sudoku_deduces_rests_on_premises_accepted_before_it_and_the_board_draws_it_from_its_sign_on` | Through `praxis wui --scene`, each step's premises are accepted just before the step's claim and its conclusion is not, and the conclusion is accepted at the step's `sign`; at the `sign` nearest half the log, the board draws the 34 printed cells and the cells deduced so far, each accepted, and no other cell |

The test `examples_make_takes_each_program_that_praxis_installs_from_the_folder_that_praxis_help_names` in `machines-tests/tests/examples.rs` lays out a tree as an install is, with `bin/praxis` and the programs of the Makefile's install in `libexec/praxis`, puts a symbolic link to its `praxis` first on `PATH`, and builds every example store against it; the Sudoku's view trusts the tree's `smt-decides`, and its goal is accepted. The test `a_view_is_offered_only_where_it_applies_and_the_hood_is_under_every_store` in `machines-tests/tests/wui.rs` draws the Sudoku's scene with `praxis wui --scene`. It asserts that the deduction draws 81 cells and the 81 statements of a cell, that the hood draws the store's 131 claims and keeps the position and the focus, that a store with no cells has no deduction, and that the query `(image cell "px-23")` answers `3` and marks the positions of the timeline at which its answer is not empty. The test `a_probe_is_the_marks_of_the_change_made` asserts, for each machine, each key, and the claim in focus, that the change which a control states before it is pressed is the change that pressing it makes. The test `the_focus_pane_of_a_derived_claim_says_why_by_the_text_of_its_premises` draws the pane of px-37, the first deduced cell, and asserts that it lists the 8 premises of px-38 by their English, by a step that the z3 solver proved and the player signed, and that the pane of px-2 names the printed puzzle and the player. The tests `the_deduction_draws_each_beat_of_a_deduction_and_the_board_at_each_end`, `the_premises_that_the_deduction_draws_for_a_cell_in_focus_are_those_of_its_step`, and `the_deduction_applies_to_both_puzzles_by_their_vocabulary_and_draws_each` in the same file draw the deduction of both puzzles, as [the web interface's tests](23-web-interface.md#the-tests) state.
