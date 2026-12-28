# The spreadsheet

The spreadsheet is an example store in which a small financial model, a bakery's budget for a year, is a set of claims. Each figure that a person or a source gives is a statement that a machine proves and the machine's key signs. Each formula is a statement, and each cell that a formula computes is a statement that a claim with premises concludes from the formula and the cells that the formula reads, so a computed cell is accepted only while its inputs are. Each check of the model, that the cash never goes below zero, that the tax rate is one rate in every month, and that the year balances, is a statement too, and z3 either proves it from the cells or names the cells that cannot hold with it. A strategy, a Python script, asks z3 for the value of each cell once the cells that its formula reads are accepted, so the log's order is the order of recalculation, and the machine `smt-decides` proves each step with z3 and asks no model. The view `river` of [the web interface](23-web-interface.md#the-river) draws the budget as cash that flows through its months, from the named relations of [the logic kit](36-logic-kit.md). The store holds a figure on which two people disagree, a figure corrected later in the log, and a check that fails on one of the two figures.

<a href="../../logs/spreadsheet.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it.

Both budgets and every figure in them are invented for the examples.

## The store

[`examples/spreadsheet/claims`](../examples/spreadsheet/claims) is the whole example: one file of `praxis` commands, which one rule of the root `Makefile` runs in a copy of the folder `examples/spreadsheet` before it runs `praxis verify` on the store. No step of the build asks a model. Its first lines make the key `manager`, the key of the bakery's manager, which no named view trusts, and the file writes every statement with that key. Each statement is [SMT-LIB](35-smt-lib.md) with its line of English in a comment on its first line, and the statements declare the sort `Line` and the functions `earned`, `spent`, `cash`, `rate` and `total` identically wherever they use them:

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

- `praxis work px-1 px-56`, after `praxis view assign machines/bank`, and the same steps for `forecast`, `lease`, `payroll`, `accountant` and `workbook`, have each machine prove its statements. `forecast` runs on px-14 as well, and exits 1 on it.
- `praxis work px-4 px-14`, after `praxis view assign machines/books`, has last year's books prove px-14 and not px-4. Each of px-4 and px-14 then has an `accept` and a `reject`, so both are contested, and both stay accepted.
- `praxis view goal px-58` makes px-58 the goal of the named view `default`.
- `./strategy.py --key manager` computes the budget. The strategy reads the store through the named view `default`, which trusts the keys of the machines and not the manager's key, and so reads what the machines proved and not what the manager's key signed.
- `praxis work px-39` has the holiday rota prove December's new wages, `praxis view aside px-38` sets the old figure aside, and a second `./strategy.py --key manager` computes again what rests on December's wages.
- `praxis view name` gives each key its name in the named view `default`: the bakery's manager, the bank, the owner's sales forecast, last year's books, the lease, the payroll, the holiday rota, the accountant's tax schedule, the workbook's formulas, and the z3 solver.

The store contains 117 statements, 67 claims with a conclusion, and one NOT, 185 claims in all, and its log holds 311 `sign` actions: the 185 that write the claims, the 58 of the text's eight machines, and the 68 of `smt-decides`. The first run of the strategy writes 118 claims, and the second run writes 9.

## Two figures for March

Both figures for March are accepted, so the strategy computes the budget from March on twice and never mixes the two figures: each computed cell rests on one of them. On the owner's figure, the cash at the end of March is 850, and the cash stays above zero in every month. On the bookkeeper's figure, the cash is -390 at the end of March and -170 at the end of April. z3 proves the bank's condition from the twelve cash cells of the owner's figure. The cash cells of the bookkeeper's figure cannot hold with the condition, and z3 gives the strategy an unsat core of the condition and one month's cash below zero. The strategy writes the claim that the core's cell implies the condition, which `smt-decides` does not prove, and the NOT of the core. The bank proved the condition, and the cash cells are derived, so the NOT is a contradiction until a person decides between the two figures, by setting one aside or by trusting the key of only one of the two sources, the owner's sales forecast or last year's books. The rate check and the balance hold on both figures.

## The correction

