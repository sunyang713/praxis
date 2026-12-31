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
    "holds": "{3}he cell at row {0}, column {1} of the puzzle holds {2}",
    "lacks": "{3}he cell at row {0}, column {1} of the puzzle does not hold {2}",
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


class Unit(NamedTuple):
    named: str
    label: str
    places: tuple


class Grid(NamedTuple):
    ranges: dict
    units: tuple
    cells: dict
    lacks: dict
    depth: dict
    root: tuple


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
    kind, *rest = fact
    if kind == "if":
        return claimed(
            options,
            "If {}, then {}.".format(
                *(FORMS[part].format(*numbers, "t") for part, *numbers in rest)
            ),
        )
    return claimed(options, FORMS[kind].format(*rest, "T") + ".")


def premised(premises):
    return [
        word for premise in dict.fromkeys(premises) for word in ("--premise", premise)
    ]


def implied(options, premises, conclusion):
    return claimed(options, *premised(premises), "--conclusion", conclusion)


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
        depth={},
        root=(),
    )


def linked(root, label, ref, fact):
    if isinstance(ref, str):
        return (fact, (Step(fact, (label, ref)),))
    link = ("if", ref, fact)
    if ref == root:
        return (link, (Step(link, (label,)),))
    then = ("if", root, fact)
    return (then, (Step(link, (label,)), Step(then, (("if", root, ref), link))))


def excluded(grid, at, digit):
    fact = ("lacks", *at, digit)
    return [
        *([(grid.lacks[(*at, digit)], ())] if (*at, digit) in grid.lacks else []),
        *(
            linked(grid.root, label, ref, fact)
            for label, ref in sorted(
                (
                    (unit.label, ref)
                    for unit in grid.units
                    if at in unit.places
                    for place in unit.places
                    if place in grid.cells
                    for held, ref in [grid.cells[place]]
                    if held == digit
                ),
                key=lambda pair: grid.depth.get(pair[1], 0),
            )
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


def ended(grid, at, outs):
    return [
        Dead(
            (
                *(step for _, made in outs for step in made),
                Step(must, (grid.ranges[at], *(ref for ref, _ in rest))),
            ),
            (must, out),
            f"row {at[0]}, column {at[1]} then holds {digit}, and the view accepts "
            f"that it does not hold {digit}",
        )
        for digit, (out, _) in zip(NINE, outs)
        if isinstance(out, str) or out[0] == "lacks"
        for must in [("if", grid.root, ("holds", *at, digit))]
        for rest in [[pair for taken, pair in zip(NINE, outs) if taken != digit]]
    ][:1]


def chased(grid, steps=()):
    tight = [
        (at, outs)
        for at in sorted(grid.ranges)
        if at not in grid.cells
        for outs in [[excluded(grid, at, digit) for digit in NINE]]
        if sum(map(len, outs)) > 7
    ]
    ends = [
        (steps, dead)
        for at, outs in tight
        if all(outs)
        for dead in ended(grid, at, [pair for out in outs for pair in out])
    ]
    forced = [
        (("holds", *at, digit), at, [pair for out in outs for pair in out])
        for at, outs in tight
        for digit, out in zip(NINE, outs)
        if not out
    ]
    if ends or not forced:
        return ends
    return chased(
        grid._replace(
            cells={
                **grid.cells,
                **{at: (fact[3], fact) for fact, at, _ in forced},
            },
            depth={
                **grid.depth,
                **{fact: 1 + max(grid.depth.values()) for fact, _, _ in forced},
            },
        ),
        (
            *steps,
            *(
                step
                for fact, at, pairs in forced
                for step in (
                    *(step for _, made in pairs for step in made),
                    Step(
                        ("if", grid.root, fact),
                        (grid.ranges[at], *(ref for ref, _ in pairs)),
                    ),
                )
            ),
        ),
    )


def refuted(grid, fact):
    _, row, column, digit = fact
    return sorted(
        (
            ([step for step in by.values() if step.fact in rests], dead)
            for steps, dead in chased(
                grid._replace(
                    cells={**grid.cells, (row, column): (digit, fact)},
                    depth={fact: 1},
                    root=fact,
                )
            )
            for by in [{step.fact: step for step in (*steps, *dead.steps)}]
            for rests in [under(frozenset(dead.premises), by)]
        ),
        key=lambda end: len(end[0]),
    )[:1]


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


def worked(options, seen, claims, said):
    if seen.issuperset(claims):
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
    return seen.union(claims)


def suppose(options, grid, seen):
    empty = [at for at in sorted(grid.ranges) if at not in grid.cells]
    left = {
        at: [digit for digit in NINE if not excluded(grid, at, digit)] for at in empty
    }
    facts = [
        ("holds", *at, digit)
        for at in sorted(empty, key=lambda at: (len(left[at]), at))
        for digit in left[at]
    ]
    ends = [
        *islice(
            (
                (count, fact, chain, dead)
                for count, fact in enumerate(facts, 1)
                for chain, dead in refuted(grid, fact)
            ),
            1,
        )
    ]
    for count, fact, chain, dead in ends:
        _, row, column, digit = fact
        supposed = stated(options, fact)
        return worked(
            options,
            seen,
            written(
                options,
                (*chain, Step(("lacks", row, column, digit), dead.premises)),
                {},
            )[1],
            f"suppose that row {row}, column {column} holds {digit}, the statement "
            f"{supposed}: {dead.said}, by {len(chain)} steps, so the cell does not "
            f"hold {digit}; {count - 1} suppositions before it reach no dead end",
        )
    return Ended(
        1,
        "stuck: the two rules find no cell, and none of the "
        f"{len(facts)} suppositions of one level reaches a dead end; "
        f"{len(empty)} cells are empty",
    )


def turn(seen, options):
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
        return worked(options, seen, claims, end.said)
    if any((row, column) not in grid.cells for row in NINE for column in NINE):
        return suppose(options, grid, seen)
    for goal in waiting[:1]:
        return worked(
            options,
            seen,
            (implied(options, [ref for _, ref in grid.cells.values()], goal),),
            f"the goal {goal}: from the {len(grid.cells)} cells",
        )
    return Ended(0, "the grid is full, and the view has no goal")


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the Sudoku: two rules, and then suppose and refute."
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
            for state in accumulate(
                repeat(options), turn, initial=frozenset()
            )
            if isinstance(state, Ended)
        )
    except subprocess.CalledProcessError as failed:
        ended = Ended(2, f"strategy.py: praxis {failed.cmd[1]}: {failed.stderr.strip()}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
