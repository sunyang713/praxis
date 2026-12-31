#!/usr/bin/env python3
import argparse
import re
import subprocess
import sys
from functools import reduce
from itertools import accumulate, permutations, repeat
from typing import NamedTuple

PLACING = "{0} sits in seat {1}."

LINE = re.compile(r"(\S+) \[[^\]]*\] (.*)")
NAME = r"([A-Z][a-z]+)"
SEAT = r"([1-9][0-9]*)"
READ = {
    "beside": rf"Seat {SEAT} is beside seat {SEAT}\.",
    "guest": rf"{NAME} is a guest\.",
    "wish": rf"{NAME} is to sit beside {NAME}\.",
    "feud": rf"{NAME} and {NAME} are not to sit side by side\.",
}


class Options(NamedTuple):
    read: tuple
    write: tuple


class Table(NamedTuple):
    guests: tuple
    beside: dict
    wishes: tuple
    feuds: dict


class Step(NamedTuple):
    fact: tuple
    premises: tuple


class Dead(NamedTuple):
    premises: tuple
    said: str


class Going(NamedTuple):
    seats: dict
    refuted: frozenset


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
    return claimed(options, PLACING.format(*fact))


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
        (kind, label, found.groups())
        for label, said in sorted(
            lines, key=lambda line: int(line[0].rpartition("-")[2])
        )
        for kind, form in READ.items()
        for found in [re.fullmatch(form, said)]
        if found is not None
    ]

    def of(kind):
        return [(label, words) for known, label, words in seen if known == kind]

    return Table(
        guests=tuple(name for _, (name,) in of("guest")),
        beside={frozenset(map(int, seats)): label for label, seats in of("beside")},
        wishes=tuple((frozenset(pair), label) for label, pair in of("wish")),
        feuds={frozenset(pair): label for label, pair in of("feud")},
    )


def around(table, seat):
    return sorted(
        other for pair in table.beside if seat in pair for other in pair - {seat}
    )


def forced(table, seats):
    return [
        Step(
            (other, left),
            (
                label,
                ref,
                table.beside[frozenset((seat, taken))],
                table.beside[frozenset((seat, left))],
                seats[taken][1],
            ),
        )
        for seat, (guest, ref) in sorted(seats.items())
        for pair, label in table.wishes
        if guest in pair
        for other in pair - {guest}
        for near in [around(table, seat)]
        if len(near) == 2
        for taken, left in permutations(near)
        if taken in seats
        and seats[taken][0] not in pair
        and (left not in seats or seats[left][0] != other)
    ]


def clash(table, seats, fact):
    guest, seat = fact
    return [
        *(
            Dead((fact, ref), f"{held} sits in seat {at}")
            for at, (held, ref) in sorted(seats.items())
            if (at == seat) != (held == guest)
        ),
        *(
            Dead(
                (
                    table.feuds[frozenset((guest, held))],
                    fact,
                    ref,
                    table.beside[frozenset((seat, at))],
                ),
                f"{guest} and {held} are not to sit side by side, and seat {seat} "
                f"is beside seat {at}, where {held} sits",
            )
            for at in around(table, seat)
            if at in seats
            for held, ref in [seats[at]]
            if frozenset((guest, held)) in table.feuds
        ),
    ][:1]


def followed(table, seats, steps=()):
    for step in forced(table, seats)[:1]:
        for dead in clash(table, seats, step.fact):
            return [((*steps, step), dead)]
        guest, seat = step.fact
        return followed(table, {**seats, seat: (guest, step.fact)}, (*steps, step))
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


def worked(options, claims):
    ran = praxis("work", *options.read, *claims)
    sys.stdout.write(ran.stdout)
    sys.stdout.flush()
    sys.stderr.write(ran.stderr)
    accepted = {label for label, _ in query(options, "accepted")}
    return all(
        label in accepted for claim in claims for label, _ in query(options, claim)
    )


def unproved(said):
    return Ended(
        1, f"stuck: the rules of the table did not prove each claim of this turn: {said}"
    )


def suppose(options, table, going, guest, seated):
    wished = [
        seated[other]
        for pair, _ in table.wishes
        if guest in pair
        for other in pair - {guest}
        if other in seated
    ]
    free = [
        seat
        for seat in sorted({seat for pair in table.beside for seat in pair})
        if seat not in going.seats
        and (guest, seat) not in going.refuted
        and all(seat in around(table, at) for at in wished)
    ]
    for seat in free[:1]:
        fact = (guest, seat)
        ids = {fact: stated(options, fact)}
        ends = [((), dead) for dead in clash(table, going.seats, fact)] or followed(
            table, {**going.seats, seat: (guest, fact)}
        )
        for steps, dead in ends:
            by = {step.fact: step for step in steps}
            rests = under(frozenset(dead.premises), by)
            chain = [step for step in steps if step.fact in rests]
            known, claims = written(options, chain, ids)
            no = denied(options, [known.get(ref, ref) for ref in dead.premises])
            said = (
                f"suppose that {guest} sits in seat {seat}: "
                + "".join(
                    f"a wish then puts {put} in seat {at}, and "
                    for (put, at), _ in chain
                )
                + f"{dead.said}, so the placing is refuted"
            )
            if not worked(options, (*claims, no)):
                return unproved(said)
            print(said, file=sys.stderr, flush=True)
            return going._replace(refuted=going.refuted | {fact})
        print(
            f"suppose that {guest} sits in seat {seat}: nothing refutes it",
            file=sys.stderr,
            flush=True,
        )
        return going._replace(seats={**going.seats, seat: (guest, ids[fact])})
    return Ended(1, f"stuck: every seat that is left for {guest} is refuted")


def turn(going, given):
    options, table = given
    for step in forced(table, going.seats)[:1]:
        guest, seat = step.fact
        said = f"{guest} sits in seat {seat}: a wish forces it"
        for dead in clash(table, going.seats, step.fact):
            return Ended(1, f"stuck: {said}, and {dead.said}")
        known, claims = written(options, (step,), {})
        if not worked(options, claims):
            return unproved(said)
        print(said, file=sys.stderr, flush=True)
        return going._replace(seats={**going.seats, seat: (guest, known[step.fact])})
    seated = {guest: seat for seat, (guest, _) in going.seats.items()}
    for guest in [guest for guest in table.guests if guest not in seated][:1]:
        return suppose(options, table, going, guest, seated)
    return Ended(
        0,
        "seated: "
        + ", ".join(
            f"{guest} in seat {seat}" for seat, (guest, _) in sorted(going.seats.items())
        ),
    )


def main(words):
    parser = argparse.ArgumentParser(
        description="The strategy of the wedding table: suppose a placing and refute it."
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
                repeat((options, read(query(options, "(minus * aside)")))),
                turn,
                initial=Going({}, frozenset()),
            )
            if isinstance(state, Ended)
        )
    except subprocess.CalledProcessError as failed:
        ended = Ended(2, f"strategy.py: praxis {failed.cmd[1]}: {failed.stderr.strip()}")
    print(ended.said, file=sys.stderr)
    return ended.code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
