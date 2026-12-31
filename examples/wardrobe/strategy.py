#!/usr/bin/env python3
import argparse
import re
import runpy
import subprocess
import sys
from functools import reduce
from itertools import accumulate, combinations, repeat
from pathlib import Path
from typing import NamedTuple

RULES = runpy.run_path(
    str(Path(__file__).resolve().parent / "machines" / "rules-of-the-wardrobe")
)
READ = RULES["read"]
WHEN = RULES["when"]
WARM = RULES["WARM"]
LINE = re.compile(r"(px-\d+) \[[^\]]*\] (.*)")
STATEMENTS = "(minus * (image (converse premise) *))"
IS = "On {0} the wearer's {1} is {2}."
ISNT = "On {0} the wearer's {1} is not {2}."
IF = "If on {0} the wearer's {1} is {2}, the wearer's {3} is not {4}."
BOUNDS = (
    (
        "cold",
        "wind",
        "On {0} the top and the legwear have a warmth of at least {1} together.",
        min,
    ),
    (
        "warm",
        "sun",
        "On {0} the top and the legwear have a warmth of at most {1} together.",
        max,
    ),
)
LIMITS = (
    ("least", "too cold", lambda total, limit: total < limit),
    ("most", "too warm", lambda total, limit: total > limit),
)
VERDICTS = (
    ("least", "On {0} the wearer is warm enough.", lambda total, limit: total >= limit),
    ("most", "On {0} the wearer is not too warm.", lambda total, limit: total <= limit),
)


class Options(NamedTuple):
    read: tuple
    write: tuple


class Known(NamedTuple):
    of: dict
    texts: dict


class Step(NamedTuple):
    premises: tuple
    conclusion: str
    said: str


class Ended(NamedTuple):
    code: int
    said: str


def praxis(*words):
    return subprocess.run(
        ["praxis", *words], capture_output=True, encoding="utf-8", check=True
    )


def query(options, text):
    return [
        line.groups()
        for line in map(
            LINE.fullmatch, praxis("query", *options.read, text).stdout.splitlines()
        )
        if line is not None
    ]


def claimed(options, *words):
    return praxis("claim", *options.read, *options.write, *words).stdout.strip()


def known(lines):
    seen = [(kind, values, said) for _, said in lines for kind, values in READ(said)]
    return Known(
        of={
            kind: [(values, said) for form, values, said in seen if form == kind]
            for kind, _, _ in seen
        },
        texts={said: label for label, said in lines},
    )


def held(facts, kind, *head):
    return [
        (values, said)
        for values, said in facts.of.get(kind, [])
        if values[: len(head)] == head
    ]


def sole(facts, kind, *head):
    found = held(facts, kind, *head)
    return found[:1] if len({values for values, _ in found}) == 1 else []


