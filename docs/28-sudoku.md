# The Sudoku

The Sudoku is an example store in which a machine that computes checks every step: a printed puzzle of 34 cells, 47 steps that each conclude one more cell, a claim that concludes a cell from the printed cells alone, and one wrong digit, which is a contradiction. Its statements are [SMT-LIB](35-smt-lib.md), and the machine `smt-decides` proves each step with z3 and asks no model. The store is read-only, and the view `grid` of [the web interface](23-web-interface.md) draws it as the puzzle's grid, each digit a claim, from the named relations of [the logic kit](36-logic-kit.md). The grid shows three things that Praxis does: a statement is derived from accepted statements, down to the printed cells; a proof by computing gives every agent the same exit; and two accepted statements that cannot both be true are a contradiction, which ends when the agent sets one aside or stops trusting the machine that proved it.

## The store

[`examples/sudoku/claims`](../examples/sudoku/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it from that text alone: no step of the build asks a model, and z3 is linked into `smt-decides`, so the build needs no `claude` and no `z3` on `PATH`. A statement of the file continues on each line that begins with a space. The store contains 83 statements, 48 claims with a conclusion, and 2 NOTs, 133 claims in all, and its log holds 219 actions: 133 `claim` actions and 86 `sign` actions.

Each statement declares the function `cell` from a row and a column to a digit, and gives its English in a comment on its first line, as [SMT-LIB statements](35-smt-lib.md#a-line-of-english) asks:

```smt2
; The cell at row 3, column 4 of the puzzle holds 3.
(declare-fun cell (Int Int) Int)
(assert (= (cell 3 4) 3))
```

- px-1 is the rule, one statement with one assertion: each of the 81 cells equals one of the nine digits, `(or (= (cell R C) 1) … (= (cell R C) 9))`, and `distinct` holds of the nine cells of each row, each column, and each box of three rows and three columns. Its English is "In the puzzle, each cell holds one digit from 1 to 9, and the nine cells of each row, each column, and each box of three rows and three columns hold nine different digits."
- px-2 to px-82 are the 81 cells of the solved puzzle, row by row, each of the form above.
- px-83 is the wrong digit, `(assert (= (cell 3 4) 9))`: "The cell at row 3, column 4 of the puzzle holds 9."
- px-84 to px-130 each conclude one cell from the rule and the eight cells of the same row, column, or box that hold the eight other digits.
- px-131 is the NOT of the rule, px-83, and px-23, the same cell with 3. px-132 is the NOT of the rule, px-83, and px-21, the 9 of row 3, column 2.
- px-133 concludes px-82, the cell at row 9, column 9, from the rule and the 34 printed cells. px-130, the last step of the solving, concludes the same cell from eight cells that earlier steps derive; z3 finds no grid that keeps the rule and the 34 printed cells and holds another digit there, so px-133 needs no step between.

Three machines prove them, and none asks a model.

- `printed` proves the rule and the 34 cells that the puzzle prints, each by the whole text of its statement, its line of English included, and proves no other statement. It exits 77 on a claim with premises.
- `smt-decides` computes: z3 decides each claim with premises by [the exit of SMT-LIB statements](35-smt-lib.md#the-exit). It is the file that the build makes, and `examples/make` takes it from the folder of the `praxis` that `PATH` finds, so the view trusts it by the hash of its own bytes. It proves each of the 50 claims with premises, so each of the 47 concluded cells is derived.
- `guess` proves px-83, the cell that the solver pencilled in, by the whole text of its statement, and proves no other statement. Its one `sign` is under the build's second key.

`smt-decides` takes the place of the machine `rules` of earlier builds. `rules` compared the row, the column, and the box of each premise with the concluded cell's, and counted a premise about the concluded cell itself as a neighbour, so it proved a step whose premise held another digit in that very cell. z3 reads each premise as an equation of the one function `cell`, and does not prove that step.

The rule writes each cell's digits as nine equations and not as the bounds `(<= 1 (cell R C) 9)`. `smt-decides` asks z3 for a minimal unsat core, so after z3 proves a step it checks the step again without each premise, and each of those checks is satisfiable: z3 has to find a whole grid that keeps the rule and the other premises. With the bounds, z3 searches the integers by their bounds for that grid, and an earlier build of the Sudoku spent 1,437 seconds in its 50 runs of `smt-decides`, 38 of them at the limit of 30 seconds. With the nine equations, z3 chooses a digit as a case of a disjunction, each run takes under half a second, and `examples/make` builds the Sudoku in about 30 seconds, nearly all of it in the 86 runs of `praxis run`. [SMT-LIB statements](35-smt-lib.md#claims-that-z3-decides-in-milliseconds) gives the forms that z3 decides fast.

The log's order is the order of solving: the claims, then the `sign` actions of `printed`, then one `sign` of `smt-decides` for each step in the order of solving, then the guess, then the two NOTs and px-133. The view file trusts the three machines and both keys, sets nothing aside, and has no goal.

| View | Accepted statements | In a contradiction |
|---|---|---|
| The view file | 83: the rule, the 34 printed cells, the 47 derived cells, and px-83 | px-1, px-21, px-23, px-83 |
| px-83 set aside | 82 | none |
| The machine `guess` not trusted | 82: px-83 is not accepted | none |
| After the last `sign` of `printed` | 35: the rule and the printed cells | none |

In the view file, both NOTs are contradictions: px-131 puts px-1, px-83, and px-23 in a contradiction, and px-132 puts px-1, px-83, and px-21 in a contradiction.

## The relations that the grid reads

A grid needs each claim's place, which the log does not contain. SPEC's kits supply it: "A *named relation* is a relation that a kit computes and an interface adds to a query", and "acceptance does not depend on it". [The logic kit](36-logic-kit.md), `src/logic.rs`, reads each statement with the parser of `smt-decides`. It relates a statement that asserts `(= (cell R C) D)` to R by `cell-1`, to C by `cell-2`, and to D by `cell`, and relates each statement to its line of English by `reading`. A view carries the named relations that an interface adds beside the core's four, and the web interface adds the kit's to every view that it reads, so a query names them as it names `premise`: `(image (converse cell-1) "3")` lists the 10 statements about row 3, and `(image cell "px-23")` answers `3`. A member that is no claim, such as a digit, is a member of a query's answer as a machine is. The page of the logic kit states every relation, and more queries that traverse the Sudoku.

## The view `grid`

The view is offered for a store that has claims in the relations `cell-1`, `cell-2`, and `cell`, first in the store's row of views and open when the address names no view, and it has no state of its own: what it draws is a function of the view and of the logic kit's relations. It obeys the rules that every view obeys: the type, the spacing, the lines, and the colours are the web interface's own, and the view's sheet only arranges. A cell's lines and the colour of a contradiction are classes of the web interface's own sheet, a given digit is the HTML element `<b>`, and a digit that is not accepted is the element `<small>`, gray by the web interface's own class.

The view, `/?view=grid`, is the grid.

- The grid has a cell for each pair of a row and a column that `cell-1` and `cell-2` name, in boxes that a gap sets apart where a printed puzzle rules a thicker line: a box's side is the square root of the count of rows, 3 for the Sudoku's 9, and a count that is no square makes the grid one box. The heading counts the cells that hold an accepted digit, such as "81 of 81 cells filled".
- A cell shows the digit that `cell` gives each claim that the relations place in it and that the view does not set aside. An accepted digit is drawn in full, and a digit that is not accepted is small and gray. A cell with no claim, or with none accepted, is empty of a full digit.
- A digit that a `sign` proved directly and a digit that is derived are told apart by weight, as a printed puzzle tells its givens from the solver's digits.
- A cell whose claim is in a contradiction has the mark and the colour of a contradiction, and shows each of its accepted digits side by side. A cell whose claim is contested has the mark and the colour of a contested claim.
- A click on a digit puts the focus on its claim. The grid then marks the cells of the claims that the focus is derived from, one step down its provenance: the premises of each accepted claim that concludes it from accepted premises, or, for a claim with premises in focus, its own premises. The right pane shows the claim in full, as in every view.
- The pane of a claim in focus that is in a contradiction, or that is set aside, has the control that sets it aside or restores it, "erase" or "restore", in the address parameters `aside=` and `restore=`. The control keeps the focus and the moment in the log.
- The claims without premises that the relations place nowhere, such as the rule, are listed under the grid with their states. The list and the title of each digit show a claim by its line of English, the member of `reading`.
- The shared control of the position in the log moves the grid through the log, in the address parameter `at=`: the grid at an action shows what was accepted after it, so the puzzle fills in one cell at a time. The rows and the columns are those that the whole log names.
- Each page ends with the list of the grid's words against SPEC's, unless the reader chose the raw words.

The Sudoku's other views are the six that every store has, in the grid's words unless the reader chooses the raw words. The board sorts the claims without premises into the lanes Empty, Given, Derived, Wrong, and Erased; the graph draws each as the board's card, with a line from each reason to the fact that its step concludes; and the list, the breakdown, the sources, the levels, and a search say the grid's words.

## The published pages

`praxis wui --site` writes the grid of each store that has the view, which among the examples is the Sudoku alone. A static site has no server to compute a view, so the site contains the grid in the view's file, a pane for each claim, and one page for each single change that a pane's control makes, each with its own pane of each claim, and a pane there draws no control that would make a second change. The grid in the view's file is also written at each action of the log, in the folder `at/N/`, so its control of the position steps through the log as the graph's does, and a grid at a change stands at the log's end. The Sudoku's view file puts px-1, px-21, px-23, and px-83 in a contradiction, so its grid is written at 5 addresses at the log's end, such as `aside/px-83/` in the Sudoku's folder, and in the view's file at each of its 219 actions. `make site` writes the Sudoku as 1,932 pages: the grid and the five other written views in the grid's words, and the same in the raw words in its folder `raw/`. The docs' index links to the published grid of the Sudoku.

## The tests

The test `the_grid_shows_each_view_of_the_sudoku_by_its_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the grid's pages with `praxis wui --page`. The build prints one line for each run, the claim and the machine followed by `proved` or `not proved`, and the line names no store, so the test also runs a copy of `examples/make` in a folder that holds a copy of the Sudoku's folder alone, with a `PATH` that holds no `claude` and no `z3`. It asserts that the copy prints `proved` for each of the Sudoku's 86 runs and no line `not proved`, and that each of the 50 claims with premises has a `sign` of `smt-decides` that proved it. It asserts each row of the table above from the page's own marks: the count of full digits and of accepted claims that no cell holds; the claims of the full digits in a cell with the mark of a contradiction, and of the claims under the grid with that state; and that row 3, column 4 shows 3 and 9 in full in a contradiction in the view file, 3 alone with px-83 set aside by the control of px-83's pane, 3 in full and 9 small with `guess` not trusted, and 3 and 9 both small after the last `sign` of `printed`. It asserts that the focus on px-23 marks the eight cells of its premises; that the query `(image (converse cell-1) "3")` lists ten claims and `(image cell-1 "px-23")` the value 3; that each query of [the logic kit's page](36-logic-kit.md#traversing-the-sudoku) gives the answer that the page states; and that a written site contains the grid in the view's file and with px-83 set aside, with a written page behind the control that restores px-83 and no control for a second change. The test `praxis_wui_site_writes_for_each_store_only_the_views_that_apply` writes every example store as `make site` does, and asserts the count of pages of each.

The test `smt_decides_proves_a_sudoku_step_from_all_its_premises_and_not_from_fewer_or_from_another_digit_in_its_cell` runs `smt-decides` on the store's own statements. It asserts exit 0 on px-84 with its nine premises and exit 1 with each premise removed in turn, and exit 1 on px-107 with its premise of the digit 9 replaced by px-83, which holds 9 in the concluded cell itself: the step that `rules` proved.
