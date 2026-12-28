#!/usr/bin/env python3
import argparse
import operator
import re
import subprocess
import sys
from functools import reduce
from itertools import accumulate, combinations, islice, pairwise, repeat
from typing import NamedTuple

LINE = re.compile(r"(px-(\d+)) \[[^\]]*\] (.*)")
STEP = re.compile(r"\{(.*)\}(?: ⇒ (\S+)|, no conclusion)")
TOKEN = re.compile(r';[^\n]*|"(?:[^"]|"")*"|[()]|[^\s()";]+')
WHOLE = re.compile(r"[0-9]+")
MONTH = re.compile(r"[+-]?[0-9]+")
SIGNED = "(image (converse accept) (image accept *))"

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

TRUTH = {"true": True, "false": False}

COMPARED = {
    "=": operator.eq,
    "<": operator.lt,
    "<=": operator.le,
    ">": operator.gt,
    ">=": operator.ge,
}


def euclid(left, right):
    return left // right if right > 0 else -(left // -right)


def remainder(left, right):
    return left - right * euclid(left, right)


ARITHMETIC = {
    "+": operator.add,
    "-": operator.sub,
    "*": operator.mul,
    "div": euclid,
    "mod": remainder,
}


class Options(NamedTuple):
    read: tuple
    write: tuple


class Cell(NamedTuple):
    function: str
    arguments: tuple


class Declared(NamedTuple):
    kind: str
    name: str
    sorts: tuple
    text: str


class Defined(NamedTuple):
    cell: Cell
    reads: frozenset
    value: object


class Known(NamedTuple):
    number: int
    label: str
    declared: tuple
    asserted: tuple
    role: tuple


class Step(NamedTuple):
    label: str
    premises: frozenset
    conclusion: object


class Sheet(NamedTuple):
    known: tuple
    steps: tuple
    accepted: frozenset
    aside: frozenset
    cells: dict
    values: dict
    bases: dict
    held: dict


class Wrote(NamedTuple):
    claims: tuple
    said: str


class Going(NamedTuple):
    seen: frozenset
    texts: dict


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


def labels(options, name):
    return frozenset(label for label, _, _ in query(options, name))


def stated(options, label):
    return praxis("context", *options.read, label).stdout.split("\n", 1)[1]


def claimed(options, *words):
    return praxis("claim", *options.read, *options.write, *words).stdout.strip()


def premised(premises):
    return [word for premise in premises for word in ("--premise", premise)]


def terms(text):
    def one(stack, token):
        if token == "(":
            return (*stack, ())
        if token == ")":
            return (*stack[:-2], (*stack[-2], stack[-1])) if stack[1:] else stack
        return (*stack[:-1], (*stack[-1], token))

    return reduce(
        one, (token for token in TOKEN.findall(text) if token[0] != ";"), ((),)
    )[0]


def shown(term):
    return term if isinstance(term, str) else f"({' '.join(map(shown, term))})"


def declaration(form):
    match form:
        case ("declare-sort", str() as name, str()):
            return [Declared("sort", name, (), shown(form))]
        case ("declare-const", str() as name, sort):
            return [Declared("function", name, (sort,), shown(form))]
        case ("declare-fun", str() as name, (), sort):
            return [
                Declared(
                    "function", name, (sort,), f"(declare-const {name} {shown(sort)})"
                )
            ]
        case ("declare-fun", str() as name, tuple() as domain, sort):
            return [Declared("function", name, (*domain, sort), shown(form))]
    return []


def parsed(text):
    forms = terms(text)
    declared = tuple(found for form in forms for found in declaration(form))
    asserted = tuple(
        form[1] for form in forms if form[:1] == ("assert",) and len(form) == 2
    )
    if asserted and len(declared) + len(asserted) == len(forms):
        return [(declared, asserted)]
    return []


def counts(declared):
    return {
        one.name: len(one.sorts) - 1
        for one in declared
        if one.kind == "function" and one.sorts[1:]
    }


def termed(term, arity):
    match term:
        case (str() as function, *arguments) if arity.get(function) == len(
            arguments
        ) and all(isinstance(argument, str) for argument in arguments):
            return [Cell(function, tuple(arguments))]
    return []


def amount(term):
    match term:
        case str() if WHOLE.fullmatch(term):
            return [int(term)]
        case ("-", str() as digits) if WHOLE.fullmatch(digits):
            return [-int(digits)]
    return []


def mentioned(term, arity):
    cells = termed(term, arity)
    if cells or isinstance(term, str):
        return frozenset(cells)
    return frozenset(cell for part in term for cell in mentioned(part, arity))


def defined(part, arity):
    match part:
        case ("=", left, right) if not amount(right):
            return [
                Defined(cell, mentioned(right, arity), right)
                for cell in termed(left, arity)
            ]
    return []


def role(asserted, arity):
    match asserted:
        case (("=", left, right),) if termed(left, arity) and amount(right):
            return ("cell", *termed(left, arity), *amount(right))
        case (("and", *parts),) if parts and all(
            defined(part, arity) for part in parts
        ):
            return (
                "rule",
                tuple(found for part in parts for found in defined(part, arity)),
            )
    reads = frozenset(cell for body in asserted for cell in mentioned(body, arity))
    return ("check", reads) if reads else ("other",)