def direct(facts, day, slot, name):
    goal = ISNT.format(day, slot, name)
    warm = slot in WARM
    return [
        *(
            Step((wash, laundry), goal, "it is in the wash until the laundry")
            for _, wash in held(facts, "wash", name)
            for (evening,), laundry in held(facts, "laundry")
            if WHEN(day) <= WHEN(evening)
        ),
        *(
            Step((rule, event, grade), goal, f"its formality is {level}")
            for (_, formal, sport), rule in held(facts, "dressed", day)
            for kind, needed in (("formal", formal), ("sport", sport))
            if kind == "formal" or slot != "legwear"
            for _, event in held(facts, kind, day)
            for (_, level), grade in held(facts, "formality", name)
            if level != needed
        ),
        *(
            Step((rule, wet, leak), goal, "water gets into it")
            for (_, depth), rule in held(facts, "dryfeet", day)
            if slot == "footwear"
            for _, leak in held(facts, "leaky", name)
            for wet in (
                *(
                    rain
                    for (_, amount), rain in sole(facts, "rain", day)
                    if amount >= depth
                ),
                *(walk for _, walk in held(facts, "outdoors", day)),
            )
        ),
        *(
            Step(
                (rule, piece, theirs, mine), goal, f"{colour} does not go with {tone}"
            )
            for (first, second), rule in held(facts, "clash")
            for (_, colour), mine in held(facts, "colour", name)
            for (_, place, garment), piece in held(facts, "is", day)
            if place != slot
            for (_, tone), theirs in held(facts, "colour", garment)
            if {colour, tone} == {first, second} and colour != tone
        ),
        *(
            Step(
                (rule, laundry, piece),
                goal,
                f"it is worn on {once}, and no laundry is between",
            )
            for (first, second), rule in held(facts, "twice")
            if warm and day in (first, second) and first != second
            for (evening,), laundry in held(facts, "laundry")
            if not min(WHEN(first), WHEN(second))
            <= WHEN(evening)
            < max(WHEN(first), WHEN(second))
            for once in [second if day == first else first]
            for _, piece in held(facts, "is", once, slot, name)
        ),
        *(
            Step((rule, piece), goal, f"it is worn on {once}, the day beside")
            for (first, second), rule in held(facts, "rest")
            if slot == "footwear" and day in (first, second) and first != second
            for once in [second if day == first else first]
            for _, piece in held(facts, "is", once, slot, name)
        ),
        *(
            Step((bound, heat), goal, "it is too warm alone")
            for (_, room), bound in sole(facts, "most", day)
            if warm
            for (_, mine), heat in held(facts, "warmth", name)
            if mine > room
        ),
        *(
            Step((bound, piece, theirs, heat), goal, f"it is {fault} with {garment}")
            for kind, fault, broken in LIMITS
            for (_, limit), bound in sole(facts, kind, day)
            for place in WARM
            if warm and place != slot
            for (_, _, garment), piece in held(facts, "is", day, place)
            for (_, other), theirs in held(facts, "warmth", garment)
            for (_, mine), heat in held(facts, "warmth", name)
            if broken(mine + other, limit)
        ),
    ]


def disputes(facts):
    return [
        Step((one, other), "", "two readings of one quantity differ")
        for kind in ("temp", "rain", "wind", "sun")
        for (values, one), (others, other) in combinations(facts.of.get(kind, []), 2)
        if values[:-1] == others[:-1] and values[-1] != others[-1]
    ]


def bounds(facts):
    return [
        Step(
            (rule, first, second, sky),
            form.format(day, (given if value >= mark else usual) - edge(a, b)),
            "the day's temperatures give a bound",
        )
        for kind, reading, form, edge in BOUNDS
        for (day, early, late, usual, given, mark), rule in facts.of.get(kind, [])
        for (_, _, a), first in sole(facts, "temp", early, day)
        for (_, _, b), second in sole(facts, "temp", late, day)
        for (_, value), sky in sole(facts, reading, day)
    ]


def wishes(facts, refuted):
    return [
        Step((wish, rule), IS.format(day, slot, garment), "the day's rule grants a wish")
        for (day, garment, slot), wish in facts.of.get("wish", [])
        for _, rule in held(facts, "granted", day)
        if IS.format(day, slot, garment) not in refuted
    ]


def clashes(facts):
    return [
        step
        for (day, slot, name), _ in facts.of.get("is", [])
        for step in direct(facts, day, slot, name)[:1]
    ]


def opened(facts):
    return [
        (
            day,
            slot,
            [
                name
                for name in names
                if ISNT.format(day, slot, name) not in facts.texts
            ],
            names,
            among,
        )
        for (day, slot, names), among in facts.of.get("among", [])
        if not held(facts, "is", day, slot)
    ]


def lefts(facts):
    return [
        Step(
            (among, *(ISNT.format(day, slot, name) for name in names if name != only)),
            IS.format(day, slot, only),
            "the denials leave one garment",
        )
        for day, slot, rest, names, among in opened(facts)
        if len(rest) == 1
        for only in rest
    ]


def denials(facts):
    return [
        step
        for day, slot, rest, _, _ in opened(facts)
        for name in rest
        for step in direct(facts, day, slot, name)[:1]
    ]


def barred(facts, day, name, other):
    return [
        (bound, mine, theirs)
        for kind, _, broken in LIMITS
        for (_, limit), bound in sole(facts, kind, day)
        for (_, a), mine in held(facts, "warmth", name)
        for (_, b), theirs in held(facts, "warmth", other)
        if broken(a + b, limit)
    ][:1]


