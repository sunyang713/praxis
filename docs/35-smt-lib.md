# SMT-LIB statements

`smt-decides` is a machine that computes. It reads statements written in SMT-LIB, the language in which solvers for satisfiability modulo theories take their input [1], and decides a claim with premises with z3 [2], the solver that Praxis links into the machine's file. [SPEC's table of the means of proof](../SPEC.md#means-of-proof) names this means "Computing" and describes it in one sentence: "A solver decides whether formulas imply a formula." The machine `solver` reaches z3 through a model's translation of English, and `smt-decides` gives z3 the statements as written, so its proof depends on no model. The two machines are two programs with two hashes and two keys, so a named view trusts the key of the machine that computes without trusting the key of the machine that asks a model.

## The exit

| Claim | z3 checks | Exit 0 | Exit 1 |
|---|---|---|---|
| Premises and a conclusion | The premises together with the negation of the conclusion | z3 answers unsat: in no case are the premises true and the conclusion false | z3 answers sat or unknown, or reaches its limit of 30 seconds |
| A NOT: premises and no conclusion | The premises together | z3 answers unsat: in no case are the premises all true | z3 answers sat or unknown, or reaches its limit of 30 seconds |

`smt-decides` exits 1, and so does not prove the claim, on a claim with no premises and on a claim with a statement outside the text that the next section gives. It decides so from the claim's statements alone, before z3 checks the claim. It exits 1 as well when z3 fails to run, such as when z3 makes no solver.

z3 runs with the random seed 0 and a limit of 30 seconds. `smt-decides` reads no argument, no environment variable, and no network, and asks no model: SPEC makes every setting of a machine part of its bytes, and the seed and the limit are constants in the machine's file. A claim therefore gets one exit on every computer on which z3 answers within the limit. A claim that z3 decides in 29 seconds on one computer can reach the limit on a slower computer, and gets exit 1 there.

The run's trace, on standard error, ends with z3's version, the seed, and the limit. When the machine proves a claim, the trace lists the statements of z3's unsat core: the premises, and the conclusion denied, that cannot all be true together.

## The text of a statement

A statement is UTF-8 text with no NUL character, written in the lexicon of SMT-LIB 2.6 [1]: parentheses, numerals, decimals, hexadecimals such as `#xff`, binaries such as `#b101`, string literals, symbols, quoted symbols such as `|a b|`, keywords, white space, and comments from `;` to the end of a line. The text is a sequence of commands, and a statement holds four commands:

| Command | Effect |
|---|---|
| `(declare-sort <symbol> <numeral>)` | Declares a sort with that number of parameters |
| `(declare-const <symbol> <sort>)` | Declares a constant of the sort |
| `(declare-fun <symbol> (<sort> ...) <sort>)` | Declares a function from the listed sorts to the last sort |
| `(assert <term>)` | States the term, which is of sort `Bool` |

A statement holds at least one `assert`, and a statement with several states them all together. SPEC asks that a statement state one proposition, so write one `assert` in each statement. Any other command, such as `set-option`, `set-logic`, `check-sat`, `define-fun`, `declare-datatypes`, `push`, or `pop`, puts the statement outside the text and gives exit 1: `smt-decides` runs the check itself, and a setting in a statement would change how the machine decides.

Each statement is also SMT-LIB that z3 reads on its own without an error. It declares each sort and each function that it uses, as SPEC's condition that a statement be self-contained asks, and each of its terms is well sorted. A term uses any theory that z3 reads, such as the integers, the reals, arrays, and bit-vectors, and any function of those theories, such as `distinct` of the core theory.

## Declarations that statements share

Each statement declares the symbols that it uses, so two statements about one thing both declare it. `smt-decides` reads the statements of a claim as one problem, by four rules:

- A symbol that two statements declare with the same declaration is one symbol. The same declaration is the same command once read: white space and comments do not count, `x` and `|x|` are one symbol, and `(declare-fun x () Int)` is the declaration `(declare-const x Int)`.
- A symbol that two statements of one claim declare differently, such as `(declare-const x Int)` in one and `(declare-const x Bool)` in another, gives exit 1.
- A statement declares each of its symbols once.
- Sorts and functions have separate names, as in SMT-LIB, so a sort and a constant can share a name.

## A line of English

A person reads these stores, so give each statement its English in a comment on its first line:

```smt2
; Row 1, column 3 holds 3.
(declare-const r1c3 Int)
(assert (= r1c3 3))
```

z3 and `smt-decides` skip the comment. The machine decides the assertion and reads no word of the comment, so the comment states the assertion's proposition only as faithfully as its writer wrote it. A statement's bytes include its comment, so two statements that differ in their comments alone are two claims of the store, with two ids.

## Examples

The claim {"The deploy has 2 approvals", "A deploy with 2 approvals or more ships"} ⇒ "The deploy ships" has these three statements:

```smt2
; The deploy has 2 approvals.
(declare-const approvals Int)
(assert (= approvals 2))
```

```smt2
; A deploy with 2 approvals or more ships.
(declare-const approvals Int)
(declare-const ships Bool)
(assert (=> (>= approvals 2) ships))
```

```smt2
; The deploy ships.
(declare-const ships Bool)
(assert ships)
```

z3 finds no case in which the two premises hold and the deploy does not ship, so `smt-decides` exits 0. With "The deploy has 1 approval" as the first premise, z3 finds such a case, and `smt-decides` exits 1.

A NOT from a 4-by-4 Sudoku has a statement of the rules, which declares the 16 cells, asserts that each holds a digit from 1 to 4, and asserts `distinct` of each row, column, and box, and the statements "Row 3, column 3 holds 4" and "Row 1, column 3 holds 4". Column 3 repeats the digit 4, so z3 answers unsat, `smt-decides` exits 0, and the trace lists the rules and the two cells as the unsat core.

## Claims that z3 decides in milliseconds

`smt-decides` asks z3 for a minimal unsat core. After z3 answers unsat, z3 checks the claim again without each statement in turn and keeps each statement without which the check is satisfiable. A proof therefore costs one unsatisfiable check and one satisfiable check for each statement that the proof needs, and in each satisfiable check z3 finds a case that keeps every other statement. The form of a statement decides the cost of those checks. The times below are z3's own, for claims of an earlier build of [the Sudoku](28-sudoku.md), whose steps each concluded a cell from the rule and 8 cells:

| Claim | Each cell's digit as the bounds `(<= 1 x 9)` | Each cell's digit as `(or (= x 1) … (= x 9))` |
|---|---|---|
| A step: the rule and 8 cells imply a ninth | 26.5 s in z3 5.5.0, and the limit of 30 s in the z3 of the build | 0.01 s |
| A cell from the rule and the 34 printed cells alone | 13.7 s in z3 5.5.0, and 16.5 s in the z3 of the build | 0.01 s |
| A NOT of one cell with two digits | 0.38 s in the z3 of the build, the run included | under 0.5 s, the run included |

A run of `smt-decides` that z3 decides in 0.01 s takes about 0.4 s in all, most of it in `praxis work`. To write claims that z3 decides in milliseconds:

1. Write a finite domain as a disjunction of equations, such as `(or (= x 1) (= x 2) (= x 3))`, and not as bounds, such as `(<= 1 x 3)`.
2. Write a statement without a quantifier where its domain is finite: a `forall` over the integers states its assertion for every integer, which is more than the cells of a grid.
3. Give a claim only the premises that its conclusion needs, since each needed premise costs one satisfiable check.
4. Before you add a claim to an example store, run `smt-decides` on it, and rewrite its statements when the run takes more than a second.

## The Sudoku's solve

[The Sudoku](28-sudoku.md)'s strategy is a Python script that links no z3: it deduces each cell by two rules and by suppositions that it refutes, and a machine of the example's folder, which reads sentences of English and no SMT-LIB, proves each step that the script writes. An earlier strategy of the Sudoku, a program `sudoku` that linked z3, asked z3 which empty cell the accepted statements force, about one cell and one digit at a time: a digit that the statements did not force cost one satisfiable check, and the forced digit cost one unsatisfiable check and the minimization of its core. The figures are of a build of that strategy, whose rule was one statement and which asked z3 at every turn; the rule is now 108 statements. The figures are of one check of the change that added that strategy, on an aarch64 Mac, with that build of the Sudoku timed alone:

| Figure | Value | Measured by |
|---|---|---|
| That build of the Sudoku alone: 131 claims and 214 actions | 27.2 s | A timed build of `examples/sudoku` alone, in that check |
| z3 in that strategy, for one cell: from reading the statements to the last check | 11.8 ms to 54.2 ms, in 1 to 9 checks; 1.08 s for the 47 cells | The line `z3 took … ms in … checks` that `sudoku` printed on standard error at each turn |
| z3 in that strategy, for the goal | 95.3 ms | The same line, at the turn of the goal |
| A run of `smt-decides` on one step, the run included | 11 ms to 37 ms, and 72 ms for the test's first run | A timed run of the built `smt-decides` on each step's context, in the same check |
| A run of `smt-decides` on the goal's claim, of 81 premises | 107 ms | The same check |
| The premises of a step | 7 to 23, and the rule and 8 cells in 37 of the 47 steps | The same check |

z3 took about 1.2 s of that build's 27.2 s. The rest was the 83 runs of `praxis work`, the 214 actions, each with its signature, and the 49 runs of the strategy, each of which read the store again. No step came near the second of the fourth rule above.

## Running it

To run `smt-decides` on a claim, add it to your named view as a machine, trust and assign the key that the command's line `machine <key> <hash>` gives, and name the claim to `praxis work`:

```sh
praxis view machine $PREFIX/libexec/praxis/smt-decides
praxis view trust <the machine's key>
praxis view assign <the machine's key> '(image (converse premise) *)'
praxis work px-3
```

`praxis work` prints `proved`, `not proved`, or `no sign`, and the trace goes to its standard error. The query assigns the machine the claims with premises, so `praxis work` with no claim named runs it on each claim with premises that your goals need, beside the assigned machines that ask a model.

`smt-decides` does not prove a claim in English: it signs exit 1 on it, which contests the claim where a machine that asks a model proves it. In a store that mixes the two, assign `smt-decides` a query that selects the claims whose statements are SMT-LIB.

## Reading a statement's symbols

The function `smt::statement` of the crate `praxis-machines` reads a statement by the rules of this page and gives its declarations and its assertions. Its method `declared` gives the symbols that the statement declares, and its method `used` gives each declared symbol that an assertion uses outside the scope of a variable of the same name that `forall`, `exists`, or `let` binds. The function `smt::disagreement` gives the first two statements of a list that declare one symbol differently. [The logic kit](36-logic-kit.md) computes its named relations with them.

---

[1] [Barrett, Fontaine, and Tinelli, "The SMT-LIB Standard: Version 2.6"](https://smt-lib.org/language.shtml)
[2] [de Moura and Bjørner, "Z3: An Efficient SMT Solver"](https://doi.org/10.1007/978-3-540-78800-3_24)
