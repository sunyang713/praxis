#!/usr/bin/env python3
import argparse
import re
import subprocess
import sys
from itertools import accumulate, combinations, repeat
from typing import NamedTuple

LINE = re.compile(r"(\S+) \[([^\]]*)\] (.*)")
STEP = re.compile(r"\{([^}]*)\} ⇒ (\S+)")
NOT = re.compile(r"\{([^}]*)\}, no conclusion")
DENIAL = "It is not the case that "
CONDITIONAL = re.compile(r"If (.+), then (.+)\.")
EITHER = re.compile(r"Either (.+)\.")
MEASURE = re.compile(r"(.+) was (at least |at most |less than |)(0|[1-9][0-9]*)( .+|)\.")
UNMET = {
    "at least ": lambda read, bound: read < bound,
    "at most ": lambda read, bound: read > bound,
    "less than ": lambda read, bound: read >= bound,
}


class Options(NamedTuple):
    read: tuple
    write: tuple


class Seen(NamedTuple):
    labels: dict
    accepted: frozenset
    proved: dict


class Want(NamedTuple):
    rule: str
    premises: tuple
    conclusion: tuple


class Ended(NamedTuple):
    code: int
    said: str


def praxis(*words):
    return subprocess.run(
        ["praxis", *words], capture_output=True, encoding="utf-8", check=True
    )


def clause(sentence):
    return sentence[:1].lower() + sentence[1:-1]


def whole(words):
    return words[:1].upper() + words[1:] + "."


def denial(sentence):
    return DENIAL + clause(sentence) + "."


def denies(one, other):
    return one == denial(other) or other == denial(one)


def conditional(sentence):
    found = CONDITIONAL.fullmatch(sentence)
    if found is None or sentence.count(", then ") != 1:
        return []
    return [tuple(map(whole, found.groups()))]


def alternatives(sentence):
    found = EITHER.fullmatch(sentence)
    parts = [] if found is None else found.group(1).split(", or ")
    return [[whole(part) for part in parts]] if len(parts) > 1 else []


def either(sentences):
    if len(sentences) == 1:
        return sentences[0]
    return "Either " + ", or ".join(map(clause, sentences)) + "."


def measure(sentence):
    found = MEASURE.fullmatch(sentence)
    if found is None or sentence.startswith((DENIAL, "If ", "Either ")):
        return []
    what, bound, count, unit = found.groups()
    return [(what, unit, bound, int(count))]


def shape(body):
    step, no = STEP.fullmatch(body), NOT.fullmatch(body)
    if step is not None:
        return [(step.group(1).split(", "), [step.group(2)])]
    if no is not None:
        return [(no.group(1).split(", "), [])]
    return []


def read(options):
    lines = [
        (label, states.split(", ")[0] == "accepted", body, shape(body))
        for label, states, body in (
            found.groups()
            for found in map(
                LINE.fullmatch,
                praxis("query", *options.read, "*").stdout.splitlines(),
            )
            if found is not None
        )
    ]
    said = {label: body for label, _, body, shaped in lines if not shaped}
    return Seen(
        labels={body: label for label, body in said.items()},
        accepted=frozenset(body for _, held, body, shaped in lines if held and not shaped),
        proved={
            (
                frozenset(said[premise] for premise in premises),
                tuple(said[end] for end in ends),
            ): held
            for _, held, _, shaped in lines
            for premises, ends in shaped
        },
    )


def causes(seen, held):
    lists = sorted(
        (listed for sentence in held for listed in alternatives(sentence)),
        key=len,
        reverse=True,
    )
    return list(dict.fromkeys(cause for listed in lists for cause in listed))


