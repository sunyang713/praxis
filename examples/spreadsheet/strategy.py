#!/usr/bin/env python3
import argparse
import operator
import re
import subprocess
import sys
from functools import reduce
from itertools import accumulate, combinations, islice, repeat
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


def shaped(term, head, size):
    return isinstance(term, tuple) and len(term) == size and term[0] == head


def declaration(form):
    if shaped(form, "declare-sort", 3) and all(
        isinstance(part, str) for part in form[1:]
    ):
        return [Declared("sort", form[1], (), shown(form))]
    if shaped(form, "declare-const", 3) and isinstance(form[1], str):
        return [Declared("function", form[1], (form[2],), shown(form))]
    if shaped(form, "declare-fun", 4) and isinstance(form[1], str):
        _, name, domain, sort = form
        if domain == ():
            return [
                Declared(
                    "function", name, (sort,), f"(declare-const {name} {shown(sort)})"
                )
            ]
        if isinstance(domain, tuple):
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
    if (
        isinstance(term, tuple)
        and term[:1]
        and isinstance(term[0], str)
        and arity.get(term[0]) == len(term) - 1
        and all(isinstance(argument, str) for argument in term[1:])
    ):
        return [Cell(term[0], tuple(term[1:]))]
    return []


def amount(term):
    if isinstance(term, str):
        return [int(term)] if WHOLE.fullmatch(term) else []
    if shaped(term, "-", 2) and isinstance(term[1], str) and WHOLE.fullmatch(term[1]):
        return [-int(term[1])]
    return []


def mentioned(term, arity):
    cells = termed(term, arity)
    if cells or isinstance(term, str):
        return frozenset(cells)
    return frozenset(cell for part in term for cell in mentioned(part, arity))


def defined(part, arity):
    if shaped(part, "=", 3) and not amount(part[2]):
        return [
            Defined(cell, mentioned(part[2], arity), part[2])
            for cell in termed(part[1], arity)
        ]
    return []


def role(asserted, arity):
    for body in asserted if len(asserted) == 1 else ():
        if shaped(body, "=", 3) and termed(body[1], arity) and amount(body[2]):
            return ("cell", *termed(body[1], arity), *amount(body[2]))
        if (
            isinstance(body, tuple)
            and body[:1] == ("and",)
            and body[1:]
            and all(defined(part, arity) for part in body[1:])
        ):
            return (
                "rule",
                tuple(found for part in body[1:] for found in defined(part, arity)),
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
    if not term:
        return []
    name = term[0]
    if name == "and" and (whole or False in known):
        return [False not in known]
    if name == "or" and (whole or True in known):
        return [True in known]
    if name == "=>" and parts and (parts[-1] == [True] or [False] in parts[:-1]):
        return [True]
    if name == "=>" and known and whole:
        return [False]
    if name == "ite" and len(parts) == 3 and parts[0]:
        return parts[1] if parts[0][0] else parts[2]
    if name == "not" and len(known) == 1 and whole:
        return [not known[0]]
    if name == "-" and len(known) == 1 and whole:
        return [-known[0]]
    if name == "abs" and len(known) == 1 and whole:
        return [abs(known[0])]
    if name in ("div", "mod") and known and whole and 0 in known[1:]:
        return []
    if name in ARITHMETIC and known and whole:
        return [reduce(ARITHMETIC[name], known)]
    if name in COMPARED and known[1:] and whole:
        return [all(map(COMPARED[name], known, known[1:]))]
    if name == "distinct" and known[1:] and whole:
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
    function, arguments = cell
    if len(arguments) == 2:
        line, at = arguments
        if function == "earned":
            return f"In {monthly(at)}, the budget earns {value:,} from {line}."
        if function == "spent":
            return f"In {monthly(at)}, the budget spends {value:,} on {line}."
    if len(arguments) == 1:
        (only,) = arguments
        if function == "cash" and only == "0":
            return f"At the start of January, the budget holds {value:,} in cash."
        if function == "cash" and value < 0:
            return (
                f"At the end of {monthly(only)}, the budget is {-value:,} short of cash."
            )
        if function == "cash":
            return f"At the end of {monthly(only)}, the budget holds {value:,} in cash."
        if function == "rate":
            return f"In {monthly(only)}, the rate is {value:,} percent."
        if function == "total":
            return (
                f"The total of {only} over all the months of the budget is {value:,}."
            )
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
