# Doing the work

Work is one run of a machine on a claim, and Praxis starts none: a machine runs on a claim when someone starts a worker. A worker runs machines on the claims that are ready, a person proves claims through the machine that asks them, and a diff shows what a change made worse.

## A worker

SPEC's worker is "a process that reads the unsigned assignments, does their work, signs their exits, and holds its leases". `praxis work` is that worker, and it signs with your key:

```sh
praxis work
```

```text
px-1 7778955c: proved
px-2 7778955c: not proved
```

Each line is a claim, the first eight digits of the machine's hash, and what the run gave. The worker runs only machines that the tag trusts, makes one pass, and stops when no assignment is ready; with none ready it prints `nothing to work`.

| Command | Does |
|---|---|
| `praxis work` | Works every ready claim |
| `praxis work '<query>'` | Works the ready claims among the query's claims, such as `praxis work '"px-3"'` for one claim |
| `praxis query ready` | Lists the claims a worker would take: unsigned, current, and every premise accepted |
| `praxis query unsigned` | Lists every claim with an assignment that has no `sign` |

Three events leave claims for a worker:

| Event | Leaves |
|---|---|
| A new assignment | The claim, unsigned |
| A revision of a claim | The revision, and each claim built again with it, unsigned for each machine that was assigned to the claim it came from |
| A commit, in a repository with [git's hook](08-git.md) | The new commit's claim, which is a revision of the earlier commit's, and each claim about the code, built again |

One key signs one exit of one machine on one claim, and the log refuses a second, so a worker never signs twice for one machine on one claim. A machine that is wrong is [revised](05-machines.md#a-changed-machine).

## Proving a claim yourself

SPEC says "A claim that a person is to prove is assigned to that person's machine, and the person sees it among their unsigned assignments." Your machine is part of `praxis`, and it carries the id of your key. It is assigned in one of two ways:

| Where | How |
|---|---|
| `praxis tui` | `A` on a claim assigns your machine to it and asks you at once |
| A model's session | The session assigns your machine by the hash that its replies name, as [Claude Code and Codex](09-agents.md) describes |

`praxis work` in a terminal then asks you about each such claim that is ready:

```text
Praxis asks the holder of the key 4287a675… whether this claim holds:

The fleet has 100 nodes

yes or no?
```

| Answer | The machine exits | Signed with your key |
|---|---|---|
| `yes` or `y` | 0, and proves the claim | `exit 0` |
| `no` or `n` | 1, and does not prove the claim | `exit 1` |
| Anything else | 2 | Nothing, and the claim is asked again at the next `praxis work` |

Your `sign` stands. To say later that a claim is untrue, write its revision, or write the NOT whose one premise is the claim and prove that.

## What a change made worse

SPEC's diff is "the claims that one reconciliation reads worse than another: claims no longer accepted, and claims newly in a contradiction." `praxis diff` prints each such claim with its reason, its cause, and its provenance, and exits 1 when it prints any:

```sh
praxis diff <action>
```

```text
Capacity is 100,000
  no longer follows
  cause: The fleet has 10 nodes
  provenance: The fleet has 100 nodes (accepted by 09049738) · px-3 (accepted by 09049738)
```

The provenance is each claim under the one printed, down to the claims with an accept, with the machine of each accept; a claim with premises is printed as its number in the store. With nothing made worse `praxis diff` prints `nothing made worse` and exits 0. [The command line](04-command-line.md#reading) lists the forms of `praxis diff`, and [the fleet sample](10-fleet.md) runs one from start to end.