The holiday rota proves px-39, December's wages of 5,400, and the view sets px-38 aside. The cells that rest on px-38 then stop being accepted: the cash at the end of December on each figure and the total of the wages. The second run of the strategy computes them again from px-39. On the owner's figure, the cash at the end of December falls from 12,000 to 11,100. On the bookkeeper's figure, it falls from 10,760 to 9,860. The total of the wages rises from 55,200 to 56,100. The strategy then proves the bank's condition on the owner's figure and the balance on both figures from the new cells. It computes no other cell again, so the log grows by the 9 claims that the correction needs.

## The strategy

The strategy is one Python script, [`examples/spreadsheet/strategy.py`](../examples/spreadsheet/strategy.py), which the file `claims` runs and which an install does not contain. It is a strategy in the sense of [SPEC's loop of claiming](../SPEC.md#the-loop-of-claiming): it writes claims, and a machine proves each of them, so an error in the strategy can leave a claim unwritten and cannot make a claim accepted, and the named view through which the strategy reads does not trust the key that the strategy writes with. It links no crate of Praxis: it reads and writes the store only by running the `praxis` command, as the scripts of [the Sudoku](28-sudoku.md#the-strategy) and of [the competing hypotheses](40-hypotheses.md#the-strategy) do. It brings its own solver, as [a strategy does](20-writing-a-strategy.md#a-strategy-brings-its-own-solver): the first line of the script runs it through `uv` with one exact version of `z3-solver`, z3's package for Python, which `uv` installs for the run, and the script hands the SMT-LIB text of the statements to z3 and does no arithmetic of its own. It asks no model. A run of the script takes turns until a turn writes no new claim: after the writes of a turn it runs `praxis work` on the claims with premises that the turn wrote, prints the line of each run, and reads the view again. Each turn has these steps:

1. It runs `praxis query '(image (converse declares) (image declares *))'`, which lists the statements that [the logic kit](36-logic-kit.md) reads as SMT-LIB in the named view `default`, since its line of the file names no other view, and `praxis context` on each statement, which prints the statement's whole text, and z3 parses each text. It runs `praxis query accepted` and `praxis query aside`, and `praxis query '(image (converse accept) (image accept *))'`, which lists the claims that have an `accept`. A cell is a declared function applied to arguments. A statement whose one assertion equates a cell with a number is a figure. An accepted statement that has an `accept`, is no figure, and has an equation with a cell on its left is a formula, and each such equation defines its cell. Any other statement that is no figure and that the view does not set aside is a check. Only the line of English that the strategy writes for a computed cell names the budget's functions.
2. It forms the worlds: a world is one choice of an accepted figure with an `accept` for each cell that such figures give, so the two figures for March give two worlds. For each world, it asks z3 for a model of the chosen figures and the equations of the formulas. The figures of a world are the accepted figures that are true in the world's model, so no world mixes the owner's March with the bookkeeper's.
3. For each world and each equation of a formula whose cell has no figure in the world, it reads the cell's value from the world's model and asks z3 whether the equation and the world's figures can hold with another value. Where they cannot, z3's unsat core names the figures that the equation reads, and the script writes the cell with that value and the claim that the formula and the core's figures imply it. Where they can, a cell that the equation reads has no figure yet, and a later turn computes the cell.
4. When a turn finds no cell to compute, it decides each check in each world. Where the world's figures cannot hold with the denial of the check, the script writes the claim that the figures of z3's unsat core imply the check. Where the world's figures cannot hold with the check, the script writes the claim that the core's figures imply the check, and a NOT of the core, which is the check and those figures.
5. z3 in the script finds each claim, and z3 in `smt-decides` decides each claim that the script writes, so a claim that the script writes in error stays unproved and is not accepted. When a turn writes no claim that an earlier turn of the run did not write, the script prints `recalculated:` on standard error.

The script runs `praxis work`, and so `smt-decides`, on each claim with premises that a turn writes before it starts the next turn, so the log holds, for each computed cell, the action that writes the cell, the action that writes the step, and the `sign` of `smt-decides` on the step, in the order in which the strategy computed them.

## The machines

Nine machines prove the store's claims, and none asks a model.

- `bank`, `forecast`, `books`, `lease`, `payroll`, `rota`, `accountant` and `workbook` each prove a statement when the whole text of the statement, its line of English included, is one of the statements that the machine's source gives. Each exits 1 on any other claim.
- `smt-decides` decides each claim with premises by [the exit of SMT-LIB statements](35-smt-lib.md#the-exit). It proves each step that concludes a cell, each step that concludes a check, and the NOT, and it does not prove the claim that the bookkeeper's cash implies the bank's condition.

The store has one named view, `default`, which sets px-38 aside and has the goal px-58. It trusts the keys of the nine machines, names each, and assigns `smt-decides` the claims with premises and each other machine the claims of its `praxis work` lines. It does not trust the manager's key: a claim that the manager's key wrote, the strategy's claims among them, is signed and is an intent of what should be true, and it is accepted there only on a machine's `sign` or by derivation. The sections on the two figures for March and on the correction state what the named view accepts.

## The relations that the river reads

[The logic kit](36-logic-kit.md) relates a statement that asserts `(= (earned sales 3) 10000)` to `sales` by `earned-1`, to `3` by `earned-2`, and to `10000` by `earned`, and relates the statements of `spent`, `cash`, `rate` and `total` by the same rule. A negative value is the member `(- 390)`. A formula and a check assert no ground equation, so the kit relates them by no relation of a cell. A query names the relations as it names `premise`: `(image (converse earned-2) "3")` lists the statements of March's earnings, px-4 and px-14. The strategy and the river read the same statements, the strategy through z3, which parses them, and the river by these relations.

## The view `river`

The view `river` of [the web interface](23-web-interface.md#the-river) is offered for a store whose statements have the relations `earned`, `earned-1`, `earned-2`, `spent`, `spent-1`, `spent-2`, `cash` and `cash-1`, and such a store opens on it. It is one module of the application, `scene/src/views/river.rs` with its sheet `river.css`, written to [the contract of a view](23-web-interface.md#the-contract-of-a-view). It has no state of its own, decides no acceptance, and computes no value: each amount that it draws is the value that a relation of the kit gives a statement of the store.

- The months run from left to right. Cash is a river of boxes along the floor, each the cash at the end of a month, running under the next month. What a month earns rises on its left with rounded upper corners, and what it spends is stacked on its right, square, over the cash left at its end, so the two sides of a month meet at one height.
- Where a cell has several values, the river is drawn on one choice of values that rest on the same figures, and each other value is an outline inside the chosen box. On the owner's figure, the bookkeeper's cash runs as outlines, below the floor in March and April, where the bank's condition, the floor, is red and a red ⊥ marks the contradiction. A click on the bookkeeper's figure redraws the river on it.
- With a cell in focus, a ring marks each premise of the step that concludes it, a line runs from each premise to the cell, the premises' amounts are laid out under the river as lengths, and a line under the river says why the cell has its value: "At the end of March, the budget holds 850 in cash. It is derived. It is 1,050 in cash at the end of February and 10,000 from sales in March, less 2,400 on rent in March, …, by the formula of cash, a step that the z3 solver proved." With an accepted figure in focus, each cell that would stop being accepted if the figure were set aside is filled with grey, and the line under the river counts them.

The site has the same application, the store's log, and its view file, so the river of the published store is that of a served one.

## The second budget

[`examples/spreadsheet-2/claims`](../examples/spreadsheet-2/claims) is a household's budget for six months in the same vocabulary, with no rate, no contested figure, and no correction: a salary of 3,200 a month and 3,400 in June, a rent of 1,350, groceries at 15 percent of the salary by a formula, the cash by a formula, the totals by a formula, the household's floor under its cash, and the goal that the six months balance. Its file of `praxis` commands runs the first budget's script, `../spreadsheet/strategy.py`. The store holds 50 claims, which are the 18 statements of its text, 15 computed cells and their 15 steps, and the claims that the cells imply the floor and the balance, and its log holds 84 actions. The cash grows from 1,200 at the start of January to 9,590 at the end of June. The river draws it unchanged, since it reads the logic kit's relations and not the store's name, with six months and no rates.

## The tests

No test reads the two budgets, and no test runs the script. `make site` builds both for the site by running each budget's file `claims`, which runs the script `strategy.py`.
