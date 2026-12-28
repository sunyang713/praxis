#!/usr/bin/env python3
import argparse
import operator
import re
import subprocess
import sys
from functools import reduce
from itertools import accumulate, combinations, repeat
from typing import NamedTuple

LINE = re.compile(r"(px-(\d+)) \[[^\]]*\] (.*)")
STEP = re.compile(r"\{(.*)\}(?: ⇒ (\S+)|, no conclusion)")
TOKEN = re.compile(r';[^\n]*|"(?:[^"]|"")*"|[()]|[^\s()";]+')

COMPARED = {
    "=": operator.eq,
    "distinct": operator.ne,
    "<": operator.lt,
    "<=": operator.le,
    ">": operator.gt,
    ">=": operator.ge,
}


class Options(NamedTuple):
    read: tuple
    write: tuple


class Fact(NamedTuple):
    label: str
    number: str
    place: str
    holds: tuple


class Item(NamedTuple):
    label: str
    quantity: str
    value: str


class Case(NamedTuple):
    hypotheses: dict
    denials: dict
    facts: tuple
    items: tuple
    rules: tuple
    steps: tuple


class Wanted(NamedTuple):
    premises: tuple
    conclusion: tuple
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


def stated(options, label):
    return praxis("context", *options.read, label).stdout.split("\n", 1)[1]


def claimed(options, want):
    return praxis(
        "claim",
        *options.read,
        *options.write,
        *(word for premise in want.premises for word in ("--premise", premise)),
        *(word for concluded in want.conclusion for word in ("--conclusion", concluded)),
    ).stdout.strip()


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


def within(term):
    if isinstance(term, tuple):
        return [term, *(inner for part in term for inner in within(part))]
    return [term]


def rank(number):
    return (int(number) if str(number).isdigit() else sys.maxsize, str(number))


def whole(token):
    return [int(token)] if str(token).isdigit() else []


def shaped(term, head, size):
    return isinstance(term, tuple) and len(term) == size and term[0] == head


def kind(body):
    if shaped(body, "=", 3):
        _, left, right = body
        if shaped(left, "cause", 2) and right == "true":
            return ("hypothesis", left[1])
        if shaped(left, "cause", 2) and right == "false":
            return ("denial", left[1])
        if shaped(left, "entails", 3):
            return ("fact", left[1], left[2], right)
        if shaped(left, "observed", 2):
            return ("item", left[1], right)
    if "cause" in within(body):
        return ("rule",)
    return ("other",)


def read(lines, texts):
    known = [
        (kind(form[1]), label, form[1])
        for _, label in sorted((int(number), label) for label, number, _ in lines)
        if label in texts
        for form in terms(texts[label])
        if form[:1] == ("assert",) and len(form) == 2
    ]

    def of(name):
        return [(label, *found[1:]) for found, label, _ in known if found[0] == name]

    def numbered(name):
        return {
            number: label
            for label, number in sorted(of(name), key=lambda pair: rank(pair[1]))
        }

    return Case(
        hypotheses=numbered("hypothesis"),
        denials=numbered("denial"),
        facts=tuple(
            sorted(
                (Fact(*fact) for fact in of("fact")), key=lambda fact: rank(fact.place)
            )
        ),
        items=tuple(Item(*item) for item in of("item")),
        rules=tuple((label, body) for found, label, body in known if found == ("rule",)),
        steps=tuple(
            (frozenset(step[1].split(", ")), step[2])
            for _, _, said in lines
            for step in [STEP.fullmatch(said)]
            if step is not None
        ),
    )


def fails(item, fact):
    holds = fact.holds
    if (
        isinstance(holds, tuple)
        and len(holds) == 3
        and shaped(holds[1], "observed", 2)
        and holds[0] in COMPARED
        and holds[1][1] == item.quantity
    ):
        return any(
            not COMPARED[holds[0]](value, limit)
            for value in whole(item.value)
            for limit in whole(holds[2])
        )
    return False


def wanted(case):
    def written(conclusion, *premises):
        return any(
            done == conclusion and held.issuperset(premises)
            for held, done in case.steps
        )

    every = {("cause", number) for number in case.hypotheses}
    one = [
        label
        for label, body in case.rules
        if any(
            part[:1] == ("or",) and set(part[1:]) == every
            for part in within(body)
            if isinstance(part, tuple)
        )
    ][:1]
    denied = set(case.denials.values())
    eliminations = [
        Wanted(
            (
                *(case.denials[other] for other in case.hypotheses if other != number),
                rule,
            ),
            (label,),
            f"{label}: hypothesis {number} stands where every other one is refuted",
        )
        for rule in one
        for number, label in case.hypotheses.items()
        if not written(label)
        and all(other in case.denials for other in case.hypotheses if other != number)
    ]
    none = [
        Wanted(
            (*case.denials.values(), rule),
            (),
            "no hypothesis stands where every one is refuted",
        )
        for rule in one
        if case.denials.keys() == case.hypotheses.keys()
        and not any(done is None and held & denied for held, done in case.steps)
    ]
    refutations = [
        Wanted(
            (item.label, fact.label, rule),
            (denial,),
            f"{item.label} against hypothesis {number}",
        )
        for item in case.items
        for number, denial in case.denials.items()
        if not written(denial, item.label)
        for fact, rule in [
            (fact, label)
            for fact in case.facts
            if fact.number == number and fails(item, fact)
            for label, body in case.rules
            if ("=>", ("cause", number), ("entails", number, fact.place)) in within(body)
        ][:1]
    ]
    conflicts = [
        Wanted(
            (first.label, second.label),
            (),
            f"{first.label} against {second.label}",
        )
        for first, second in combinations(case.items, 2)
        if first.quantity == second.quantity
        and any(a != b for a in whole(first.value) for b in whole(second.value))
        and not written(None, first.label, second.label)
    ]
    return [*eliminations, *none, *refutations, *conflicts]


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
    case = read(lines, texts)
    if not case.hypotheses:
        return Ended(
            1,
            "stuck: no statement asserts that a hypothesis is the cause, "
            "as (= (cause 1) true)",
        )
    wants = wanted(case)
    if not wants:
        return Ended(0, "every pair of evidence and hypothesis is decided")
    claims = tuple(claimed(options, want) for want in wants)
    said = "\n".join(f"wrote {want.said}" for want in wants)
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
    return Going(going.seen.union(claims), texts)


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the competing hypotheses: write each refutation "
        "and each elimination that the forms of the statements give."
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