def read(lines, texts, accepted, signed, aside):
    ordered = sorted(lines, key=lambda line: int(line[1]))
    steps = tuple(
        Step(label, frozenset(step[1].split(", ")), step[2])
        for label, _, said in ordered
        for step in [STEP.fullmatch(said)]
        if step is not None
    )
    known = tuple(
        Known(int(number), label, declared, asserted, role(asserted, counts(declared)))
        for label, number, _ in ordered
        if label in texts
        for declared, asserted in parsed(texts[label])
    )
    cells = {one.label: one.role[1] for one in known if one.role[0] == "cell"}

    def based(bases, label):
        derived = [
            frozenset(
                leaf
                for premise in step.premises
                if premise in bases
                for leaf in bases[premise]
            )
            for step in steps
            if step.conclusion == label
            and step.label in accepted
            and label not in signed
        ][:1]
        return {**bases, label: [*derived, frozenset({label})][0]}

    def holding(held, label):
        return {**held, cells[label]: (*held.get(cells[label], ()), label)}

    return Sheet(
        known=known,
        steps=steps,
        accepted=accepted,
        aside=aside,
        cells=cells,
        values={one.label: one.role[2] for one in known if one.role[0] == "cell"},
        bases=reduce(based, cells, {}),
        held=reduce(holding, (label for label in cells if label in accepted), {}),
    )


def choices(reads, sheet):
    def one(partials, cell):
        return [
            (
                (*chosen, label),
                {**inputs, **{sheet.cells[leaf]: leaf for leaf in sheet.bases[label]}},
            )
            for chosen, inputs in partials
            for label in sheet.held.get(cell, ())
            if all(
                inputs.get(sheet.cells[leaf], leaf) == leaf
                for leaf in sheet.bases[label]
            )
        ]

    return [chosen for chosen, _ in reduce(one, sorted(reads), [((), {})])]


def written(sheet, offered, conclusions, refuting=frozenset()):
    return any(
        step.conclusion in conclusions and step.premises <= offered
        if step.conclusion is not None
        else bool(step.premises & refuting) and step.premises <= offered | refuting
        for step in sheet.steps
    )


def month(cell):
    last = cell.arguments[-1]
    return int(last) if MONTH.fullmatch(last) else sys.maxsize


def computing(sheet):
    definitions = sorted(
        (
            ((month(found.cell), rule.number, index), rule, found)
            for rule in sheet.known
            if rule.role[0] == "rule" and rule.label in sheet.accepted
            for index, found in enumerate(rule.role[1])
        ),
        key=operator.itemgetter(0),
    )
    return [
        *islice(
            (
                (rule, found, choice)
                for _, rule, found in definitions
                for choice in choices(found.reads, sheet)
                if not written(
                    sheet,
                    frozenset((rule.label, *choice)),
                    frozenset(
                        label
                        for label, cell in sheet.cells.items()
                        if cell == found.cell
                    ),
                )
            ),
            1,
        )
    ]


def deciding(sheet):
    return [
        *islice(
            (
                (check, choice)
                for check in sheet.known
                if check.role[0] == "check" and check.label not in sheet.aside
                for choice in choices(check.role[1], sheet)
                if not written(
                    sheet,
                    frozenset(choice),
                    frozenset({check.label}),
                    frozenset({check.label}),
                )
            ),
            1,
        )
    ]


def valued(term, arity, values):
    cells = termed(term, arity)
    if cells:
        return [values[cell] for cell in cells if cell in values]
    if isinstance(term, str):
        return [TRUTH[term]] if term in TRUTH else amount(term)
    parts = [valued(part, arity, values) for part in term[1:]]
    known = [value for part in parts for value in part]
    whole = len(known) == len(parts)
    match term[:1], known:
        case ("and",), _ if whole or False in known:
            return [False not in known]
        case ("or",), _ if whole or True in known:
            return [True in known]
        case ("=>",), _ if parts and (parts[-1] == [True] or [False] in parts[:-1]):
            return [True]
        case ("=>",), [_, *_] if whole:
            return [False]
        case ("ite",), _ if len(parts) == 3 and parts[0]:
            return parts[1] if parts[0][0] else parts[2]
        case ("not",), [value] if whole:
            return [not value]
        case ("-",), [value] if whole:
            return [-value]
        case ("abs",), [value] if whole:
            return [abs(value)]
        case ("div" | "mod",), [_, *rest] if whole and 0 in rest:
            return []
        case ("+" | "-" | "*" | "div" | "mod" as name,), [_, *_] if whole:
            return [reduce(ARITHMETIC[name], known)]
        case ("=" | "<" | "<=" | ">" | ">=" as name,), [_, _, *_] if whole:
            return [all(COMPARED[name](left, right) for left, right in pairwise(known))]
        case ("distinct",), [_, _, *_] if whole:
            return [all(left != right for left, right in combinations(known, 2))]
    return []


