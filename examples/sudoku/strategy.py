#!/usr/bin/env python3
import argparse
import re
import subprocess
import sys
from functools import reduce
from itertools import accumulate, islice, repeat
from typing import NamedTuple

NINE = range(1, 10)

FORMS = {
    "holds": "The cell at row {0}, column {1} of the puzzle holds {2}.",
    "lacks": "The cell at row {0}, column {1} of the puzzle does not hold {2}.",
}

LINE = re.compile(r"(\S+) \[[^\]]*\] (.*)")
CELL = r"The cell at row (\d), column (\d) of the puzzle "
UNIT = r"The nine cells of {} of the puzzle hold nine different digits\."
READ = {
    "holds": CELL + r"holds (\d)\.",
    "lacks": CELL + r"does not hold (\d)\.",
    "range": CELL + r"holds a digit from 1 to 9\.",
    "row": UNIT.format(r"row (\d)"),
    "column": UNIT.format(r"column (\d)"),
    "box": UNIT.format(r"the box of rows (\d) to (\d) and columns (\d) to (\d)"),
}


class Options(NamedTuple):
    read: tuple
    write: tuple
    render: tuple


class Unit(NamedTuple):
    named: str
    label: str
    places: tuple


class Grid(NamedTuple):
    ranges: dict
    units: tuple
    cells: dict
    lacks: dict


class Step(NamedTuple):
    fact: tuple
    premises: tuple


class Found(NamedTuple):
    steps: tuple
    said: str


class Dead(NamedTuple):
    steps: tuple
    premises: tuple
    said: str


class Going(NamedTuple):
    seen: frozenset
    supposed: dict


class Ended(NamedTuple):
    code: int
    said: str


def praxis(*words):
    return subprocess.run(
        ["praxis", *words], capture_output=True, encoding="utf-8", check=True
    )


def query(options, name):
    return [
        line.groups()
        for line in map(
            LINE.fullmatch, praxis("query", *options.read, name).stdout.splitlines()
        )
        if line is not None
    ]


def claimed(options, *words):
    return praxis("claim", *options.read, *options.write, *words).stdout.strip()


def stated(options, fact):
    kind, *numbers = fact
    label = claimed(options, FORMS[kind].format(*numbers))
    for path in options.render if kind == "holds" else ():
        line = "cell-{}-{}-{} {}\n".format(*numbers, label)
        with open(path, "r+", encoding="utf-8") as render:
            if line not in render.readlines():
                render.write(line)
    return label


def premised(premises):
    return [
        word for premise in dict.fromkeys(premises) for word in ("--premise", premise)
    ]


def implied(options, premises, conclusion):
    return claimed(options, *premised(premises), "--conclusion", conclusion)


def denied(options, premises):
    return claimed(options, *premised(premises))


def read(lines):
    seen = [
        (kind, label, tuple(map(int, numbers.groups())))
        for label, said in lines
        for kind, form in READ.items()
        for numbers in [re.fullmatch(form, said)]
        if numbers is not None
    ]

    def of(kind):
        return [(label, numbers) for known, label, numbers in seen if known == kind]

    return Grid(
        ranges={at: label for label, at in of("range")},
        units=(
            *(
                Unit(f"row {row}", label, tuple((row, column) for column in NINE))
                for label, (row,) in of("row")
            ),
            *(
                Unit(f"column {column}", label, tuple((row, column) for row in NINE))
                for label, (column,) in of("column")
            ),
            *(
                Unit(
                    f"the box of rows {top} to {bottom} and columns {left} to {right}",
                    label,
                    tuple(
                        (row, column)
                        for row in range(top, bottom + 1)
                        for column in range(left, right + 1)
                    ),
                )
                for label, (top, bottom, left, right) in of("box")
            ),
        ),
        cells={
            (row, column): (digit, label)
            for label, (row, column, digit) in of("holds")
        },
        lacks={
            (row, column, digit): label
            for label, (row, column, digit) in of("lacks")
        },
    )


def excluded(grid, at, digit):
    fact = ("lacks", *at, digit)
    return [
        *([(grid.lacks[(*at, digit)], ())] if (*at, digit) in grid.lacks else []),
        *(
            (fact, (Step(fact, (unit.label, grid.cells[place][1])),))
            for unit in grid.units
            if at in unit.places
            for place in unit.places
            if place in grid.cells and grid.cells[place][0] == digit
        ),
    ][:1]


def judged(left, outs, premises, fact, how, dead):
    steps = tuple(step for _, made in outs for step in made)
    refs = (*premises, *(ref for ref, _ in outs))
    if len(left) == 1:
        _, row, column, digit = fact(left[0])
        return [
            Found(
                (*steps, Step(fact(left[0]), refs)),
                f"row {row}, column {column}: {digit}, {how}, from {len(outs)} exclusions",
            )
        ]
    if not left:
        return [Dead(steps, refs, dead)]
    return []


def single(grid, at):
    outs = [excluded(grid, at, digit) for digit in NINE]
    return judged(
        [digit for digit, out in zip(NINE, outs) if not out],
        [pair for out in outs for pair in out],
        (grid.ranges[at],),
        lambda digit: ("holds", *at, digit),
        "the one digit that its row, column, and box leave it",
        f"row {at[0]}, column {at[1]} has no digit left",
    )


def hidden(grid, unit, digit):
    held = [grid.cells[place] for place in unit.places if place in grid.cells]
    free = [place for place in unit.places if place not in grid.cells]
    if digit in [value for value, _ in held] or not all(
        place in grid.ranges for place in free
    ):
        return []
    outs = [excluded(grid, place, digit) for place in free]
    return judged(
        [place for place, out in zip(free, outs) if not out],
        [pair for out in outs for pair in out],
        (
            unit.label,
            *(ref for _, ref in held),
            *(grid.ranges[place] for place in free),
        ),
        lambda at: ("holds", *at, digit),
        f"the one place that {unit.named} leaves the digit",
        f"{unit.named} has no place left for {digit}",
    )


