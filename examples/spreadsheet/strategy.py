#!/usr/bin/env python3
import argparse
import re
import subprocess
import sys
from itertools import accumulate, product, repeat
from typing import NamedTuple

YEAR = range(1, 13)
MONTHS = (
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
)

LISTED = re.compile(r"(px-\d+) \[[^\]]*\] (.*)")
SOURCED = "(image (converse accept) (image accept *))"

AMOUNT = r"(0|[1-9][0-9]{0,2}(?:,[0-9]{3})*)"
SHORT = r"([1-9][0-9]{0,2}(?:,[0-9]{3})*)"
MONTH = "(" + "|".join(MONTHS) + ")"
LINE = r"(?!and\b)[a-z]+"
LINES = f"({LINE}|{LINE} and {LINE}|(?:{LINE}, )+and {LINE})"


class Options(NamedTuple):
    read: tuple
    write: tuple
    render: tuple


class Sheet(NamedTuple):
    cells: dict
    held: list
    worlds: list
    formulas: list
    checks: list


class Ended(NamedTuple):
    code: int
    said: str


def amount(text):
    return int(text.replace(",", ""))


def month(name):
    return MONTHS.index(name) + 1


def listed(text):
    return re.split(", and | and |, ", text)


def share(spent, percent, earned):
    return [
        (
            ("spent", spent, at),
            (("earned", earned, at),),
            lambda sold: amount(percent) * sold // 100,
        )
        for at in YEAR
    ]


def taxed():
    return [
        (
            ("spent", "tax", at),
            (("rate", at), ("earned", "sales", at)),
            lambda rate, sold: rate * sold // 100,
        )
        for at in YEAR
    ]


def flow(earned, spent):
    return [
        (
            ("cash", at),
            (
                ("cash", at - 1),
                *(("earned", line, at) for line in listed(earned)),
                *(("spent", line, at) for line in listed(spent)),
            ),
            lambda before, *moved: before
            + sum(moved[: len(listed(earned))])
            - sum(moved[len(listed(earned)) :]),
        )
        for at in YEAR
    ]


def totals(first, last, earned, spent):
    return [
        (
            ("total", line, month(first), month(last)),
            tuple((kind, line, at) for at in range(month(first), month(last) + 1)),
            lambda *summed: sum(summed),
        )
        for kind, lines in (("earned", earned), ("spent", spent))
        for line in listed(lines)
    ]


def floor(first, last):
    def judged(held):
        cash = [
            held[("cash", at)]
            for at in range(month(first), month(last) + 1)
            if ("cash", at) in held
        ]
        short = [label for label, value in cash if value < 0]
        if short:
            return [(False, short[:1])]
        if len(cash) < month(last) - month(first) + 1:
            return []
        return [(True, [label for label, _ in cash])]

    return judged


def level(first, last):
    def judged(held):
        rates = [
            held[("rate", at)]
            for at in range(month(first), month(last) + 1)
            if ("rate", at) in held
        ]
        other = [label for label, value in rates if value != rates[0][1]]
        if other:
            return [(False, [rates[0][0], other[0]])]
        if len(rates) < month(last) - month(first) + 1:
            return []
        return [(True, [label for label, _ in rates])]

    return judged


def balanced(first, last, earned, spent):
    came = [
        ("cash", month(first) - 1),
        *(("total", line, month(first), month(last)) for line in listed(earned)),
    ]
    went = [
        *(("total", line, month(first), month(last)) for line in listed(spent)),
        ("cash", month(last)),
    ]

    def judged(held):
        if not all(name in held for name in (*came, *went)):
            return []
        return [
            (
                sum(held[name][1] for name in came) == sum(held[name][1] for name in went),
                [held[name][0] for name in (*came, *went)],
            )
        ]

    return judged


