# The spreadsheet

The spreadsheet is an example store in which a small financial model, a bakery's budget for a year, is a set of claims. Each figure that a person or a source gives is a statement that a machine proves and a key signs. Each formula is a statement, and each cell that a formula computes is a statement that a claim with premises concludes from the formula and the cells that the formula reads, so a computed cell is accepted only while its inputs are. Each check of the model, that the cash never goes below zero, that the tax rate is one rate in every month, and that the year balances, is a statement too, and z3 either proves it from the cells or names the cells that cannot hold with it. A strategy, `recalculate`, computes the cells month by month, so the log's order is the order of recalculation, and the machine `smt-decides` proves each step with z3 and asks no model. The view `river` of [the web interface](23-web-interface.md#the-river) draws the budget as cash that flows through its months, from the named relations of [the logic kit](36-logic-kit.md). The store holds a figure on which two people disagree, a figure corrected later in the log, and a check that fails on one of the two figures.

## The store

[`examples/spreadsheet/claims`](../examples/spreadsheet/claims) is the store's text, and `examples/make` builds the store and the store's view file from that text alone. No step of the build asks a model. A statement of the file continues on each line that begins with a space. Each statement is [SMT-LIB](35-smt-lib.md) with its line of English in a comment on its first line, and the statements declare the sort `Line` and the functions `earned`, `spent`, `cash`, `rate` and `total` identically wherever they use them:

```smt2
; In March, the budget earns 10,000 from sales.
(declare-sort Line 0)
(declare-const sales Line)
(declare-fun earned (Line Int) Int)
(assert (= (earned sales 3) 10000))
```

The text holds 58 statements:

- px-1 gives the cash at the start of January, 3,000.
- px-2 to px-13 give the sales of each month from the owner's forecast, from 8,500 in February to 17,500 in July. px-14 gives the bookkeeper's figure for March's sales, 8,000, against the forecast's 10,000 in px-4.
- px-15 to px-26 give the rent, 2,400 in each month, and px-27 to px-38 give the wages of each month, from 4,000 to 5,800. px-39 gives December's wages as 5,400, against 4,500 in px-38.
- px-40 to px-51 give the rate at which the budget sets tax aside, 8 percent in each month.
- px-52 to px-55 are the four formulas. Each is one statement whose assertion is a conjunction of one equation for each cell that it computes. Ingredients are 30 percent of sales, rounded down, as in `(= (spent ingredients 3) (div (* 30 (earned sales 3)) 100))`. Tax is the month's rate of sales, rounded down. The cash at the end of a month is the cash at its start, plus sales, less rent, wages, ingredients and tax. The total of each line is the sum of its twelve months.
- px-56 is the bank's condition, that the cash at the end of every month is at least 0. px-57 is the check that the rate is one rate in every month, `(= (rate 1) (rate 2) … (rate 12))`. px-58 is the goal, that the year balances: the cash at the start of January and the total of the sales come to the totals of rent, wages, ingredients and tax and the cash at the end of December.

The text then has these steps:

- `run machines/bank key px-1 px-56`, and the same steps for `forecast`, `lease`, `payroll`, `accountant` and `workbook`, have each machine prove its statements under the owner's key. `forecast` runs on px-14 as well, and exits 1 on it.
- `run machines/books other px-4 px-14` has last year's books prove px-14 and not px-4 under the bookkeeper's key. Each of px-4 and px-14 then has an `accept` and a `reject`, so both are contested, and both stay accepted.
- `goal px-58` makes px-58 the goal of the view file, and `strategy recalculate smt-decides key` computes the budget.
- `run machines/rota key px-39` has the holiday rota prove December's new wages, `aside px-38` sets the old figure aside in the view file, and a second `strategy recalculate smt-decides key` computes again what rests on December's wages.
- `name` gives each key and each machine its name in the view file: the owner, the bookkeeper, the bank, the owner's sales forecast, last year's books, the lease, the payroll, the holiday rota, the accountant's tax schedule, the workbook's formulas, and the z3 solver.

The store contains 117 statements, 67 claims with a conclusion, and one NOT, 185 claims in all, and its log holds 311 actions: 185 `claim` actions, the 58 `sign` actions of the text's eight machines, and the 68 `sign` actions of `smt-decides`. The first run of the strategy writes 118 claims, and the second run writes 9.

## Two figures for March

Both figures for March are accepted, so the strategy computes the budget from March on twice and never mixes the two figures: each computed cell rests on one of them. On the owner's figure, the cash at the end of March is 850, and the cash stays above zero in every month. On the bookkeeper's figure, the cash is -390 at the end of March and -170 at the end of April. z3 proves the bank's condition from the twelve cash cells of the owner's figure. From the cash cells of the bookkeeper's figure, z3 does not prove it, and the strategy writes the claim that those cells imply the condition, which `smt-decides` refutes, and a NOT of z3's minimal unsat core: the condition and a month's cash below zero. The bank proved the condition, and the cash cells are derived, so the NOT is a contradiction until a person decides between the two figures, by setting one aside or by trusting one of the two keys. The rate check and the balance hold on both figures.

## The correction

The holiday rota proves px-39, December's wages of 5,400, and the view sets px-38 aside. The cells that rest on px-38 then stop being accepted: the cash at the end of December on each figure and the total of the wages. The second run of the strategy computes them again from px-39. On the owner's figure, the cash at the end of December falls from 12,000 to 11,100. On the bookkeeper's figure, it falls from 10,760 to 9,860. The total of the wages rises from 55,200 to 56,100. The strategy then proves the bank's condition on the owner's figure and the balance on both figures from the new cells. It computes no other cell again, so the log grows by the 9 claims that the correction needs.

## The strategy

`recalculate` is a program of this repository, `src/bin/recalculate.rs`, which `make install` puts in `libexec/praxis/` beside the machines. It is a strategy in the sense of [SPEC's loop of claiming](../SPEC.md#the-loop-of-claiming): it writes claims, and a machine proves each of them, so an error in the strategy can leave a claim unwritten and cannot make a claim accepted, and no view trusts the strategy. It links z3 through the crate `praxis-z3`, asks no model, and reads no network. Each run of `recalculate` is one turn:

1. It reads the store in the view file through the core's functions, parses each statement as SMT-LIB, and sorts the statements by their shape. A cell term is a declared function applied to as many symbols or numbers as the function takes. A statement that asserts that a cell term equals a number is a cell. A statement that asserts a conjunction of equations, each with a cell term on its left and an expression on its right, is a formula, which defines each of those cells from the cells that the expression reads. Any other statement that reads cells is a check. Only the line of English that the strategy writes for a computed cell names the budget's functions.
2. It gives each cell a basis: a cell that a trusted machine proved under a trusted key is its own basis, and a computed cell has the bases of the premises of the earliest accepted claim that concludes it.
3. It takes the definitions of the accepted formulas in the order of their months, then of the formulas' numbers, so the cells of a month come before the next month's and the totals come last. For each definition, it forms every choice of an accepted value for each cell that the definition reads, and keeps only the choices whose bases agree, so no choice mixes the owner's March with the bookkeeper's. The first definition and choice for which the store holds no claim that concludes the cell from those statements is the turn's.
4. It asks z3 for the cell's value through `(get-value …)` over the formula and the chosen cells, or, where z3 gives none, bisects between -10,000,000 and 10,000,000 with z3. It then asks z3 whether those statements force that value, and z3's unsat core, which the setting `smt.core.minimize` of `praxis-z3` makes minimal, gives the step's premises. It writes the cell, and the claim that the premises imply it, prints the claim's id on standard output, and prints the cell, its value, the count of premises, and z3's time on standard error.
5. When every definition is computed, it takes the checks that the view does not set aside, in the order of their numbers, each with every choice of accepted cells that the check reads and whose bases agree. Where z3 proves that the cells imply the check, the strategy writes that claim, with z3's core as its premises. Where z3 does not, the strategy writes the claim that the cells imply the check, and a NOT of z3's minimal core of the cells and the check.
6. When nothing is left to compute or to decide, it writes nothing and prints `recalculated:` on standard error.

`examples/make` runs `smt-decides` on each claim that a turn prints before it starts the next turn, so the log holds, for each computed cell, the cell's `claim`, the step's `claim`, and the step's `sign`, in the order in which the strategy computed them.

## The machines

Nine machines prove the store's claims, and none asks a model.

- `bank`, `forecast`, `books`, `lease`, `payroll`, `rota`, `accountant` and `workbook` each prove a statement when the whole text of the statement, its line of English included, is one of the statements that the machine's source gives. Each exits 1 on any other statement, and 77 on a claim with premises.
- `smt-decides` decides each claim with premises by [the exit of SMT-LIB statements](35-smt-lib.md#the-exit). It proves each step that concludes a cell, each step that concludes a check, and the NOT, and it does not prove the claim that the bookkeeper's cash implies the bank's condition.

The view file trusts the nine machines and both keys of the build, names each, sets px-38 aside, and has the goal px-58. It trusts no strategy, since acceptance reads only `sign` actions.

## The relations that the river reads

[The logic kit](36-logic-kit.md) relates a statement that asserts `(= (earned sales 3) 10000)` to `sales` by `earned-1`, to `3` by `earned-2`, and to `10000` by `earned`, and relates the statements of `spent`, `cash`, `rate` and `total` by the same rule. A negative value is the member `(- 390)`. A formula and a check assert no ground equation, so the kit relates them by no relation of a cell. A query names the relations as it names `premise`: `(image (converse earned-2) "3")` lists the statements of March's earnings, px-4 and px-14. The strategy and the river read the same statements, the strategy by parsing them and the river by these relations.

## The view `river`

The view `river` of [the web interface](23-web-interface.md#the-river) is offered for a store whose statements have the relations `earned`, `earned-1`, `earned-2`, `spent`, `spent-1`, `spent-2`, `cash` and `cash-1`, and such a store opens on it. It is one module of the application, `scene/src/views/river.rs` with its sheet `river.css`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view). It has no state of its own, decides no acceptance, and computes no value: each amount that it draws is the value that a relation of the kit gives a statement of the store.

- The months run from left to right. Cash is a river of boxes along the floor, each the cash at the end of a month, running under the next month. What a month earns rises on its left with rounded upper corners, and what it spends is stacked on its right, square, over the cash left at its end, so the two sides of a month meet at one height.
- Where a cell has several values, the river is drawn on one choice of values that rest on the same figures, and each other value is an outline inside the chosen box. On the owner's figure, the bookkeeper's cash runs as outlines, below the floor in March and April, where the bank's condition, the floor, is red and a red ⊥ marks the contradiction. A click on the bookkeeper's figure redraws the river on it.
- With a cell in focus, a ring marks each premise of the step that concludes it, a line runs from each premise to the cell, the premises' amounts are laid out under the river as lengths, and a line under the river says why the cell has its value: "At the end of March, the budget holds 850 in cash. It is derived. It is 1,050 in cash at the end of February and 10,000 from sales in March, less 2,400 on rent in March, …, by the formula of cash, a step that the z3 solver proved and the owner signed." With an accepted figure in focus, each cell that would stop being accepted if the figure were set aside is filled with grey, and the line under the river counts them.

The site has the same application, the store's log, and its view file, so the river of the published store is that of a served one.

## The second budget

[`examples/spreadsheet-2/claims`](../examples/spreadsheet-2/claims) is a household's budget for six months in the same vocabulary, with no rate, no contested figure, and no correction: a salary of 3,200 a month and 3,400 in June, a rent of 1,350, groceries at 15 percent of the salary by a formula, the cash by a formula, the totals by a formula, the household's floor under its cash, and the goal that the six months balance. `examples/make` builds it with the same strategy. The store holds 50 claims, which are the 18 statements of its text, 15 computed cells and their 15 steps, and the claims that the cells imply the floor and the balance, and its log holds 84 actions. The cash grows from 1,200 at the start of January to 9,590 at the end of June. The river draws it unchanged, since it reads the logic kit's relations and not the store's name, with six months and no rates.

## The tests

The tests of `machines-tests/tests/river.rs` copy `examples/make` and the two budgets alone into a folder, build them there with `examples/make`, and read the built program through `praxis wui --scene`.

| Test | Asserts |
|---|---|
| `the_budgets_hold_the_claims_and_the_actions_of_their_text_and_their_recalculation` | The bakery's budget holds 185 claims and 311 actions, and the household's 50 claims and 84 actions |
| `the_river_draws_each_cell_of_the_budget_in_one_place_at_every_position` | At five positions of the bakery's log, from its first action to its last, the river draws each statement that the relations `earned`, `spent`, `cash`, `rate` and `total` name and no other claim, hides each one not yet in the log, keeps each at one place, and names no claim by its number and shows no hash in any text or title |
| `the_cells_lit_for_a_formula_cell_in_focus_are_the_premises_of_its_step` | For the first, a middle, and the last cell that each formula of both budgets computes, with the cell in focus: the claims that the river marks as premises are the premises of the step that concludes the cell, the cell has the focus, a line runs from each premise cell to it, the lengths under the river are the cell and its premises, and the line under the river names the formula, with no number of a claim and no hash |
| `the_river_applies_to_both_budgets_by_their_vocabulary_and_draws_each` | Both budgets open on the river, the one view that their vocabulary offers, with 12 and 6 months and each of their cells |
| `the_river_draws_the_contested_figure_the_correction_and_the_broken_condition` | At the end of the bakery's log, the two figures for March are contested and the river is drawn on the owner's; December's wages set aside and the correction chosen and accepted; the bank's condition is the floor and in a contradiction, with a red ⊥ and a cell that rests on a contested figure; the balance is the lid and derived; with the bookkeeper's figure in focus, the river is drawn on it and says that it is contested; and with January's sales in focus, the cells that would stop being accepted are filled and counted |

The tests of `machines-tests/tests/wui.rs` draw both budgets with every other example store: at three positions in both orders, with each claim of a short list in focus and no hash or number of a claim outside the hood, and with names for every machine and key of the view file.