def found(grid):
    ends = [
        *(
            end
            for at in sorted(grid.ranges)
            if at not in grid.cells
            for end in single(grid, at)
        ),
        *(end for unit in grid.units for digit in NINE for end in hidden(grid, unit, digit)),
    ]
    return [*(end for end in ends if isinstance(end, Dead)), *ends][:1]


def after(grid, steps):
    return grid._replace(
        cells={
            **grid.cells,
            **{
                (row, column): (digit, fact)
                for fact, _ in steps
                for kind, row, column, digit in [fact]
                if kind == "holds"
            },
        },
        lacks={
            **grid.lacks,
            **{
                (row, column, digit): fact
                for fact, _ in steps
                for kind, row, column, digit in [fact]
                if kind == "lacks"
            },
        },
    )


def followed(grid, steps=()):
    for end in found(grid):
        taken = (*steps, *end.steps)
        if isinstance(end, Dead):
            return [(taken, end)]
        return followed(after(grid, end.steps), taken)
    return []


def under(refs, by):
    more = refs | {premise for ref in refs if ref in by for premise in by[ref].premises}
    return refs if more == refs else under(more, by)


def written(options, steps, ids):
    def one(done, step):
        names, claims = done
        known = {**names, step.fact: stated(options, step.fact)}
        return known, (
            *claims,
            implied(
                options,
                [known.get(ref, ref) for ref in step.premises],
                known[step.fact],
            ),
        )

    return reduce(one, steps, (ids, ()))


def worked(options, going, claims, said, supposed):
    if going.seen.issuperset(claims):
        return Ended(
            1,
            "stuck: an earlier turn wrote each claim of this turn, and no assigned "
            f"machine has proved it: {said}",
        )
    print(said, file=sys.stderr, flush=True)
    ran = praxis("work", *options.read, *claims)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    return Going(going.seen.union(claims), supposed)


def suppose(options, grid, going):
    empty = [at for at in sorted(grid.ranges) if at not in grid.cells]
    left = {
        at: [digit for digit in NINE if not excluded(grid, at, digit)] for at in empty
    }
    facts = [
        ("holds", *at, digit)
        for at in sorted(empty, key=lambda at: (len(left[at]), at))
        for digit in left[at]
    ]
    refuted = [
        *islice(
            (
                (count, fact, steps, dead)
                for count, fact in enumerate(facts, 1)
                for steps, dead in followed(after(grid, (Step(fact, ()),)))
            ),
            1,
        )
    ]
    tried = facts[: refuted[0][0]] if refuted else facts
    ids = {
        **going.supposed,
        **{
            fact: stated(options, fact) for fact in tried if fact not in going.supposed
        },
    }
    for count, fact, steps, dead in refuted:
        _, row, column, digit = fact
        by = {step.fact: step for step in steps}
        rests = under(frozenset(dead.premises), by)
        chain = [step for step in steps if step.fact in rests]
        leaves = sorted(
            (ref for ref in rests if isinstance(ref, str)),
            key=lambda label: (len(label), label),
        )
        _, claims = written(options, chain, ids)
        no = denied(options, [ids[fact], *leaves])
        so = implied(options, leaves, stated(options, ("lacks", row, column, digit)))
        return worked(
            options,
            going,
            (*claims, no, so),
            f"suppose that row {row}, column {column} holds {digit}: {dead.said}, by "
            f"{len(chain)} steps from {len(leaves)} accepted statements, so the cell "
            f"does not hold {digit}; {count - 1} suppositions before it reach no dead end",
            ids,
        )
    return Ended(
        1,
        "stuck: the two rules find no cell, and none of the "
        f"{len(facts)} suppositions of one level reaches a dead end; "
        f"{len(empty)} cells are empty",
    )


def turn(going, options):
    accepted = query(options, "accepted")
    goals = [label for label, _ in query(options, "goals")]
    waiting = [goal for goal in goals if goal not in {label for label, _ in accepted}]
    grid = read(accepted)
    if goals and not waiting:
        return Ended(0, f"solved: the goal {', '.join(goals)} is accepted")
    for end in found(grid):
        if isinstance(end, Dead):
            return Ended(
                1, f"stuck: the accepted statements cannot all be true: {end.said}"
            )
        _, claims = written(options, end.steps, {})
        return worked(options, going, claims, end.said, going.supposed)
    if any((row, column) not in grid.cells for row in NINE for column in NINE):
        return suppose(options, grid, going)
    for goal in waiting[:1]:
        return worked(
            options,
            going,
            (implied(options, [ref for _, ref in grid.cells.values()], goal),),
            f"the goal {goal}: from the {len(grid.cells)} cells",
            going.supposed,
        )
    return Ended(0, "the grid is full, and the view has no goal")


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the Sudoku: two rules, and then suppose and refute."
    )
    parser.add_argument("--store", metavar="DIR", help="the folder of the store")
    parser.add_argument("--key", metavar="NAME", help="the key that signs each claim")
    parser.add_argument("--view", metavar="NAME", help="the named view that it reads")
    parser.add_argument(
        "--render",
        metavar="FILE",
        help="the store's render file, which gains a line for each cell that it states",
    )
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
        render=tuple(path for path in (given.render,) if path is not None),
    )
    try:
        ended = next(
            state
            for state in accumulate(
                repeat(options), turn, initial=Going(frozenset(), {})
            )
            if isinstance(state, Ended)
        )
    except subprocess.CalledProcessError as failed:
        ended = Ended(2, f"strategy.py: praxis {failed.cmd[1]}: {failed.stderr.strip()}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