def needed(chosen, decides):
    def one(kept, label):
        fewer = tuple(other for other in kept if other != label)
        return fewer if decides(fewer) else kept

    return reduce(one, reversed(chosen), tuple(chosen))


def figures(sheet, chosen):
    return {sheet.cells[label]: sheet.values[label] for label in chosen}


def term(cell):
    return f"({cell.function} {' '.join(cell.arguments)})"


def monthly(argument):
    if WHOLE.fullmatch(argument) and 1 <= int(argument) <= 12:
        return MONTHS[int(argument) - 1]
    return f"month {argument}"


def english(cell, value):
    match cell:
        case Cell("earned", (line, at)):
            return f"In {monthly(at)}, the budget earns {value:,} from {line}."
        case Cell("spent", (line, at)):
            return f"In {monthly(at)}, the budget spends {value:,} on {line}."
        case Cell("cash", ("0",)):
            return f"At the start of January, the budget holds {value:,} in cash."
        case Cell("cash", (at,)) if value < 0:
            return f"At the end of {monthly(at)}, the budget is {-value:,} short of cash."
        case Cell("cash", (at,)):
            return f"At the end of {monthly(at)}, the budget holds {value:,} in cash."
        case Cell("rate", (at,)):
            return f"In {monthly(at)}, the rate is {value:,} percent."
        case Cell("total", (line,)):
            return f"The total of {line} over all the months of the budget is {value:,}."
    return f"{term(cell)} is {value:,}."


def text(cell, value, declared):
    named = {cell.function, *cell.arguments}
    sorts = {
        sort
        for one in declared
        if one.kind == "function" and one.name in named
        for sort in one.sorts
        if isinstance(sort, str)
    }
    kept = [
        one.text
        for one in declared
        if one.name in (sorts if one.kind == "sort" else named)
    ]
    return "\n".join(
        (
            f"; {english(cell, value)}",
            "\n".join(kept),
            f"(assert (= {term(cell)} {f'(- {-value})' if value < 0 else value}))",
        )
    )


def computed(options, sheet, rule, found, choice):
    arity = counts(rule.declared)

    def gives(value):
        return lambda kept: valued(found.value, arity, figures(sheet, kept)) == [value]

    for value in valued(found.value, arity, figures(sheet, choice)):
        used = needed(choice, gives(value))
        cell = claimed(options, text(found.cell, value, rule.declared))
        step = claimed(
            options, *premised((rule.label, *used)), "--conclusion", cell
        )
        return Wrote(
            (step,),
            f"{term(found.cell)} is {value:,}, from {len(used) + 1} of "
            f"{len(choice) + 1} statements",
        )
    return Ended(
        2,
        f"strategy.py: the formula {rule.label} gives {term(found.cell)} no value "
        "that this script computes from the chosen cells",
    )


def decided(options, sheet, check, choice):
    arity = counts(check.declared)

    def gives(truth):
        return lambda kept: valued(
            ("and", *check.asserted), arity, figures(sheet, kept)
        ) == [truth]

    for truth in valued(("and", *check.asserted), arity, figures(sheet, choice)):
        used = needed(choice, gives(truth))
        if truth:
            step = claimed(options, *premised(used), "--conclusion", check.label)
            return Wrote(
                (step,),
                f"the check {check.label} holds by {len(used)} of {len(choice)} cells",
            )
        step = claimed(options, *premised(choice), "--conclusion", check.label)
        no = claimed(options, *premised((*used, check.label)))
        return Wrote(
            (step, no),
            f"the check {check.label} fails: {len(used)} of its {len(choice)} cells "
            "cannot hold with it",
        )
    return Ended(
        2,
        f"strategy.py: the check {check.label} has no truth that this script "
        "computes from the chosen cells",
    )


def worked(options, going, texts, end):
    if isinstance(end, Ended):
        return end
    if going.seen.issuperset(end.claims):
        return Ended(
            1,
            "stuck: an earlier turn wrote each claim of this turn, and no assigned "
            f"machine has proved it: {end.said}",
        )
    print(end.said, file=sys.stderr, flush=True)
    ran = praxis("work", *options.read, *end.claims)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    return Going(going.seen.union(end.claims), texts)


def turn(going, options):
    lines = query(options, "*")
    texts = {
        **going.texts,
        **{
            label: stated(options, label)
            for label, _, said in lines
            if label not in going.texts and STEP.fullmatch(said) is None
        },
    }
    sheet = read(
        lines,
        texts,
        labels(options, "accepted"),
        labels(options, SIGNED),
        labels(options, "aside"),
    )
    for task in computing(sheet):
        return worked(options, going, texts, computed(options, sheet, *task))
    for task in deciding(sheet):
        return worked(options, going, texts, decided(options, sheet, *task))
    return Ended(
        0,
        "recalculated: each formula and each check that the accepted cells allow "
        "is computed",
    )


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the spreadsheet: compute each cell that a "
        "formula defines, and decide each check, from the accepted cells."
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
