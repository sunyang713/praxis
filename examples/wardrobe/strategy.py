#!/usr/bin/env -S uv run --no-project --with z3-solver==5.4.1.0
import argparse
import re
import subprocess
import sys
from datetime import datetime
from functools import cache, reduce
from itertools import accumulate, repeat
from typing import NamedTuple

import z3

CLAIM = re.compile(r"(px-\d+) \[")
MEMBER = re.compile(r"key (.*)")
STATEMENTS = "(image (converse declares) (image declares *))"
NOTS = "(minus (image (converse premise) *) (image (converse conclusion) *))"
WISHES = "(image (converse wants) (image wants *))"
DAILY = (
    "temp-1",
    "rain-1",
    "wind-1",
    "sun-1",
    "formal-1",
    "sport-1",
    "outdoor-1",
    "wants-1",
)
MILLISECONDS = 30000


class Slot(NamedTuple):
    piece: str
    layer: str


SLOTS = (Slot("top", "torso"), Slot("bottom", "legs"), Slot("shoes", "feet"))


class Options(NamedTuple):
    read: tuple
    write: tuple


class Wardrobe(NamedTuple):
    worn: dict
    wishing: dict
    dates: dict
    rails: dict


class Week(NamedTuple):
    name: str
    stated: list
    impossible: set


class Step(NamedTuple):
    premises: tuple
    statement: tuple
    said: str


class Ended(NamedTuple):
    code: int
    said: str


class Unknown(Exception):
    pass


def praxis(*words):
    return subprocess.run(
        ["praxis", *words], capture_output=True, encoding="utf-8", check=True
    )


def answered(options, query):
    return praxis("query", *options.read, query).stdout.splitlines()


def related(options, relation, query):
    ran = subprocess.run(
        ["praxis", "query", *options.read, query],
        capture_output=True,
        encoding="utf-8",
        check=False,
    )
    unnamed = ran.returncode != 0 and f"no relation is named {relation}" in ran.stderr
    if not unnamed:
        ran.check_returncode()
    return [] if unnamed else ran.stdout.splitlines()


def labels(lines):
    return [line.group(1) for line in map(CLAIM.match, lines) if line is not None]


def members(lines):
    return [line.group(1) for line in map(MEMBER.match, lines) if line is not None]


def united(terms):
    return reduce(lambda joined, term: f"(union {joined} {term})", terms)


def holding(options, relation):
    return labels(
        related(options, relation, f"(image (converse {relation}) (image {relation} *))")
    )


@cache
def value(options, relation, label):
    return max(members(answered(options, f"(image {relation} {label})")))


@cache
def stated(options, label):
    return praxis("context", *options.read, label).stdout.split("\n", 1)[1]


@cache
def said(options, label):
    return z3.And(*z3.parse_smt2_string(stated(options, label)))


def claimed(options, premises=(), conclusion=(), statement=()):
    return praxis(
        "claim",
        *options.read,
        *options.write,
        *(word for premise in premises for word in ("--premise", premise)),
        *(word for concluded in conclusion for word in ("--conclusion", concluded)),
        *statement,
    ).stdout.strip()


def read(options):
    return Wardrobe(
        worn={
            label: (int(day), slot.piece)
            for slot in SLOTS
            for label in holding(options, f"{slot.piece}-1")
            for day in [value(options, f"{slot.piece}-1", label)]
            if day.isdecimal()
        },
        wishing={
            label: value(options, "wants-1", label)
            for label in holding(options, "wants-1")
        },
        dates={
            int(day): date
            for label in holding(options, "date-1")
            for day in [value(options, "date-1", label)]
            for date in [value(options, "date", label)]
            if day.isdecimal() and date.isdecimal()
        },
        rails={
            slot.layer: [
                value(options, "layer-1", label)
                for label in labels(
                    related(options, "layer", f'(image (converse layer) "{slot.layer}")')
                )
            ]
            for slot in SLOTS
        },
    )


def lost(options, denial):
    wished = labels(
        related(options, "wants", f"(intersect (image premise {denial}) {WISHES})")
    )
    days = [
        day
        for relation in DAILY
        if not wished
        for day in members(
            related(options, relation, f"(image {relation} (image premise {denial}))")
        )
        if day.isdecimal()
    ]
    quoted = [f'"{day}"' for day in days]
    facts = [
        label
        for relation in DAILY
        if quoted
        for label in labels(
            related(
                options, relation, f"(image (converse {relation}) {united(quoted)})"
            )
        )
    ]
    return wished + facts, days


def week(options, name, among):
    held = f"(accepted {among})"
    found = [
        lost(options, denial)
        for denial in labels(
            answered(
                options,
                f"(minus (intersect {NOTS} {held}) (image (converse premise) (minus * {held})))",
            )
        )
    ]
    aside = [label for dropped, _ in found for label in dropped]
    kept = f"(accepted (minus {among} {united(aside)}))" if aside else held
    return Week(
        name=name,
        stated=labels(answered(options, f"(intersect {kept} {STATEMENTS})")),
        impossible={int(day) for _, days in found for day in days},
    )