def wanted(seen):
    held = [sentence for sentence in seen.labels if sentence in seen.accepted]
    supposed = causes(seen, held)
    linked = [
        (given, then, sentence)
        for sentence in held
        for given, then in conditional(sentence)
    ]
    predicted = [link for link in linked if link[0] in supposed]
    chains = [
        Want("the chain rule", (first, second), (chain,))
        for given, middle, first in predicted
        for again, last, second in linked
        if again == middle and last != given
        for chain in [f"If {clause(given)}, then {clause(last)}."]
        if chain not in seen.accepted
    ]
    compared = [
        Want("comparison", (reading,), (denial(then),))
        for _, then, _ in predicted
        for what, unit, bound, limit in measure(then)
        if bound in UNMET
        for reading in held
        for same, again, kind, count in measure(reading)
        if kind == "" and same == what and again == unit and UNMET[bound](count, limit)
    ]
    refuted = [
        Want("modus tollens", (sentence, denier), (denial(given),))
        for given, then, sentence in predicted
        for denier in held
        if denies(denier, then)
    ]
    contrary = [
        Want("two sentences that deny each other", (cause, denial(cause)), ())
        for cause in supposed
        if denial(cause) in seen.accepted
    ]
    narrowest = sorted(
        (
            (sentence, listed)
            for sentence in held
            for listed in alternatives(sentence)
        ),
        key=lambda pair: len(pair[1]),
    )[:1]
    eliminated = [
        Want(
            "elimination",
            (sentence, denial(gone)),
            (either(listed[:at] + listed[at + 1 :]),),
        )
        for sentence, listed in narrowest
        for at, gone in [
            (at, gone)
            for at, gone in enumerate(listed)
            if denial(gone) in seen.accepted
        ][:1]
    ]
    twice = [
        Want("two readings", (one, other), ())
        for one, other in combinations(held, 2)
        for what, unit, kind, count in measure(one)
        for same, again, bound, second in measure(other)
        if kind == "" and bound == "" and what == same and unit == again and count != second
    ]
    return [
        want
        for want in dict.fromkeys(
            chains + compared + refuted + contrary + eliminated + twice
        )
        if (frozenset(want.premises), want.conclusion) not in seen.proved
    ]


def told(want):
    quoted = " and ".join(f'"{premise}"' for premise in want.premises)
    if want.conclusion:
        return f'{want.rule}: {quoted} give "{want.conclusion[0]}"'
    return f"{want.rule}: {quoted} cannot both be true"


def verdict(seen):
    held = [sentence for sentence in seen.labels if sentence in seen.accepted]
    supposed = causes(seen, held)
    concluded = [cause for cause in supposed if cause in seen.accepted]
    stand = [cause for cause in supposed if denial(cause) not in seen.accepted]
    if concluded:
        return "concluded: " + " ".join(concluded)
    return f"{len(stand)} of {len(supposed)} hypotheses stand: " + " ".join(stand)


def turn(before, options):
    seen = read(options)
    for want in before:
        if not seen.proved.get((frozenset(want.premises), want.conclusion), False):
            return Ended(
                1,
                "stuck: the rules of inference did not prove a claim of this turn: "
                + told(want),
            )
    wants = wanted(seen)
    if not wants:
        return Ended(0, verdict(seen))
    missing = [
        sentence
        for sentence in dict.fromkeys(
            sentence for want in wants for sentence in (*want.premises, *want.conclusion)
        )
        if sentence not in seen.labels
    ]
    refs = {
        **seen.labels,
        **{
            sentence: praxis(
                "claim", *options.read, *options.write, sentence
            ).stdout.strip()
            for sentence in missing
        },
    }
    claims = [
        praxis(
            "claim",
            *options.read,
            *options.write,
            *(word for premise in want.premises for word in ("--premise", refs[premise])),
            *(word for end in want.conclusion for word in ("--conclusion", refs[end])),
        ).stdout.strip()
        for want in wants
    ]
    ran = praxis("work", *options.read, *claims)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    print("\n".join(map(told, wants)), file=sys.stderr, flush=True)
    return tuple(wants)


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the competing hypotheses: from the accepted "
        "sentences, write each step that is one use of one rule of inference."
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
            for state in accumulate(repeat(options), turn, initial=())
            if isinstance(state, Ended)
        )
    except subprocess.CalledProcessError as failed:
        ended = Ended(2, f"strategy.py: praxis {failed.cmd[1]}: {failed.stderr.strip()}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
