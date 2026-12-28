# The Sudoku

The Sudoku is an example store in which a strategy solves a printed puzzle one statement at a time, and a machine that computes proves each step. Its text states the rule as 108 statements, the 34 cells that the puzzle prints, and the goal, and the build deduces the other 47 cells, each from the digits that the rule and the cells before it exclude. Its statements are [SMT-LIB](35-smt-lib.md), the machine `smt-decides` proves each step with z3 and asks no model, and the view `deduction` of [the web interface](23-web-interface.md) draws the store as the puzzle's board, each digit a claim, from the named relations of [the logic kit](36-logic-kit.md). The log is in the order of deduction, so the timeline fills the board in one cell at a time, in the order in which the strategy deduced the cells, and opens each cell on the premises that force it. The board shows three things that Praxis does: a strategy writes claims and needs no trust, since a machine proves each of them; a statement is derived from accepted statements, down to the printed cells; and a goal is accepted when the claims that it needs are accepted.

<a href="../../logs/sudoku.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it.

## The store

[`examples/sudoku/claims`](../examples/sudoku/claims) is the whole example: one file of `praxis` commands, which one rule of the root `Makefile` runs in a copy of the folder `examples/sudoku` before it runs `praxis verify` on the store. No step of the build asks a model, and z3 is linked into `smt-decides`, so the build needs no `claude` and no `z3` on `PATH`. The strategy is a Python script, which the build runs with `python3`. Its first lines make the key `player`, the key of the player of the puzzle, which no named view trusts. The file then writes 143 statements with that key and takes these steps:

- `praxis view assign machines/printed` and `praxis work px-1 … px-142` have the machine `printed` prove the 108 statements of the rule and the 34 printed cells.
- `praxis view goal px-143` makes px-143 the goal of the named view `default`.
- `praxis view assign "$installed/smt-decides" '(image (converse premise) *)'` assigns `smt-decides` the claims with premises, the form that it checks.
- `./strategy.py --key player` runs the strategy, the script [`examples/sudoku/strategy.py`](../examples/sudoku/strategy.py), which reads the store through the named view `default`. That view trusts the keys of the two machines and not the player's key, so the strategy reads what the two machines proved and not what the player's key signed. The strategy has `smt-decides` check each claim with premises that it writes, until the goal is accepted or the strategy is stuck.
- `praxis view name machines/printed "the printed puzzle"` and `praxis view name "$installed/smt-decides" "the z3 solver"` give the keys of the two machines their names in the view file, and `praxis view name player "the player"` names the player's key, which the view does not trust. [The web interface](23-web-interface.md) shows each name in place of its key.

The text writes 143 statements, and `printed` proves 142 of them, so the log holds 285 `sign` actions before the strategy runs: the 143 that write the statements and the 142 of `printed`. The strategy then writes each exclusion and each deduced cell as a statement with a claim that concludes it, and one claim that concludes the goal, and `smt-decides` signs each of those claims. Where the strategy supposes, it also writes the supposed statement, the steps of the supposition's chain, and a NOT, and `smt-decides` signs each of those claims with premises.