def weeks(options):
    disputing = members(answered(options, "(image accept contested)"))
    chosen = [
        (
            f"the week of the key {machine:.8}",
            "(minus * (minus (image (converse accept) {0})"
            " (image (converse accept) (minus (image accept *) {0}))))".format(
                united([f'"{other}"' for other in disputing if other != machine])
            ),
        )
        for machine in disputing
        if disputing[1:]
    ] or [("the week", "*")]
    return [week(options, name, among) for name, among in chosen]


def core(premises, denied):
    solver = z3.Solver()
    solver.set("smt.core.minimize", True)
    solver.set("timeout", MILLISECONDS)
    literals = [z3.Bool(label) for label in premises] + [
        z3.FreshBool("statement") for _ in denied
    ]
    solver.add(
        [
            z3.Implies(literal, formula)
            for literal, formula in zip(
                literals, [*premises.values(), *map(z3.Not, denied)]
            )
        ]
    )
    answer = solver.check(literals)
    if answer == z3.unknown:
        raise Unknown(solver.reason_unknown())
    if answer == z3.sat:
        return []
    named = {literal.decl().name() for literal in solver.unsat_core()}
    return [tuple(label for label in premises if label in named)]


def dated(date):
    when = datetime.strptime(date, "%Y%m%d")
    return f"{when:%A} {when.day} {when:%B} {when.year}"


def piece(slot, day, date, garment):
    return "\n".join(
        (
            (
                f"; On {dated(date)} the wearer wears the {garment.replace('-', ' ')}"
                f" on the {slot.layer}."
            ),
            "(declare-sort Garment 0)",
            f"(declare-const {garment} Garment)",
            f"(declare-fun {slot.piece} (Int) Garment)",
            f"(assert (= ({slot.piece} {day}) {garment}))",
        )
    )


def clash(week, known, what):
    return [
        Step(
            premises=needed,
            statement=(),
            said=f"{week.name}: {what} cannot all be true,"
            f" by {len(needed)} of {len(known)} statements",
        )
        for needed in core(known, [])
    ]


def forced(week, known, order, how):
    return (
        Step(
            premises=needed,
            statement=(text,),
            said=f"{week.name}: {dated(date)}, the {garment.replace('-', ' ')}"
            f" on the {slot.layer}, {how} by {len(needed)} of {len(known)} statements",
        )
        for day, date, slot, garment in order
        for text in [piece(slot, day, date, garment)]
        for needed in core(known, [z3.And(*z3.parse_smt2_string(text))])
    )


def known(options, chosen):
    return {label: said(options, label) for label in chosen}


def plan(options, wardrobe, week):
    pieces = [label for label in week.stated if label in wardrobe.worn]
    rest = [label for label in week.stated if label not in wardrobe.worn]
    wishes = [label for label in rest if label in wardrobe.wishing]
    facts = [label for label in rest if label not in wardrobe.wishing]
    decided = {wardrobe.worn[label] for label in pieces}
    wished = {
        int(day)
        for day in (wardrobe.wishing[label] for label in wishes)
        if day.isdecimal()
    }
    undecided = [
        (day, date, slot, garment)
        for day, date in sorted(wardrobe.dates.items())
        if day not in week.impossible
        for slot in SLOTS
        if (day, slot.piece) not in decided
        for garment in wardrobe.rails[slot.layer]
    ]
    hoped = sorted(undecided, key=lambda candidate: candidate[0] not in wished)
    attempts = (
        lambda: clash(week, known(options, facts), "the facts of the week"),
        lambda: clash(
            week, known(options, facts + wishes), "the facts and the wishes of the week"
        ),
        lambda: forced(week, known(options, facts + pieces), undecided, "forced"),
        lambda: forced(
            week,
            known(options, facts + wishes + pieces),
            hoped if wishes else [],
            "chosen with the wishes",
        ),
    )
    return (step for attempt in attempts for step in attempt())


def turn(seen, options):
    wardrobe = read(options)
    found = weeks(options)
    step = next(
        (step for week in found for step in plan(options, wardrobe, week)), None
    )
    if step is None:
        return Ended(
            0,
            "dressed: "
            + "; ".join(
                f"{week.name},"
                f" {len([label for label in week.stated if label in wardrobe.worn])} pieces"
                for week in found
            ),
        )
    wrote = claimed(
        options,
        step.premises,
        [claimed(options, statement=[text]) for text in step.statement],
    )
    if wrote in seen:
        return Ended(
            1,
            f"stuck: {step.said}: an earlier turn wrote the claim,"
            " and no assigned machine has proved it",
        )
    print(step.said, file=sys.stderr)
    ran = praxis("work", *options.read, wrote)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    return seen.union([wrote])


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the wardrobe: write each piece of each day's outfit "
        "that z3 finds forced by the accepted statements, or chosen with the wishes, "
        "and each NOT that z3 finds in them."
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
    except z3.Z3Exception as failed:
        ended = Ended(2, f"strategy.py: z3: {failed}")
    except Unknown as failed:
        ended = Ended(2, f"strategy.py: z3 answered unknown: {failed}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