CELLS = (
    (
        f"At the start of January, the budget holds {AMOUNT} in cash\\.",
        lambda held: (("cash", 0), amount(held)),
    ),
    (
        f"At the end of {MONTH}, the budget holds {AMOUNT} in cash\\.",
        lambda at, held: (("cash", month(at)), amount(held)),
    ),
    (
        f"At the end of {MONTH}, the budget is {SHORT} short of cash\\.",
        lambda at, short: (("cash", month(at)), -amount(short)),
    ),
    (
        f"In {MONTH}, the budget earns {AMOUNT} from ({LINE})\\.",
        lambda at, earned, line: (("earned", line, month(at)), amount(earned)),
    ),
    (
        f"In {MONTH}, the budget spends {AMOUNT} on ({LINE})\\.",
        lambda at, spent, line: (("spent", line, month(at)), amount(spent)),
    ),
    (
        f"In {MONTH}, the budget sets tax aside at {AMOUNT} percent of its sales\\.",
        lambda at, rate: (("rate", month(at)), amount(rate)),
    ),
    (
        f"From {MONTH} to {MONTH}, the total of ({LINE}) is {AMOUNT}\\.",
        lambda first, last, line, total: (
            ("total", line, month(first), month(last)),
            amount(total),
        ),
    ),
)

FORMULAS = (
    (
        (
            f"In each month, the budget spends on ({LINE}) {AMOUNT} percent of what it "
            f"earns from ({LINE}), rounded down\\."
        ),
        share,
    ),
    (
        (
            "In each month, the budget spends on tax the rate at which it sets tax aside "
            "in that month, in percent, of what it earns from sales, rounded down\\."
        ),
        taxed,
    ),
    (
        (
            "At the end of each month, the budget holds the cash that it held when the "
            f"month began, plus what it earns from {LINES}, less what it spends on {LINES}\\."
        ),
        flow,
    ),
    (
        (
            f"From {MONTH} to {MONTH}, the total of a line is the sum of what the budget "
            f"earns from it in each month, for {LINES}, and the sum of what the budget "
            f"spends on it in each month, for {LINES}\\."
        ),
        totals,
    ),
)

CHECKS = (
    (
        (
            f"At the end of every month from {MONTH} to {MONTH}, the budget holds at "
            "least 0 in cash\\."
        ),
        floor,
    ),
    (
        f"The budget sets tax aside at one rate in every month from {MONTH} to {MONTH}\\.",
        level,
    ),
    (
        (
            f"From {MONTH} to {MONTH}, the budget balances: the cash at the start of \\1 "
            f"and the totals? of {LINES} come to the totals? of {LINES} and the cash at "
            "the end of \\2\\."
        ),
        balanced,
    ),
)


def known(forms, text):
    return [
        made(*found.groups())
        for form, made in forms
        for found in [re.fullmatch(form, text)]
        if found is not None
    ]


def said(name, value):
    kind, *rest = name
    if kind == "cash" and rest[0] == 0:
        return f"At the start of January, the budget holds {value:,} in cash."
    if kind == "cash" and value < 0:
        return f"At the end of {MONTHS[rest[0] - 1]}, the budget is {-value:,} short of cash."
    if kind == "cash":
        return f"At the end of {MONTHS[rest[0] - 1]}, the budget holds {value:,} in cash."
    if kind == "earned":
        return f"In {MONTHS[rest[1] - 1]}, the budget earns {value:,} from {rest[0]}."
    if kind == "spent":
        return f"In {MONTHS[rest[1] - 1]}, the budget spends {value:,} on {rest[0]}."
    if kind == "rate":
        return (
            f"In {MONTHS[rest[0] - 1]}, the budget sets tax aside at {value:,} percent "
            "of its sales."
        )
    return (
        f"From {MONTHS[rest[1] - 1]} to {MONTHS[rest[2] - 1]}, the total of {rest[0]} "
        f"is {value:,}."
    )


def drawn(label, name, value):
    kind, *rest = name
    return [
        f"measure-{label} {kind}",
        *(f"line-{label} {rest[0]}" for _ in rest[1:]),
        *(f"month-{label} {at}" for at in rest[-1:] if kind != "total"),
        f"amount-{label} {value}",
    ]


def praxis(*words):
    return subprocess.run(
        ["praxis", *words], capture_output=True, encoding="utf-8", check=True
    )