Each cell is a statement that declares the function `cell` from a row and a column to a digit, and that gives its English in a comment on its first line, as [SMT-LIB statements](35-smt-lib.md#a-line-of-english) asks:

```smt2
; The cell at row 7, column 2 of the puzzle holds 3.
(declare-fun cell (Int Int) Int)
(assert (= (cell 7 2) 3))
```

- px-1 to px-81 each state that one cell holds one of the nine digits, `(or (= (cell R C) 1) … (= (cell R C) 9))`. The English of px-1 is "The cell at row 1, column 1 of the puzzle holds a digit from 1 to 9."
- px-82 to px-108 each state that `distinct` holds of the nine cells of one row, one column, or one box of three rows and three columns, so the rule is 108 statements. The English of px-108 is "The nine cells of the box of rows 7 to 9 and columns 7 to 9 of the puzzle hold nine different digits."
- px-109 to px-142 are the 34 cells that the puzzle prints, row by row, each of the form above.
- px-143 is the goal, one statement with one assertion: the assertions of the 108 statements of the rule and an equation for each printed cell. Its English is "The 81 cells of the puzzle hold a solution of it: each cell holds one digit from 1 to 9, the nine cells of each row, each column, and each box of three rows and three columns hold nine different digits, and each cell that the puzzle prints holds its printed digit."
- The claims from px-144 on are the strategy's, in the order of deduction: each exclusion and each of the 47 deduced cells is a statement, with a step that concludes it, and a supposition adds its supposed statement, the steps of its chain, and its NOT.
- The last claim concludes the goal px-143 from the 81 cells.

The text states no deduced cell and no claim with premises. The strategy writes those claims, so the store records a solve, and not a solution that its text writes down.

## The strategy

The strategy is one Python script, [`examples/sudoku/strategy.py`](../examples/sudoku/strategy.py), which the last line of the file `claims` runs and which an install does not contain. It links no crate of Praxis and no z3: it reads and writes the store only by running the `praxis` command, as a person at a shell does, so each of its reads and writes is a command that a newcomer can type. It is a strategy in the sense of [SPEC's loop of claiming](../SPEC.md#the-loop-of-claiming): it writes claims, and a machine proves each of them, so an error in the strategy can leave a claim unwritten and cannot make a claim accepted, and the named view through which the strategy reads does not trust the key that the strategy writes with. It asks no model and reads no network. A run of the script takes turns until the goal is accepted or the strategy is stuck. Each turn has these steps:

1. It runs `praxis query accepted` and `praxis query goals`, which read the store in the named view `default`, since its line of the file names no other view. `praxis query` prints the first line of each statement, its line of English, and the script knows a statement of the rule, a cell, and an exclusion by that line. A cell is empty when no accepted statement gives its digit.
2. When every goal of the view is accepted, it writes nothing, prints `solved: the goal px-143 is accepted` on standard error, and exits 0.
3. When a cell is empty, it looks for a cell that one of two rules gives. An exclusion is a statement that a cell does not hold a digit, and its step has two premises: the statement of a row, a column, or a box, and a cell of that unit that holds the digit. A cell with one digit left follows from the statement of its nine digits and its eight exclusions. A digit with one place left in a unit gives the cell at that place, which follows from the statement of the unit, the cells of the unit that hold a digit, the statement of the nine digits of each empty cell of the unit, and the exclusion of the digit from each other empty cell of the unit. The turn writes, with `praxis claim --key player`, each exclusion of the first such cell that is not yet accepted, with its step, and then the cell with its step, and prints the cell on standard error.
4. When neither rule gives a cell, it supposes. It takes the empty cells, those with the fewest digits left first, and in each cell the digits that no exclusion rules out, and writes the statement that the cell holds the digit. The view does not accept that statement, since no machine proves it and the view does not trust the player's key. The script then follows the two rules in its own memory, from the accepted cells and the supposed one, until a cell has no digit left or a unit has no place left for a digit. A supposition whose chain reaches no such dead end stays in the store unaccepted, and the script supposes the next digit or the next cell.
5. For the first supposition whose chain reaches a dead end, the turn writes the refutation: each step of the chain that the dead end rests on, as a claim with premises; a NOT whose premises are the supposed statement and the accepted statements that the chain rests on; and a claim that concludes from those accepted statements alone that the cell does not hold the digit. That conclusion is an exclusion, which the view accepts by derivation once `smt-decides` proves the claim, and a cell whose other eight digits are excluded is then found by the first rule.
6. When no cell is empty, it writes the claim that the 81 accepted cells imply the goal. The rule is no premise of that claim, so the goal needs every cell.
7. After the writes of a turn, it runs `praxis work` on the claims with premises that the turn wrote, prints the line of each run, and starts the next turn, which reads the view again.
8. When neither rule gives a cell and no supposition reaches a dead end, it prints `stuck:` and the count of the empty cells on standard error, and exits 1, and the build fails. It ends the same way when an earlier turn wrote each claim of a turn, since no assigned machine has proved those claims. The strategy supposes one level deep: under a supposition it follows the two rules and supposes nothing more.

`smt-decides` checks each claim of a refutation as it checks every other step: it decides whether the premises of that one claim imply its conclusion, and for the NOT whether its premises can all be true. The strategy never asks a solver which digit a cell holds. A step of a chain has a premise that the view does not accept, the supposed statement or a statement that follows from it, so the `sign` of `smt-decides` on the step does not make the step's conclusion accepted. The NOT is accepted and is no contradiction in the view, because its supposed premise is not accepted.

The strategy runs `praxis work` on the claims of a turn before it starts the next turn, so the log holds, for each deduced cell, the actions that write its exclusions and its statement, each before the action that writes its step, and then the `sign` actions of `smt-decides` on the steps of that turn, after the 143 statements of the text and the 142 `sign` actions of `printed`. The view assigns `printed` the 142 claims of its `praxis work` line and `smt-decides` the claims with premises, so neither machine runs on a claim of another form.

The first cell that the strategy deduces is row 2, column 1: the printed cells of its row, its column, and its box leave it the digit 2 alone, so the first turn writes its eight exclusions and then the cell.

The same text builds the same claims on every build: the script takes the cells, the units, and the digits in one order, and z3 runs in `smt-decides` with the seed 0. The actions of two builds differ only in their keys, their predecessors, and their signatures, which each build's own keys make.

## The machines

Two machines prove the store's claims, and neither asks a model.

- `printed` proves the 108 statements of the rule and the 34 printed cells, each by the whole text of its statement, its line of English included. It exits 1 on any other claim: a statement that gives a printed cell another digit, a cell that the print leaves empty, the goal, and a claim with premises.
- `smt-decides` computes: z3 decides each claim with premises by [the exit of SMT-LIB statements](35-smt-lib.md#the-exit). The file takes it from the folder that `praxis help --machines` prints, the folder of the build or of the install, so the view trusts the key that `praxis view machine` makes for the hash of its own bytes. It proves each claim with premises that the strategy writes, so each exclusion, each of the 47 deduced cells, and the goal are derived.

The rule writes each cell's digits as nine equations and not as the bounds `(<= 1 (cell R C) 9)`. A minimal unsat core costs one satisfiable check for each premise that it keeps when `smt-decides` proves a step, and in each of those checks z3 has to find a whole grid that keeps the rule and the other premises. With the bounds, an earlier build of the Sudoku spent 1,437 seconds in its 50 runs of `smt-decides`, 38 of them at the limit of 30 seconds. With the nine equations, z3 answers each question in milliseconds, and an earlier build of the Sudoku took 27 seconds, most of it in the 83 runs of machines that prove its claims. [SMT-LIB statements](35-smt-lib.md#the-sudokus-solve) gives the figures of each step.

The store has one named view, `default`, which has the goal px-143 and sets nothing aside. It trusts the keys of the two machines, names each, and assigns `printed` the 142 claims of its `praxis work` line and `smt-decides` the claims with premises. It does not trust the player's key: a claim that the player's key wrote, the strategy's claims among them, is signed and is an intent of what should be true, and it is accepted there only on a machine's `sign` or by derivation.

| View | Accepted statements |
|---|---|
| The named view `default`, at the end of the log | The 108 statements of the rule, the 34 printed cells, the exclusions, the 47 deduced cells, and the goal px-143, and no statement that the strategy supposed and did not derive |
| The named view `default`, after the last `sign` of `printed` | 142: the 108 statements of the rule and the 34 printed cells |
| The named view `default`, the key of `smt-decides` not trusted | 142: the 108 statements of the rule and the 34 printed cells |

## The relations that the board reads

A board needs each claim's place, which the log does not contain. SPEC's kits supply it: "A *named relation* is a relation that a kit computes and an interface adds to a query", and "acceptance does not depend on it". [The logic kit](36-logic-kit.md), `kit/src/logic.rs`, reads each statement with the parser of `smt-decides`. It relates a statement that asserts `(= (cell R C) D)` to R by `cell-1`, to C by `cell-2`, and to D by `cell`, and relates each statement to its line of English by `reading`. A view carries the named relations that an interface adds beside the core's five, and the web interface adds the kit's to every view that it reads, so a query names them as it names `premise`: `(image (converse cell-1) "3")` lists the statements that give a cell of row 3 its digit, and `(image cell "px-113")` answers `3`. A member that is no claim, such as a digit, is a member of a query's answer as a key is. The page of the logic kit states every relation, and more queries that traverse the Sudoku. The strategy runs `praxis query`, which adds no relation of a kit, and reads each cell from its line of English.

## The view `deduction`

The view `deduction` of [the web interface](23-web-interface.md#the-deduction) is offered for a store whose statements have the relations `cell-1`, `cell-2`, and `cell`, and such a store opens on it. It is one module of the application, `scene/src/views/deduction.rs` with its sheet `deduction.css`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view). It has no state of its own and solves nothing: each mark is computed from the core's view at the position and at the end of the log, its provenance and probe, the log's order, and the logic kit's relations.

- The board has a cell for each pair of a row and a column that the relations name in the whole log, so no cell moves as the position changes. One statement of the rule draws the box lines, a statement that the open step takes as a premise or else the first statement of the rule that any step takes as one, and the goal, px-143, draws the frame around the board; each is a button that puts the focus on its claim.
- A cell with no statement in the log at the position shows a dot for each digit that the accepted cells of its row, column, and box leave it, in that digit's place on a keypad. After the printed cells, row 2, column 1 has one dot, the 2, and the strategy deduces that cell first.
- A printed digit is bold, and a deduced digit is of regular weight, with a bar at its cell's left as tall as its depth in the Horn graph over the deepest cell's, so the board reads as a map of how far each deduction lies from the printed cells.
- With no claim in focus, the cell of the action at the position opens as the timeline moves, in three beats for each deduced cell. At the action that writes it, its digit appears hollow. At the action that writes its step, its digit moves to its place in a keypad, the other eight digits appear small and struck, a ring marks each premise, and a line is drawn from each premise in the cell's row, column, or box to the digit that it rules out, faint while the step is unproved. At the `sign` of `smt-decides` on the step, the lines turn solid and the digit is derived. A premise that is an exclusion stands for the premises of the exclusion's own step: the cell that holds the excluded digit, and the statement of the unit that the two cells share. Where a step has premises beyond the cell's row, column, and box, a digit that no premise in the cell's row, column, or box holds is struck with a dotted line, and the premises beyond them have dashed rings: the board shows which of the premises act on the cell directly and which act through the rule. A line under the board says the same in words.
- A click on a digit puts the focus on its claim and opens its cell the same way, at any position at which its step is in the log, and the pane says why the digit is accepted. With an accepted claim in focus, each cell that would stop being accepted if the claim were set aside has a notched corner, and the line under the board counts them, so a printed cell in focus shows the region of the board that rests on it. Setting the claim aside then draws those digits hollow, and the marks of the change ring each one.
- At the `sign` of `smt-decides` on the claim that concludes the goal, the log's last action, the goal's frame carries the mark of the action, and each of the 81 cells is ringed as a premise of the step.
- Lifting [the hood](23-web-interface.md#the-hood) shows the graph of the claims at the same position, with the same focus, trust, and claims set aside.

The site has the same application, the Sudoku's log, and its view's file, so each row of the table above is read from the published store as from a served one, by the timeline and by the toggles of the trust.

## The second puzzle

[`examples/sudoku-2/claims`](../examples/sudoku-2/claims) is a second puzzle under the same rule, with 26 printed cells in a pattern that a half turn of the board maps onto itself. It has one solution, and the two rules that a person applies first, a cell with one digit left and a digit with one place left in a row, column, or box, find 9 of its 55 empty cells and then stop with 46 unfilled. Its file of `praxis` commands rebuilds the store from text and asks no model. The file writes 135 statements with the key `player`:

- px-1 to px-81 each state that one cell holds a digit from 1 to 9.
- px-82 to px-108 each state that the nine cells of one row, one column, or one box hold nine different digits, so the rule is 108 statements.
- px-109 to px-134 are the 26 printed cells.
- px-135 is the goal, one statement with the assertion of the whole rule and an equation for each printed cell.

The puzzle's own machine `printed` proves px-1 to px-134, each by the whole text of its statement. The file then runs the first puzzle's script, `../sudoku/strategy.py`, through the named view `default`, which trusts the keys of the two machines and not the player's key, and `smt-decides` proves each step that the strategy writes.

The strategy writes the reasoning of each cell as it does for the first puzzle. When neither rule finds a cell, it supposes a digit in an empty cell and refutes the supposition, and the two rules then run again on the grid with that exclusion. The strategy supposes one level deep, so where no supposition of one level reaches a dead end, it ends stuck and the build of this store fails. When no cell is empty, a last step concludes the goal px-135 from the 81 cells.

The view `deduction` draws the second puzzle unchanged, since it reads the logic kit's relations and not the store's name, and the strategy's statements add no relation name.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, which runs the script `strategy.py`, and runs `praxis verify` on the store. The check builds neither store, and no test runs the script.
