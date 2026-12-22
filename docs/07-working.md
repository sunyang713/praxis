# Doing the work

Work is one run of a machine on a claim. A machine, a program that proves a claim (exit 0), does not prove it (exit 1), or declines a claim of a form that it does not check (exit 77), runs only when an agent runs it. `praxis work` runs the loop of work: it runs each assigned machine of your named view on each claim that your goals need, and signs each exit with the key of the machine that ran. `praxis work <claim>` runs the assigned machines on one claim, and `praxis sign --key me <claim> 0` states your own judgement of a claim, with no machine. Your goals and your assigned machines are choices that your named view names, a file in the store's folder.

## The loop of work

The goals are the claims that you want accepted. The goals need the least set of claims that contains each goal and, for each statement in the set, every claim that concludes the statement, together with that claim's premises. The work left is the runs that the goals still need: each pair of a claim that the goals need and that is not set aside, and an assigned machine whose key has no `sign` on the claim. `praxis query work-left` lists the claims that still have such a run.

```sh
praxis view goal px-3
praxis query work-left
praxis work
```

```text
px-1 3c1b3f3d: declined, exit 77: the machine does not check a claim of this form
px-2 3c1b3f3d: not proved
px-3 3c1b3f3d: not proved
px-4 3c1b3f3d: proved
```

Each line of `praxis work` names a claim, the first eight digits of the machine's key, and the run's result. A machine's trace, what the machine wrote to its standard error, goes to the standard error of `praxis work`, under a line `trace of` and the run, so `praxis work 2>traces` keeps the result lines on the screen and the traces in the file `traces`. When no run is left, `praxis work` prints `nothing to work`. A named view that assigns no machine has no work left, so in it `praxis work` runs nothing, prints nothing, and exits 0.

```mermaid
sequenceDiagram
  accTitle: The loop of work
  participant A as You, running praxis work
  participant S as The store
  participant M as An assigned machine
  loop until no run is left
    A->>S: read the work left in your view
    S-->>A: a claim and an assigned machine
    A->>M: the claim's context, on standard input
    M-->>A: an exit code, and the trace on standard error
    alt exit 0, exit 1, or exit 77
      A->>S: a sign of the exit, signed with the machine's key
    else a failed run
      Note over A,S: no sign, and no second run of it in this loop
    end
  end
```

The diagram shows the loop of work, drawn by hand as a sequence of messages between you, the store, and the machines. For each run of the work left, the loop proceeds as [SPEC](../SPEC.md#the-loop-of-work) states:

1. It runs the machine on the claim.
2. If the exit is 0, 1, or 77, it writes a `sign` with that exit under the machine's key.
3. If the run failed, it writes nothing.

The loop then reads the view again and continues with the work left. It skips a run that has failed since the loop started, and ends when no other run is left. A claim that is accepted is still worked: a claim that one assigned machine proved still needs a run of each other assigned machine, and so does a derived statement, on which no machine has run. Two assigned machines whose keys you trust and that exit 0 and 1 on one claim leave the claim contested. A second `praxis work` directly after a first runs no machine.

- `praxis work <query>...` runs the loop on the answers of the queries in place of the claims that the goals need, such as `praxis work px-3` for one claim.
- `praxis query needed` lists the claims that the goals need, and `praxis query work-left` lists the claims with a run still owed.
- `praxis view goal --remove px-3` takes a claim out of the goals.

A claim that no assigned machine proved needs a change that the loop of work cannot make: a division into premises, or a different claim. That change is the loop of claiming's.

## The assigned machines

The assigned machines are a set of machines, and `praxis work` runs every one of them on every claim that the goals need. A machine exits 77 on a claim that is not of a form that it checks, and decides so from the claim's context alone, before it asks a model or a person, so a run that ends in 77 costs little. `praxis work` records that exit in a `sign`, a decline, which accepts nothing and contests nothing, so the machine does not run on that claim again.

```sh
praxis view machine ./sum
praxis view assign <the machine's key>
```

`praxis view machine` adds a machine to the named view by its program's file: it copies the file's bytes to the store's folder, in `.praxis/machines/`, in a read-only file named by the program's hash, makes the machine's key, and prints the named view's lines, among them the line `machine <key> <hash>` of the machine. `praxis view assign` adds machines to the assigned machines, each named by its key, and `praxis view assign --remove` takes them out. `praxis work` runs the copy of the program after checking its bytes. Assigning a machine does not trust its key: an exit counts only in a named view that trusts the machine's key, so trust the key of each assigned machine with `praxis view trust`. A machine only checks: it reads the claim and, where it examines the world, the world, and changes neither, so running every assigned machine on a claim adds `sign` actions to the store and changes nothing else.

The log records one `sign` from a key on one claim and refuses a second, and a machine signs with one key, so a machine's first exit on a claim is final. The rule keeps an agent from repeating a run under one key until the machine proves the claim.

## Your own judgement

A person proves a claim by no machine. You state an exit on the claim with your own key, and that `sign` is your judgement. `praxis sign` writes the `sign`, prints the action's id, and runs no machine:

```sh
praxis sign --key me px-1 0
```

| Command | Signed with your key | Your judgement |
|---|---|---|
| `praxis sign --key me px-1 0` | `exit 0` | The claim is true |
| `praxis sign --key me px-1 1` | `exit 1` | The claim is not proved |

`--key me` names your private key, the file `.praxis/keys/me` that `praxis key me` made in the store's folder, and without `--key` the command writes nothing and exits 1. Your judgement counts in a named view that trusts your key, and `praxis view trust "$(praxis key --public me)"` adds your key to a named view. Writing a claim signs exit 0 on it, so a claim that you wrote has your `sign` already, and the store refuses a second `sign` of your key on it.

Your `sign` is final. To say later that a claim is untrue, set the claim aside, as [Corrections](08-revisions.md) describes. To say that a statement c is false, write the statement "not c" and prove it, and write the NOT of c and "not c", which holds by what the two statements say. Each premise of a NOT is a statement, so `praxis claim` refuses a NOT of a claim with premises.

## A lease

A lease is a temporary exclusive right to run one machine on one claim. `praxis work` takes one for each run: it locks the file `.praxis/lease/<claim>-<machine's key>` in the store's folder, and the machine's processes keep the lock until the last of them ends. A second run of the same machine on the same claim in that store waits for the lock, then finds the first run's `sign` under the machine's key and runs nothing. The lock file is outside the log, and acceptance does not depend on one: two agents that run the same program on the same claim write two `sign` actions under two keys, and under one key the store refuses the second.
