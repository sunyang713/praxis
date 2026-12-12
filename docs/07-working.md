# Doing the work

Work is one run of a machine on a claim. A machine, a program that proves a claim (exit 0) or does not (exit 1), runs only when an agent runs it, and you run it with `praxis work`. `praxis work` runs each machine on the claims that are ready for it. You prove a claim yourself through the machine that asks you. [Revisions](08-revisions.md) covers the work that a change starts and what the change made worse.

## The loop of work

SPEC says "An agent that works runs a loop of its own". Run that loop with `praxis work`, which records each run's exit in a `sign` action that Praxis signs with your key:

```sh
praxis work
```

```text
px-1 7778955c: proved
px-2 7778955c: not proved
```

Each line names a claim, the first eight digits of the machine's hash, and the run's result. A machine's trace, what the machine wrote to its standard error, goes to the standard error of `praxis work`, under a line `trace of` and the run, so `praxis work 2>traces` keeps the result lines on the screen and the traces in the file `traces`. `praxis work` runs the machines that you trust in one named view, a name for a set of machines and keys that you trust. It makes one pass and stops when no assignment is ready. When it runs no machine, it prints `nothing to work`.

```mermaid
sequenceDiagram
  accTitle: One pass of praxis work
  participant A as You, running praxis work
  participant S as The store
  participant M as A machine that you trust
  loop until no assignment is ready
    A->>S: read the ready assignments in your view
    S-->>A: a claim and its machine
    A->>S: take the lease on the claim and the machine
    A->>M: the claim's context, on standard input
    M-->>A: an exit code, and the trace on standard error
    alt exit 0 or exit 1
      A->>S: a sign of the exit, signed with your key
    else any other exit
      Note over A,S: no sign, and the assignment stays unsigned
    end
  end
```

The diagram shows one pass of `praxis work`, drawn by hand as a sequence of messages between you, the store, and a machine. You read the ready assignments, take the lease, give the machine the claim's context, and sign an exit of 0 or 1 under your key, and the pass reads the store again before each run, so a machine runs in the same pass on a claim that an earlier run made ready.

- `praxis work` runs each trusted machine on each ready claim assigned to it.
- `praxis work '<query>'` runs the machines on the ready claims among the query's claims, such as `praxis work '"px-3"'` for one claim.
- `praxis query ready` lists the claims that `praxis work` would run machines on: each is current, has every premise accepted, and has an assignment with no `sign`.
- `praxis query unsigned` lists every claim with an assignment that has no `sign`.

An assignment is a claim and a machine, and asks that the machine run on the claim. Every `sign` is under an assignment, because an assignment is the one way a run is asked for: a run wanted once is an assignment like any other. Three events create unsigned assignments for `praxis work`:

- A new assignment: its claim, unsigned for its machine.
- A revision of a claim: the revision, unsigned for each machine assigned to the claim that it revises. Propagation, a strategy that an agent runs outside the core, writes the propagated revision of each claim that names the revised claim, with the revision in its place, and a `revise` in which the propagated revision revises that claim, so each propagated revision is unsigned for each machine assigned to the claim it revises. The programs [`propagate-claim` and `propagate-revise`](21-command-line.md#propagate-claim-and-propagate-revise) run that strategy.
- A commit, in a repository with [git's hook](12-git.md): the new commit's claim, which is a revision of the earlier commit's claim, and the propagated revision of each claim about the code, which names the new commit.

The log records one `sign` from a key for one machine on one claim and refuses a second, so the first exit that you sign for a machine on a claim is final. To correct a machine that proves wrongly, [revise it](05-machines.md#a-changed-machine).

## Proving a claim yourself

SPEC says "A claim that a person is to prove is assigned to that person's machine, and the person sees it among their unsigned assignments." Your machine, the machine that asks you, is built into `praxis`, and its bytes contain the id of your key. Your machine runs on a claim only through an assignment, which you or a model's session writes:

- In `praxis tui`, press `A` on a claim to assign your machine to it, and the TUI asks you at once.
- A model's session assigns your machine by the hash that its replies name, as [Claude Code and Codex](11-agents.md) describes.

Then run `praxis work` in a terminal, and your machine asks you about each such claim that is ready:

```text
Praxis asks the person whose key is 4287a675… whether this claim is true:

The fleet has 100 nodes

yes or no?
```

| Answer | The machine exits | Signed with your key |
|---|---|---|
| `yes` or `y` | 0, and proves the claim | `exit 0` |
| `no` or `n` | 1, and does not prove the claim | `exit 1` |
| Anything else | 2 | Nothing, and your machine asks about the claim again at the next `praxis work` |

Your `sign` is final. To say later that a claim is untrue, write its revision, or write the claim's NOT, the claim whose only premise is the claim and which has no conclusion, prove the NOT through your machine, and write a `revise` in which the NOT revises the claim. [Giving up a claim](19-giving-up-a-claim.md) gives each way.
