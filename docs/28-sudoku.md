# The Sudoku

The Sudoku is an example store in which a machine that computes proves every step: a printed puzzle of 34 cells, the 47 cells that follow from it one at a time, and one wrong digit, which is a contradiction. The store is read-only, and the theme `grid` of [the web interface](23-web-interface.md) draws it as the puzzle's grid, each digit a claim. The grid shows three things that Praxis does: a statement is derived from accepted statements, down to the printed cells; a proof by computing gives every agent the same exit; and two accepted statements that cannot both be true are a contradiction, which ends when the agent sets one aside or stops trusting the machine that proved it.

## The store

[`examples/sudoku/claims`](../examples/sudoku/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. The store contains 83 statements, 47 claims with a conclusion, and 2 NOTs.

- px-1 is the rule: "In the puzzle, each cell holds one digit, and each row, each column, and each box of three rows and three columns holds each digit from 1 to 9 once."
- px-2 to px-82 are the 81 cells of the solved puzzle, row by row, each of the form "The cell at row 3, column 4 of the puzzle holds 3."
- px-83 is the wrong digit: "The cell at row 3, column 4 of the puzzle holds 9."
- px-84 to px-130 each conclude one cell from the rule and eight cells of the same row, column, or box that hold the eight other digits.
- px-131 is the NOT of the rule, px-83, and px-23, the same cell with 3. px-132 is the NOT of the rule, px-83, and px-21, the 9 of row 3, column 2.

Three machines prove them, and none asks a model.

- `printed` proves the rule and the 34 cells that the puzzle prints, and proves no other statement.
- `rules` computes. It proves a claim with a conclusion when the premises contain the rule and cells that share a row, a column, or a box with the concluded cell and hold all eight other digits. It proves a NOT when the premises contain the rule and two cells that break it. It exits 77 on any claim with a statement of another form.
- `guess` proves any claim, and its one `sign`, on px-83, is under the build's second key.

The log's order is the order of solving: the claims, then the `sign` actions of `printed`, then one `sign` of `rules` for each derived cell in the order in which the cells follow, then the guess and the two NOTs. The view file trusts the three machines and both keys, sets nothing aside, and has no goal.

| View | Accepted statements | In a contradiction |
|---|---|---|
| The view file | all 83 | px-1, px-21, px-23, px-83 |
| px-83 set aside | 82 | none |
| The machine `guess` not trusted | 82: px-83 is not accepted | none |
| After the last `sign` of `printed` | 35: the rule and the printed cells | none |

## The named relations `row`, `column`, and `digit`

A grid needs each claim's place, which the log does not contain. SPEC's kits supply it: "A *named relation* is a relation that a kit computes and an interface adds to a query", and "acceptance does not depend on it". The kit for cells computes three named relations from a statement's bytes: `row`, `column`, and `digit` relate a statement of the form "The cell at row R, column C of the puzzle holds D." to R, to C, and to D. A statement of another form is related to nothing. The relations are names of a query in every theme, so `(image (converse row) "3")` lists the claims of row 3. They are the first named relations that Praxis builds.

## The theme `grid`

The theme is one more theme of the web interface. It serves any store, every other theme serves the Sudoku, and it has no state of its own: what it draws is a function of the view and of the three named relations. It obeys the rules that the other themes obey: the type, the spacing, the lines, and the colours are the web interface's own, and the theme's sheet only arranges.

The theme's list, `/`, is the grid.

- The grid has a cell for each pair of a row and a column that the relations name, with the boxes of three by three ruled as a printed puzzle rules them.
- A cell shows the digit of each claim that the relations place in it and that the view does not set aside. An accepted digit is drawn in full, and a digit that is not accepted is small and gray. A cell with no claim, or with none accepted, is empty of a full digit.
- A digit that a `sign` proved directly and a digit that is derived are told apart by weight, as a printed puzzle tells its givens from the solver's digits.
- A cell whose claim is in a contradiction has the mark and the colour of a contradiction, and shows each of its accepted digits side by side.
- A click on a digit puts the focus on its claim. The grid then marks the cells of the claims that the focus is derived from, one step down its provenance, and the right pane shows the claim in full, as in every theme.
- The pane of a claim in focus that is in a contradiction, or that is set aside, has the control that sets it aside or restores it, in the address parameters `aside=` and `restore=`.
- The claims without premises that the relations place nowhere, such as the rule, are listed under the grid with their states.
- A slider under the grid moves through the log, as the graph's slider does, in the address parameter `at=`: the grid at an action shows what was accepted after it, so the puzzle fills in one cell at a time.
- Each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme reuse an existing theme's renderings where a grid has no drawing of its own.

## The published pages

`praxis wui --site` writes the grid of each store. A static site has no server to compute a view, so the site contains the grid in the view's file, a pane for each claim, and one page for each single change that a pane's control makes. A static grid has no slider, as a static graph has none. The docs' index links to the published grid of the Sudoku.

## The test

A test in `machines-tests/tests/` builds the stores with `examples/make` and reads the grid's pages with `praxis wui --page`. It asserts each row of the table above from the page's own marks: the count of full digits; that row 3, column 4 shows 3 and 9 in a contradiction in the view file and 3 alone with px-83 set aside; that the focus on px-23 marks the eight cells of its premises; that the query `(image (converse row) "3")` lists ten claims; and that a written site contains the grid with px-83 set aside. A second test runs the machine `rules` on px-84 with one premise removed and asserts exit 1.
