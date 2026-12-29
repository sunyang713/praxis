# The logic kit

The logic kit reads the statements of a store that are written in SMT-LIB and computes named relations over them. [SPEC's kits](../SPEC.md#kits) define a kit: "A *kit* supplies statements in a language, machines that read them, and named relations over them." The logic kit's language is the text of [SMT-LIB statements](35-smt-lib.md), its machine is `smt-decides`, and its named relations are those of this page. It adds no type of action and no rule of acceptance, and acceptance reads none of its relations. It is one kit for every store: a page traverses a store whose statements are SMT-LIB by these relations, and the store needs no kit of its own.

## Reading a statement

The kit reads each statement of a view with `praxis_machines::smt::statement`, the function with which `smt-decides` reads a statement, so a statement has the kit's relations exactly when `smt-decides` reads its text. A statement in English, a statement with a command other than `declare-sort`, `declare-const`, `declare-fun`, and `assert`, and a claim with premises have none of them. The kit runs no solver, so a statement that z3 refuses, such as one with a term that is not well sorted, has the relations of its text.

## The relations

| Relation | Relates a statement to | A statement that declares `cell`, asserts `(= (cell 7 2) 3)`, and begins with the comment "; The cell at row 7, column 2 of the puzzle holds 3." |
|---|---|---|
| `declares` | Each symbol that it declares with `declare-sort`, `declare-const`, or `declare-fun`: the method `declared` of the parser | `cell` |
| `uses` | Each symbol that it declares and that an assertion names outside the scope of a variable of the same name that `forall`, `exists`, or `let` binds: the method `used` of the parser | `cell` |
| `reading` | Its line of English: its first line, when that line is a comment, without the semicolons that begin it and the white space at its ends | The cell at row 7, column 2 of the puzzle holds 3. |
| F, for a symbol F | The value V of each ground equation `(= (F A1 … An) V)` or `(= F V)` that it asserts | `cell`: `3` |
| F-k, for a symbol F and k from 1 to n | The argument Ak of each such equation | `cell-1`: `7`, and `cell-2`: `2` |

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

The web interface adds the logic kit's relations to every view that it reads, so a query in the search box names them for every store, and the answer shows a member that is no claim, such as a symbol or a digit, as a value. A relation of a symbol is named in a view where a statement of the view asserts an equation of the symbol, and a query that names another is an error, "no relation is named f-1". The command line, the terminal interface, and the MCP interface add the same relations by the same function, so `praxis query` names them as the search box does.

## The tests

The test `the_logic_kit_relates_each_smt_lib_statement_by_the_rules_of_its_page` in `machines-tests/tests/wui.rs` writes a store of nine statements and draws a query of each rule of this page through `praxis wui --scene`.

[1] [Barrett, Fontaine, and Tinelli, "The SMT-LIB Standard: Version 2.6"](https://smt-lib.org/language.shtml)
