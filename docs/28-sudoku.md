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

A grid needs each claim's place, which the log does not contain. SPEC's kits supply it: "A *named relation* is a relation that a kit computes and an interface adds to a query", and "acceptance does not depend on it". [The logic kit](36-logic-kit.md), `kit/src/logic.rs`, reads each statement with the parser of `smt-decides`. It relates a statement that asserts `(= (cell R C) D)` to R by `cell-1`, to C by `cell-2`, and to D by `cell`, and relates each statement to its line of English by `reading`. A view carries the named relations that an interface adds beside the core's four, and the web interface adds the kit's to every view that it reads, so a query names them as it names `premise`: `(image (converse cell-1) "3")` lists the 10 statements about row 3, and `(image cell "px-23")` answers `3`. A member that is no claim, such as a digit, is a member of a query's answer as a machine is. The page of the logic kit states every relation, and more queries that traverse the Sudoku.

## The view `grid`

The view is offered for a store that has claims in the relations `cell-1`, `cell-2`, and `cell`, and such a store opens on it. It is one module of the application, `scene/src/views/grid.rs` with its sheet `grid.css`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view), and it has no state of its own: what it draws is a function of the view at the position and of the logic kit's relations. It is small and plain, the proof of the contract, and a later change replaces it.

- The grid has a cell for each pair of a row and a column that `cell-1` and `cell-2` name in the whole log, so no cell moves as the position changes, with a heavier line after each third row and each third column.
- A cell shows the digit that `cell` gives each statement that the relations place in it. A digit accepted on a `sign` is heavy, a derived digit is light, a digit that is not accepted is hollow, a digit set aside is struck through, a contested digit is underlined, and a digit in a contradiction is boxed in the one accent colour. A statement that the log does not hold at the position is not drawn.
- A click on a digit puts the focus on its claim, and the pane shows the claim in full with its `sign` actions and its provenance. The row of the claims set aside then offers to set the claim aside, and states before it is pressed what the change would do.
- The timeline moves the grid through the log, so the puzzle fills in one cell at a time, in the log's order or in the order of derivation.
- Lifting [the hood](23-web-interface.md#the-hood) shows the graph of the claims at the same position, with the same focus, trust, and claims set aside.

The site has the same application, the Sudoku's log, and its view's file, so each row of the table above is read from the published store as from a served one, by the toggles of the trust and of the claims set aside.

## The tests

The test `a_view_is_offered_only_where_it_applies_and_the_hood_is_under_every_store` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and draws the Sudoku's scene with `praxis wui --scene`. It asserts that the grid draws 81 cells and the 82 statements of a cell, that the hood draws the store's 133 claims and keeps the position and the focus, that a store with no cells has no grid, and that the query `(image cell "px-23")` answers `3` and marks the positions of the timeline at which its answer is not empty. The test `a_probe_is_the_marks_of_the_change_made` asserts, for each machine, each key, and the claim in focus, that the change which a control states before it is pressed is the change that pressing it makes.

The test `smt_decides_proves_a_sudoku_step_from_all_its_premises_and_not_from_fewer_or_from_another_digit_in_its_cell` in `machines-tests/tests/demos.rs` runs `smt-decides` on the store's own statements. It asserts exit 0 on px-84 with its nine premises and exit 1 with each premise removed in turn, and exit 1 on px-107 with its premise of the digit 9 replaced by px-83, which holds 9 in the concluded cell itself: the step that `rules` proved.
