# Doing the work

Work is one run of a machine on a claim. A machine, a program that proves a claim (exit 0) or does not prove it (any other exit code), runs only when an agent runs it. `praxis work` runs the loop of work: it runs each assigned machine of your named view on each claim that your goals need and that the machine's query selects, and signs each exit with the key of the machine that ran. `praxis work <claim>` runs the assigned machines on one claim, and `praxis sign --key me <claim> 0` states your own judgement of a claim, with no machine. Your goals and your assigned machines are choices that your named view names, a file in the store's folder.

## The loop of work

The goals are the claims that you want accepted. The goals need the least set of claims that contains each goal, that contains, for each statement in the set, every claim that concludes the statement, together with that claim's premises, and that contains every NOT whose premises are all in the set. The goals need such a NOT whichever key wrote it, and whether or not a key that you trust has a `sign` on it: each assigned machine whose query selects the NOT runs on it, and your trust decides whether a `sign` of exit 0 on the NOT counts. The work left is the runs that the goals still need: each pair of an assigned machine and a claim that the goals need, that the machine's query selects, and that is not set aside, where the machine's key has no `sign` on the claim. `praxis query work-left` lists the claims that still have such a run.

```sh
praxis view goal px-3
praxis query work-left
praxis work
```

```text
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
    alt the machine exits
      A->>S: a sign of exit 0 for the code 0 and of exit 1 for any other code
    else a signal or the time limit ends the run
      Note over A,S: no sign, and no second run of it in this loop
    end
  end
```

The diagram shows the loop of work, drawn by hand as a sequence of messages between you, the store, and the machines. For each run of the work left, the loop proceeds as [SPEC](../SPEC.md#the-loop-of-work) states:

1. It runs the machine on the claim.
2. If the machine exits, it writes a `sign` under the machine's key: of exit 0 when the exit code is 0, and of exit 1 when it is any other code.
3. If a signal or the time limit ended the run, the run failed, and it writes nothing. The time limit of each run is 90 minutes, or the count of seconds that `praxis work --limit` gives.

The loop then reads the view again and continues with the work left. It skips a run that has failed since the loop started, and ends when no other run is left. A claim that is accepted is still worked: a claim that one assigned machine proved still needs a run of each other assigned machine whose query selects it, and so does a derived statement, on which no machine has run. Two assigned machines whose keys you trust and that exit 0 and 1 on one claim leave the claim contested. A second `praxis work` directly after a first runs no machine.

- `praxis work <query>...` runs the loop on the answers of the queries in place of the claims that the goals need, each machine within its own query, such as `praxis work px-3` for one claim.
- `praxis query needed` lists the claims that the goals need, and `praxis query work-left` lists the claims with a run still owed.
- `praxis view goal --remove px-3` takes a claim out of the goals.

A claim that no assigned machine proved needs a change that the loop of work cannot make: a division into premises, or a different claim. That change is the loop of claiming's.

## The assigned machines

The assigned machines are a set of machines, each with a query, and `praxis work` runs each of them on every claim that the goals need and that its query selects. Assign a machine the claims of a form that it checks, such as the claims with premises. A machine that runs on a claim of another form does not prove the claim, and `praxis work` records its exit in a `sign` of exit 1, which contests the claim where another machine proves it.

```sh
praxis view machine ./sum
praxis view assign <the machine's key> '(match " + ")'
```

`praxis view machine` adds a machine to the named view by its program's file: it copies the file's bytes to the store's folder, in `.praxis/machines/`, in a read-only file named by the program's hash, makes the machine's key, and prints the named view's lines, among them the line `machine <key> <hash>` of the machine. `praxis view assign` takes a machine's key and a query and writes the line `assign <key> <query>`: the machine is assigned the claims that the query selects, here the claims whose text contains ` + `, and the query `*` selects every claim. A second `praxis view assign` for the key replaces its query, and `praxis view assign --remove` takes keys and no query, and takes those machines out. `praxis work` runs the copy of the program after checking its bytes. Assigning a machine does not trust its key: an exit counts only in a named view that trusts the machine's key, so trust the key of each assigned machine with `praxis view trust`. A machine only checks: it reads the claim and, where it examines the world, the world, and changes neither, so running every assigned machine on a claim adds `sign` actions to the store and changes nothing else.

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

`--key me` names your private key, the file `.praxis/keys/me` that `praxis key me` made in the store's folder, and without `--key` the command writes nothing and exits 1. Your judgement counts in a named view that trusts your key, and `praxis view trust me` adds your key to a named view. Writing a claim signs exit 0 on it, so a claim that you wrote has your `sign` already, and the store refuses a second `sign` of your key on it.

Your `sign` is final. To say later that a claim is untrue, set the claim aside, as [Corrections](08-revisions.md) describes. To say that a statement c is false, write the statement "not c" and prove it, and write the NOT of c and "not c", which holds by what the two statements say. Each premise of a NOT is a statement, so `praxis claim` refuses a NOT of a claim with premises.

## A lease

A lease is a temporary exclusive right to run one machine on one claim. `praxis work` takes one for each run: it locks the file `.praxis/lease/<claim>-<machine's key>` in the store's folder, and the machine's processes keep the lock until the last of them ends. A second run of the same machine on the same claim in that store waits for the lock, then finds the first run's `sign` under the machine's key and runs nothing. The lock file is outside the log, and acceptance does not depend on one: two agents that run the same program on the same claim write two `sign` actions under two keys, and under one key the store refuses the second.
