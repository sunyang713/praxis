#!/usr/bin/env -S uv run --no-project --with z3-solver==5.4.1.0
import argparse
import re
import subprocess
import sys
from itertools import combinations
from typing import NamedTuple

import z3

CLAIM = re.compile(r"(px-\d+) \[")


class Options(NamedTuple):
    read: tuple
    write: tuple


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


def using(options, symbol):
    return labels(options, f'(image (converse uses) "{symbol}")')


def asserted(options, label):
    text = praxis("context", *options.read, label).stdout.split("\n", 1)[1]
    return z3.And(*z3.parse_smt2_string(text))


def core(said, premises, conclusion=()):
    solver = z3.Solver()
    solver.set("smt.core.minimize", True)
    solver.add([z3.Implies(z3.Bool(label), said[label]) for label in premises])
    solver.add([z3.Not(said[label]) for label in conclusion])
    if solver.check([z3.Bool(label) for label in premises]) == z3.unsat:
        return [literal.decl().name() for literal in solver.unsat_core()]
    return []


def wanted(options):
    hypotheses = labels(options, '(image (converse cause) "true")')
    denials = labels(options, '(image (converse cause) "false")')
    rules = [
        label
        for label in dict.fromkeys(using(options, "cause") + using(options, "entails"))
        if label not in hypotheses + denials
    ]
    items = [label for label in using(options, "observed") if label not in rules]
    said = {
        label: asserted(options, label)
        for label in hypotheses + denials + rules + items
    }
    eliminations = [
        (
            core(
                said,
                rules + [other for other in denials if not core(said, [hypothesis, other])],
                [hypothesis],
            ),
            [hypothesis],
        )
        for hypothesis in hypotheses
    ]
    none = [(core(said, rules + denials), [])]
    refutations = [
        (found, [denial])
        for item in items
        for denial in denials
        for found in [core(said, rules + [item], [denial])]
        if item in found
    ]
    conflicts = [(core(said, list(pair)), []) for pair in combinations(items, 2)]
    return [
        (premises, conclusion)
        for premises, conclusion in eliminations + none + refutations + conflicts
        if premises
    ]


def worked(options):
    claims = [
        praxis(
            "claim",
            *options.read,
            *options.write,
            *(word for premise in premises for word in ("--premise", premise)),
            *(word for concluded in conclusion for word in ("--conclusion", concluded)),
        ).stdout.strip()
        for premises, conclusion in wanted(options)
    ]
    ran = praxis("work", *options.read, *claims)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    return f"z3 found {len(claims)} claims, and each is written and worked"


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the competing hypotheses: write each refutation, "
        "each elimination, and each NOT that z3 finds in the statements."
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
        ended = Ended(0, worked(options))
    except subprocess.CalledProcessError as failed:
        ended = Ended(2, f"strategy.py: praxis {failed.cmd[1]}: {failed.stderr.strip()}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
