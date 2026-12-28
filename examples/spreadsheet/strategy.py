#!/usr/bin/env -S uv run --no-project --with z3-solver==5.4.1.0
import argparse
import re
import subprocess
import sys
from functools import cache
from itertools import accumulate, product, repeat
from typing import NamedTuple

import z3

CLAIM = re.compile(r"(px-\d+) \[")
STATEMENTS = "(image (converse declares) (image declares *))"
SOURCED = "(image (converse accept) (image accept *))"

MONTHS = dict(
    zip(
        map(str, range(1, 13)),
        (
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ),
    )
)


class Options(NamedTuple):
    read: tuple
    write: tuple


class Sheet(NamedTuple):
    said: dict
    cells: dict
    held: list
    worlds: list
    formulas: list
    checks: list


class Ended(NamedTuple):
    code: int
    said: str


def praxis(*words):
    return subprocess.run(
        ["praxis", *words], capture_output=True, encoding="utf-8", check=True
    )


def labels(options, query):
    listed = praxis("query", *options.read, query).stdout.splitlines()
    return [line.group(1) for line in map(CLAIM.match, listed) if line is not None]


@cache
def stated(options, label):
    return praxis("context", *options.read, label).stdout.split("\n", 1)[1]


def claimed(options, premises=(), conclusion=(), statement=()):
    return praxis(
        "claim",
        *options.read,
        *options.write,
        *(word for premise in premises for word in ("--premise", premise)),
        *(word for concluded in conclusion for word in ("--conclusion", concluded)),
        *statement,
    ).stdout.strip()


def defines(equation):
    return (
        z3.is_eq(equation)
        and equation.num_args() == 2
        and equation.arg(0).num_args() > 0
        and equation.arg(0).decl().kind() == z3.Z3_OP_UNINTERPRETED
    )


def read(options):
    accepted = labels(options, "accepted")
    aside = labels(options, "aside")
    parts = {
        label: [
            part
            for assertion in z3.parse_smt2_string(stated(options, label))
            for part in (assertion.children() if z3.is_and(assertion) else [assertion])
        ]
        for label in labels(options, STATEMENTS)
    }
    cells = {
        label: found[0].arg(0).sexpr()
        for label, found in parts.items()
        if len(found) == 1
        and defines(found[0])
        and z3.is_int_value(z3.simplify(found[0].arg(1)))
    }
    sourced = [
        label
        for label in labels(options, SOURCED)
        if label in accepted and label in parts
    ]
    given = [label for label in sourced if label in cells]
    formulas = [
        (label, part)
        for label in sourced
        if label not in cells
        for part in parts[label]
        if defines(part)
    ]
    return Sheet(
        said={label: z3.And(*found) for label, found in parts.items()},
        cells=cells,
        held=[label for label in accepted if label in cells],
        worlds=list(
            product(
                *(
                    [label for label in given if cells[label] == cell]
                    for cell in dict.fromkeys(cells[label] for label in given)
                )
            )
        ),
        formulas=formulas,
        checks=[
            label
            for label in parts
            if label not in cells and label not in aside and label not in dict(formulas)
        ],
    )


def core(premises, facts):
    solver = z3.Solver()
    solver.set("smt.core.minimize", True)
    solver.add(facts)
    solver.add([z3.Implies(z3.Bool(label), said) for label, said in premises.items()])
    if solver.check([z3.Bool(label) for label in premises]) == z3.unsat:
        return tuple(sorted(literal.decl().name() for literal in solver.unsat_core()))
    return None


def figures(sheet, chosen):
    solver = z3.Solver()
    solver.add([sheet.said[label] for label in chosen])
    solver.add([equation for _, equation in sheet.formulas])
    if solver.check() != z3.sat:
        return []
    model = solver.model()
    return [
        (
            model,
            {
                label: sheet.said[label]
                for label in sheet.held
                if z3.is_true(model.eval(sheet.said[label], model_completion=True))
            },
        )
    ]