def query(options, text):
    return sorted(
        (
            line.groups()
            for line in map(
                LISTED.fullmatch, praxis("query", *options.read, text).stdout.splitlines()
            )
            if line is not None
        ),
        key=lambda found: int(found[0][3:]),
    )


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
    stated = query(options, "*")
    accepted = [label for label, _ in query(options, "accepted")]
    aside = [label for label, _ in query(options, "aside")]
    sourced = [label for label, _ in query(options, SOURCED) if label in accepted]
    cells = {label: cell for label, text in stated for cell in known(CELLS, text)}
    given = [label for label in sourced if label in cells]
    for path in options.render:
        with open(path, "r+", encoding="utf-8") as render:
            written = render.read().splitlines()
            render.writelines(
                f"{line}\n"
                for label, (name, value) in cells.items()
                for line in drawn(label, name, value)
                if line not in written
            )
    return Sheet(
        cells=cells,
        held=[label for label in accepted if label in cells],
        worlds=list(
            product(
                *(
                    [label for label in given if cells[label][0] == name]
                    for name in dict.fromkeys(cells[label][0] for label in given)
                )
            )
        ),
        formulas=[
            (label, *formula)
            for label, text in stated
            if label in sourced
            for formulas in known(FORMULAS, text)
            for formula in formulas
        ],
        checks=[
            (label, judged)
            for label, text in stated
            if label not in aside
            for judged in known(CHECKS, text)
        ],
    )


def settled(model, formulas):
    more = {
        name: made(*(model[part] for part in needed))
        for _, name, needed, made in formulas
        if name not in model and all(part in model for part in needed)
    }
    return settled({**model, **more}, formulas) if more else model


def figures(sheet, chosen):
    model = settled(dict(sheet.cells[label] for label in chosen), sheet.formulas)
    return model, {
        name: (label, value)
        for label in sheet.held
        for name, value in [sheet.cells[label]]
        if model.get(name) == value
    }


def computed(sheet):
    return list(
        dict.fromkeys(
            ((rule, *(held[part][0] for part in needed)), name, model[name])
            for chosen in sheet.worlds
            for model, held in [figures(sheet, chosen)]
            for rule, name, needed, _ in sheet.formulas
            if name not in held and all(part in held for part in needed)
        )
    )


def decided(sheet):
    return list(
        dict.fromkeys(
            claim
            for chosen in sheet.worlds
            for _, held in [figures(sheet, chosen)]
            for check, judged in sheet.checks
            for holds, labels in judged(held)
            for claim in (
                [(tuple(labels), (check,))]
                if holds
                else [(tuple(labels), (check,)), ((*labels, check), ())]
            )
        )
    )


def turn(seen, options):
    sheet = read(options)
    cells = computed(sheet)
    steps = [
        claimed(options, premises, [claimed(options, statement=[said(name, value)])])
        for premises, name, value in cells
    ] or [claimed(options, premises, conclusion) for premises, conclusion in decided(sheet)]
    if seen.issuperset(steps) and cells:
        return Ended(1, "stuck: no assigned machine has proved the cells of the last turn")
    if seen.issuperset(steps):
        return Ended(0, "recalculated: no cell is left to compute and no check to decide")
    ran = praxis("work", *options.read, *steps)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    return seen.union(steps)


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the spreadsheet: write each cell that a formula "
        "computes from the accepted cells, and each check that the cells decide."
    )
    parser.add_argument("--store", metavar="DIR", help="the folder of the store")
    parser.add_argument("--key", metavar="NAME", help="the key that signs each claim")
    parser.add_argument("--view", metavar="NAME", help="the named view that it reads")
    parser.add_argument(
        "--render",
        metavar="FILE",
        help="the store's render file, which gains the lines of each cell that it reads",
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
            for state in accumulate(repeat(options), turn, initial=frozenset())
            if isinstance(state, Ended)
        )
    except subprocess.CalledProcessError as failed:
        ended = Ended(2, f"strategy.py: praxis {failed.cmd[1]}: {failed.stderr.strip()}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
