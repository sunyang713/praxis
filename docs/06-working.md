# Doing the work

Work is one run of a machine on a claim. A machine, a program that proves a claim (exit 0) or does not (exit 1), runs only when an agent runs it, and `praxis work` is how you run it. `praxis work` runs each machine on the claims that are ready for it. You prove a claim yourself through the machine that asks you. After a change, `praxis diff` lists what the change made worse.

## The loop of work

SPEC says "An agent that works runs a loop of its own". Run that loop with `praxis work`, which records each run's exit in a `sign` action that your key signs:

```sh
praxis work
```

```text
px-1 7778955c: proved
px-2 7778955c: not proved
```

Each line names a claim, the first eight digits of the machine's hash, and the run's result. `praxis work` runs the machines of one tag, a named set of the machines and the keys you trust. It makes one pass and stops when no assignment is ready. When it runs no machine, it prints `nothing to work`.

| Command | Does |
|---|---|
| `praxis work` | Runs each trusted machine on each ready claim assigned to it |
| `praxis work '<query>'` | Runs the machines on the ready claims among the query's claims, such as `praxis work '"px-3"'` for one claim |
| `praxis query ready` | Lists the claims that `praxis work` would take: each is current, has every premise accepted, and has an assignment with no `sign` |
| `praxis query unsigned` | Lists every claim with an assignment that has no `sign` |

An assignment is a claim and a machine, and asks that the machine run on the claim. Three events leave claims for `praxis work`:

| Event | Leaves |
|---|---|
| A new assignment | The claim, unsigned |
| A revision of a claim | The revision, and each claim built again with it, unsigned for each machine that was assigned to the claim it came from |
| A commit, in a repository with [git's hook](08-git.md) | The new commit's claim, which is a revision of the earlier commit's, and each claim about the code, built again |

The log takes one `sign` from a key for one machine on one claim and refuses a second, so the first exit that your key signs for a machine on a claim stands. To correct a machine that proves wrongly, [revise it](05-machines.md#a-changed-machine).

## Proving a claim yourself

SPEC says "A claim that a person is to prove is assigned to that person's machine, and the person sees it among their unsigned assignments." Your machine, the machine that asks you, is built into `praxis` and carries the id of your key. Your machine gets a claim through an assignment, which you or a model's session writes:

| Where | How |
|---|---|
| `praxis tui` | Press `A` on a claim to assign your machine to it, and the TUI asks you at once |
| A model's session | The session assigns your machine by the hash that its replies name, as [Claude Code and Codex](09-agents.md) describes |

Then run `praxis work` in a terminal, and your machine asks you about each such claim that is ready:

```text
Praxis asks the person whose key is 4287a675… whether this claim holds:

The fleet has 100 nodes

yes or no?
```

| Answer | The machine exits | Signed with your key |
|---|---|---|
| `yes` or `y` | 0, and proves the claim | `exit 0` |
| `no` or `n` | 1, and does not prove the claim | `exit 1` |
| Anything else | 2 | Nothing, and your machine asks about the claim again at the next `praxis work` |

Your `sign` stands. To say later that a claim is untrue, write its revision, or write the claim's NOT, a claim whose one premise is the claim and which has no conclusion, and prove the NOT through your machine.

## What a change made worse

SPEC's diff is "the claims that one reconciliation reads worse than another: claims no longer accepted, and claims newly in a contradiction." `praxis diff` prints each such claim with its reason, its cause, and its provenance, and exits 1 when it prints any. Give it the last action before the change, and it compares the store at that action with the store now:

```sh
praxis diff <action>
```

```text
Capacity is 100,000
  no longer follows
  cause: The fleet has 10 nodes
  provenance: The fleet has 100 nodes (accepted by 09049738) · px-3 (accepted by 09049738)
```

The provenance lists each claim under the one printed, down to the claims with an accept, a `sign` of exit 0 that counts in the tag, and names the machine of each accept. A claim with premises appears as its number in the store. When nothing is made worse, `praxis diff` prints `nothing made worse` and exits 0. [The command line](04-command-line.md#reading) lists the forms of `praxis diff`, and [the fleet sample](10-fleet.md) shows one from start to end.