def english(function, arguments, amount):
    month = MONTHS.get(arguments[-1], f"month {arguments[-1]}")
    if (function, len(arguments)) == ("earned", 2):
        return f"In {month}, the budget earns {amount:,} from {arguments[0]}."
    if (function, len(arguments)) == ("spent", 2):
        return f"In {month}, the budget spends {amount:,} on {arguments[0]}."
    if (function, arguments) == ("cash", ["0"]):
        return f"At the start of January, the budget holds {amount:,} in cash."
    if (function, len(arguments)) == ("cash", 1) and amount < 0:
        return f"At the end of {month}, the budget is {-amount:,} short of cash."
    if (function, len(arguments)) == ("cash", 1):
        return f"At the end of {month}, the budget holds {amount:,} in cash."
    if (function, len(arguments)) == ("rate", 1):
        return f"In {month}, the rate is {amount:,} percent."
    if (function, len(arguments)) == ("total", 1):
        return f"The total of {arguments[0]} over all the months of the budget is {amount:,}."
    return f"({function} {' '.join(arguments)}) is {amount:,}."


def text(cell, amount):
    function = cell.decl()
    names = [
        argument
        for argument in cell.children()
        if argument.decl().kind() == z3.Z3_OP_UNINTERPRETED
    ]
    domain = " ".join(str(function.domain(at)) for at in range(function.arity()))
    return "\n".join(
        (
            f"; {english(function.name(), [str(argument) for argument in cell.children()], amount)}",
            *dict.fromkeys(f"(declare-sort {name.sort()} 0)" for name in names),
            *(f"(declare-const {name} {name.sort()})" for name in names),
            f"(declare-fun {function.name()} ({domain}) {function.range()})",
            f"(assert (= {cell.sexpr()} {f'(- {-amount})' if amount < 0 else amount}))",
        )
    )


def computed(sheet):
    return list(
        dict.fromkeys(
            ((rule, *needed), text(cell, value.as_long()))
            for chosen in sheet.worlds
            for model, known in figures(sheet, chosen)
            for filled in [{sheet.cells[label] for label in known}]
            for rule, equation in sheet.formulas
            for cell in [equation.arg(0)]
            if cell.sexpr() not in filled
            for value in [model.eval(cell, model_completion=True)]
            for needed in [core(known, [equation, cell != value])]
            if needed is not None
        )
    )


def verdict(said, check, known):
    proof = core(known, [z3.Not(said)])
    clash = core({**known, check: said}, []) or ()
    if proof:
        return [(proof, (check,))]
    if check in clash and clash[1:]:
        return [(tuple(label for label in clash if label != check), (check,)), (clash, ())]
    return []


def decided(sheet):
    return list(
        dict.fromkeys(
            claim
            for chosen in sheet.worlds
            for _, known in figures(sheet, chosen)
            for check in sheet.checks
            for claim in verdict(sheet.said[check], check, known)
        )
    )


def turn(seen, options):
    sheet = read(options)
    cells = computed(sheet)
    steps = [
        claimed(options, premises, [claimed(options, statement=[said])])
        for premises, said in cells
    ] or [claimed(options, premises, conclusion) for premises, conclusion in decided(sheet)]
    if seen.issuperset(steps) and cells:
        return Ended(1, "stuck: no assigned machine has proved the cells of the last turn")
    if seen.issuperset(steps):
        return Ended(0, "recalculated: z3 finds no cell to compute and no check to decide")
    ran = praxis("work", *options.read, *steps)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    return seen.union(steps)


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the spreadsheet: write each cell that z3 computes "
        "from a formula and the accepted cells, and each check that z3 decides."
    )
    parser.add_argument("--store", metavar="DIR", help="the folder of the store")
    parser.add_argument("--key", metavar="NAME", help="the key that signs each claim")
    parser.add_argument("--view", metavar="NAME", help="the named view that it reads")
    given = parser.parse_args(words)
    options = Options(
        read=tuple(
            word
            for flag, value in (("--store", given.store), ("--view", given.view))
            if value is not None
            for word in (flag, value)
        ),
        write=tuple(
            word
            for flag, value in (("--key", given.key),)
            if value is not None
            for word in (flag, value)
        ),
    )
    try:
        ended = next(
            state
            for state in accumulate(repeat(options), turn, initial=frozenset())
            if isinstance(state, Ended)
        )
    except subprocess.CalledProcessError as failed:
        ended = Ended(2, f"strategy.py: praxis {failed.cmd[1]}: {failed.stderr.strip()}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