def pairs(facts):
    slots = opened(facts)
    return [
        step
        for day, slot, rest, _, _ in slots
        if slot in WARM
        for on, place, others, names, among in slots
        if on == day and place in WARM and place != slot and others
        for name in rest
        for bars in [
            [(other, why) for other in others for why in barred(facts, day, name, other)]
        ]
        if len(bars) == len(others)
        for step in (
            *(
                Step(
                    why,
                    IF.format(day, slot, name, place, other),
                    "two garments do not go together",
                )
                for other, why in bars
            ),
            Step(
                (
                    among,
                    *(
                        ISNT.format(day, place, other)
                        for other in names
                        if other not in others
                    ),
                    *(IF.format(day, slot, name, place, other) for other in others),
                ),
                ISNT.format(day, slot, name),
                f"it leaves no {place}",
            ),
        )
    ]


def checks(facts):
    return [
        Step((bound, top, legs, one, other), form.format(day), "the day's verdict")
        for kind, form, kept in VERDICTS
        for (day, _), _ in facts.of.get(kind, [])
        for (_, limit), bound in sole(facts, kind, day)
        for (_, _, upper), top in held(facts, "is", day, "top")
        for (_, _, lower), legs in held(facts, "is", day, "legwear")
        for (_, a), one in held(facts, "warmth", upper)
        for (_, b), other in held(facts, "warmth", lower)
        if kept(a + b, limit)
    ]


def found(facts, refuted):
    return [
        step
        for step in (
            *bounds(facts),
            *wishes(facts, refuted),
            *clashes(facts),
            *lefts(facts),
            *denials(facts),
            *pairs(facts),
            *checks(facts),
        )
        if step.conclusion not in facts.texts
    ][:1]


def joined(options, facts, step):
    one, other = (facts.texts[said] for said in step.premises)
    return praxis(
        "query",
        *options.read,
        f"(intersect (image (converse premise) {one}) (image (converse premise) {other}))",
    ).stdout.strip()


def wrote(options, seen, texts, stated, step):
    key = (step.premises, step.conclusion)
    if key in seen:
        return Ended(
            1,
            f"stuck: {step.conclusion}: an earlier turn wrote the claim, and the rules "
            "of the wardrobe have not proved it",
        )
    concluded = [
        stated.get(said) or claimed(options, said) for said in [step.conclusion] if said
    ]
    claim = claimed(
        options,
        *(
            word
            for said in dict.fromkeys(step.premises)
            for word in ("--premise", texts[said])
        ),
        *(word for label in concluded for word in ("--conclusion", label)),
    )
    print(
        f"{step.conclusion or ' and '.join(step.premises)}: {step.said}",
        file=sys.stderr,
        flush=True,
    )
    ran = praxis("work", *options.read, claim)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    return seen | {key}


def turn(seen, options):
    plain = known(query(options, "accepted"))
    stated = {said: label for label, said in query(options, STATEMENTS)}
    faced = [
        (piece, ISNT.format(*values))
        for values, piece in plain.of.get("is", [])
        if ISNT.format(*values) in plain.texts
    ]
    refuted = [piece for piece, _ in faced]
    aside = reduce(
        lambda joined, label: f"(union {joined} {label})",
        [plain.texts[piece] for piece in refuted],
        "(minus * *)",
    )
    facts = (
        known(query(options, f"(accepted (minus * {aside}))")) if refuted else plain
    )
    for step in [
        step
        for step in (
            *(Step(pair, "", "a garment is and is not worn") for pair in faced),
            *disputes(plain),
        )
        if not joined(options, plain, step)
    ][:1]:
        return wrote(options, seen, plain.texts, stated, step)
    for step in found(facts, refuted):
        return wrote(options, seen, facts.texts, stated, step)
    return Ended(
        0,
        "dressed: "
        + "; ".join(
            f"{day}, the {slot}: {name}" for (day, slot, name), _ in facts.of.get("is", [])
        ),
    )


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the wardrobe: deny a garment by one rule, and "
        "conclude the one garment that the denials of a place leave."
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
