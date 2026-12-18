# The Sudoku

The Sudoku is an example store in which a machine that computes checks every step: a printed puzzle of 34 cells, 47 steps that each conclude one more cell, and one wrong digit, which is a contradiction. The store is read-only, and the theme `grid` of [the web interface](23-web-interface.md) draws it as the puzzle's grid, each digit a claim. The grid shows three things that Praxis does: a statement is derived from accepted statements, down to the printed cells; a proof by computing gives every agent the same exit; and two accepted statements that cannot both be true are a contradiction, which ends when the agent sets one aside or stops trusting the machine that proved it.

## The store

[`examples/sudoku/claims`](../examples/sudoku/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. The store contains 83 statements, 47 claims with a conclusion, and 2 NOTs.

- px-1 is the rule: "In the puzzle, each cell holds one digit, and each row, each column, and each box of three rows and three columns holds each digit from 1 to 9 once."
- px-2 to px-82 are the 81 cells of the solved puzzle, row by row, each of the form "The cell at row 3, column 4 of the puzzle holds 3."
- px-83 is the wrong digit: "The cell at row 3, column 4 of the puzzle holds 9."
- px-84 to px-130 each conclude one cell from the rule and the eight cells of the same row, column, or box that hold the eight other digits.
- px-131 is the NOT of the rule, px-83, and px-23, the same cell with 3. px-132 is the NOT of the rule, px-83, and px-21, the 9 of row 3, column 2.

Three machines prove them, and none asks a model.

- `printed` proves the rule and the 34 cells that the puzzle prints, and proves no other statement.
- `rules` computes. It proves a claim with a conclusion when the premises contain the rule and cells that share a row, a column, or a box with the concluded cell and hold all eight other digits. It proves a NOT when the premises contain the rule and two cells that break it. It exits 77 on any claim with a statement of another form. It proves each of the 49 claims with premises, so each of the 47 concluded cells is derived.
- `guess` proves any claim, and its one `sign`, on px-83, is under the build's second key.

The log's order is the order of solving: the claims, then the `sign` actions of `printed`, then one `sign` of `rules` for each step in the order of solving, then the guess and the two NOTs. The view file trusts the three machines and both keys, sets nothing aside, and has no goal.

| View | Accepted statements | In a contradiction |
|---|---|---|
| The view file | 83: the rule, the 34 printed cells, the 47 derived cells, and px-83 | px-1, px-21, px-23, px-83 |
| px-83 set aside | 82 | none |
| The machine `guess` not trusted | 82: px-83 is not accepted | none |
| After the last `sign` of `printed` | 35: the rule and the printed cells | none |

In the view file, both NOTs are contradictions: px-131 puts px-1, px-83, and px-23 in a contradiction, and px-132 puts px-1, px-83, and px-21 in a contradiction.

## The named relations `row`, `column`, and `digit`

A grid needs each claim's place, which the log does not contain. SPEC's kits supply it: "A *named relation* is a relation that a kit computes and an interface adds to a query", and "acceptance does not depend on it". The kit for cells, `src/cells.rs`, computes three named relations from a statement's bytes: `row`, `column`, and `digit` relate a statement of the form "The cell at row R, column C of the puzzle holds D." to R, to C, and to D. A statement of another form is related to nothing. A view carries the named relations that an interface adds beside the core's four, a query names them as it names `premise`, and a member that is no claim, such as a row's number, is a member of a query's answer as a machine is. The web interface adds the three relations to every view that it reads, so they are names of a query in every theme: `(image (converse row) "3")` lists the claims of row 3, and `(image row "px-23")` answers `3`. They are the first named relations that Praxis builds.

## The theme `grid`

The theme is one more theme of the web interface. It serves any store, every other theme serves the Sudoku, and it has no state of its own: what it draws is a function of the view and of the three named relations. It obeys the rules that the other themes obey: the type, the spacing, the lines, and the colours are the web interface's own, and the theme's sheet only arranges. A cell's lines and the colour of a contradiction are classes of the web interface's own sheet, a given digit is the HTML element `<b>`, and a digit that is not accepted is the element `<small>`, gray by the web interface's own class.

The theme's list, `/`, is the grid.

- The grid has a cell for each pair of a row and a column that the relations name, in boxes that a gap sets apart where a printed puzzle rules a thicker line: a box's side is the square root of the count of rows, 3 for the Sudoku's 9, and a count that is no square makes the grid one box. The heading counts the cells that hold an accepted digit, such as "81 of 81 cells filled".
- A cell shows the digit of each claim that the relations place in it and that the view does not set aside. An accepted digit is drawn in full, and a digit that is not accepted is small and gray. A cell with no claim, or with none accepted, is empty of a full digit.
- A digit that a `sign` proved directly and a digit that is derived are told apart by weight, as a printed puzzle tells its givens from the solver's digits.
- A cell whose claim is in a contradiction has the mark and the colour of a contradiction, and shows each of its accepted digits side by side. A cell whose claim is contested has the mark and the colour of a contested claim.
- A click on a digit puts the focus on its claim. The grid then marks the cells of the claims that the focus is derived from, one step down its provenance: the premises of each accepted claim that concludes it from accepted premises, or, for a claim with premises in focus, its own premises. The right pane shows the claim in full, as in every theme.
- The pane of a claim in focus that is in a contradiction, or that is set aside, has the control that sets it aside or restores it, "erase" or "restore", in the address parameters `aside=` and `restore=`. The control keeps the focus and the moment in the log.
- The claims without premises that the relations place nowhere, such as the rule, are listed under the grid with their states.
- A slider under the grid moves through the log, as the graph's slider does, in the address parameter `at=`: the grid at an action shows what was accepted after it, so the puzzle fills in one cell at a time. The rows and the columns are those that the whole log names. The slider is a form, with a step to the action before, a step to the action after, and a button "show", and it has no ▶.
- Each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme reuse an existing theme's renderings where a grid has no drawing of its own. The board sorts the claims without premises into the lanes Empty, Given, Derived, Wrong, and Erased; the graph draws them as the checklist's graph draws items; and the breakdown, the sources, the levels, and a search are the theme `raw`'s, in the grid's words.

## The published pages

`praxis wui --site` writes the grid of each store. A static site has no server to compute a view, so the site contains the grid in the view's file, a pane for each claim, and one page for each single change that a pane's control makes, each with its own pane of each claim, and a pane there draws no control that would make a second change. A static grid has no slider, as a static graph has none. The Sudoku's view file puts px-1, px-21, px-23, and px-83 in a contradiction, so its grid is written at 5 addresses, such as `aside/px-83/` in the Sudoku's folder `grid/`, and `make site` writes it as 894 pages. The grids of the other example stores are 152 pages for the decision, 132 for the dinner, 82 for the fleet, 111 for the picnic, and 199 for the tracker. A written checklist holds at most 5,000 pages of its own, so the Sudoku's checklist, whose 83 items would reach 3,487 addresses within two changes, is written in the view's file alone, in 361 pages. The docs' index links to the published grid of the Sudoku.

## The test

The test `the_grid_shows_each_view_of_the_sudoku_by_its_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the grid's pages with `praxis wui --page`. The build prints one line for each run, the claim and the machine followed by `proved` or `not proved`, and the line names no store, so the test also runs a copy of `examples/make` in a folder that holds a copy of the Sudoku's folder alone, and asserts that the copy prints `proved` for each of the Sudoku's 85 runs and no line `not proved`. It asserts each row of the table above from the page's own marks: the count of full digits and of accepted claims that no cell holds; the claims of the full digits in a cell with the mark of a contradiction, and of the claims under the grid with that state; and that row 3, column 4 shows 3 and 9 in full in a contradiction in the view file, 3 alone with px-83 set aside by the control of px-83's pane, 3 in full and 9 small with `guess` not trusted, and 3 and 9 both small after the last `sign` of `printed`. It asserts that the focus on px-23 marks the eight cells of its premises; that the query `(image (converse row) "3")` lists ten claims and `(image row "px-23")` the value 3; and that a written site contains the grid in the view's file and with px-83 set aside, with a written page behind the control that restores px-83 and no control for a second change. It writes every example store as `make site` does, and asserts for each that the grid's pages number at most its addresses times one more than its panes, plus the pages of the theme `raw`, and that the checklist's pages number at most 5,000 more than `raw`'s. A second test, `the_machine_rules_does_not_prove_a_cell_from_the_rule_and_seven_others`, runs the machine `rules` on px-84 with each of its nine premises removed in turn and asserts exit 1, and with all nine, exit 0.
