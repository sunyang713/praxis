# The logic kit

The logic kit reads the statements of a store that are written in SMT-LIB and computes named relations over them. [SPEC's kits](../SPEC.md#kits) define a kit: "A *kit* supplies statements in a language, machines that read them, and named relations over them." The logic kit's language is the text of [SMT-LIB statements](35-smt-lib.md), its machine is `smt-decides`, and its named relations are those of this page. It adds no type of action and no rule of acceptance, and acceptance reads none of its relations. It is one kit for every store: a page traverses a store whose statements are SMT-LIB by these relations, and the store needs no kit of its own.

## Reading a statement

The kit reads each statement of a view with `praxis_machines::smt::statement`, the function with which `smt-decides` reads a statement, so a statement has the kit's relations exactly when `smt-decides` reads its text. A statement in English, a statement with a command other than `declare-sort`, `declare-const`, `declare-fun`, and `assert`, and a claim with premises have none of them. The kit runs no solver, so a statement that z3 refuses, such as one with a term that is not well sorted, has the relations of its text.

## The relations

| Relation | Relates a statement to | The Sudoku's px-23 |
|---|---|---|
| `declares` | Each symbol that it declares with `declare-sort`, `declare-const`, or `declare-fun`: the method `declared` of the parser | `cell` |
| `uses` | Each symbol that it declares and that an assertion names outside the scope of a variable of the same name that `forall`, `exists`, or `let` binds: the method `used` of the parser | `cell` |
| `reading` | Its line of English: its first line, when that line is a comment, without the semicolons that begin it and the white space at its ends | The cell at row 3, column 4 of the puzzle holds 3. |
| F, for a symbol F | The value V of each ground equation `(= (F A1 … An) V)` or `(= F V)` that it asserts | `cell`: `3` |
| F-k, for a symbol F and k from 1 to n | The argument Ak of each such equation | `cell-1`: `3`, and `cell-2`: `4` |

An assertion is a ground equation of F when it meets three conditions:

- It is `=` of exactly two terms.
- The first term is a symbol F that the statement declares with `declare-const`, or F applied to as many arguments as the sorts of F's `declare-fun` in the statement.
- Neither term holds `forall`, `exists`, `let`, `match`, or `lambda`, so neither holds a variable.

An assertion of another form, such as `(distinct …)`, `(=> … …)`, or `(= V (F A))`, relates the statement to no value, and the statement is reached through `declares` and `uses`.

### Members

A relation's members are text, and a query's literal names a member as [SPEC's `"<id>"`](../SPEC.md#semantics) names a claim: `"cell"` names the symbol `cell`, and `(image (converse uses) "cell")` lists the statements that use it.

- A symbol is its name. The quoted symbol `|queue length|` is the member `queue length`, and `|x|` and `x` are one member, as they are one symbol of SMT-LIB.
- A value and an argument are the term as SMT-LIB writes it: a symbol by its name, a numeral such as `3`, a string literal with its quotes such as `"A"`, and an application such as `(- 3)`.
- A reading is its line of English.

### Names

A relation's name is a name by [SPEC's grammar](../SPEC.md#grammar), `[a-z] [a-z0-9-]*`, so the kit names the relations of a symbol F only where F is such a name, and F-k is then a name too.

- A symbol that is no name, such as `Cell` or `|queue length|`, has no relation of its own, and the statements of its equations are reached through `uses` alone.
- A name that the core or the kit gives, `premise`, `conclusion`, `accept`, `reject`, `declares`, `uses`, or `reading`, keeps its own relation alone: a symbol `uses` has no relation of its own, as a symbol that is no name has none.
- A name that two relations of symbols would take is given to neither: in a view in which one statement asserts an equation of the function `f` of one argument and another asserts an equation of the constant `f-1`, both would take `f-1`, and the statements of both are reached through `uses`.

## Where a query names them

The web interface adds the logic kit's relations to every view that it reads, beside the relations of the kits of the other example stores, so a query in the list's box names them in every view of every store, and the list shows a member that is no claim, such as a symbol or a digit, as a value. A relation of a symbol is named in a view where a statement of the view asserts an equation of the symbol, and a query that names another is an error, "no relation is named f-1". The web interface names `cell`, `cell-1`, and `cell-2`, the relations that [the grid](23-web-interface.md#the-grid) draws, in every view, with no member in a store whose statements assert no equation of `cell`, so the grid's sets are queries of every store. `praxis query` on the command line reads the core's names and the sets of a named view, and no relation of a kit.

## Traversing the Sudoku

[The Sudoku](28-sudoku.md) writes each cell as a statement `(assert (= (cell R C) D))`, so `cell-1` is a cell's row, `cell-2` its column, and `cell` its digit. Each query of the table gives its answer in the list of the Sudoku's view file.

| Query | Answer |
|---|---|
| `(image (converse cell-1) "3")` | Every claim about row 3: the 10 statements px-20 to px-28 and px-83, the wrong digit |
| `(image premise (image (converse conclusion) (intersect (image (converse cell-1) "3") (image (converse cell-2) "4"))))` | The claims that the step for the cell at row 3, column 4 used: the 9 premises of px-107, which are the rule px-1 and px-5, px-6, px-7, px-14, px-15, px-16, px-25, and px-32 |
| `(image (converse uses) "cell")` | The 83 statements that use the symbol `cell`: the rule px-1, the 81 cells px-2 to px-82, and px-83 |
| `(intersect (image (converse uses) "cell") (image (converse cell) (image cell *)))` | The 82 cells that use the symbol `cell`, px-2 to px-83: each statement that uses it but the rule, which asserts no equation of `cell` |
| `(image cell "px-23")` | The value `3` |
| `(image declares "px-1")` | The value `cell` |

## The tests

The test `the_grid_shows_each_view_of_the_sudoku_by_its_own_marks` in `machines-tests/tests/wui.rs` asserts each row of the table above from the list's own page. The test `the_logic_kit_relates_each_smt_lib_statement_by_the_rules_of_its_page` writes a store of nine statements and asserts each rule of this page through `praxis wui --page`, and so asserts `declared` and `used` of the parser through the built program: the symbols that a statement declares and uses, among them a sort and a quoted symbol; a variable that `forall` or `let` binds; a reading that begins with two semicolons; an equation of a constant and of a function; a symbol that is no name; a name that two relations would take; a name that the kit gives; and a statement in English.

[1] [Barrett, Fontaine, and Tinelli, "The SMT-LIB Standard: Version 2.6"](https://smt-lib.org/language.shtml)
