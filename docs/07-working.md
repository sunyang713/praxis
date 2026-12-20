# Doing the work

Work is one run of a machine on a claim. A machine, a program that proves a claim (exit 0) or does not (exit 1), runs only when an agent runs it. `praxis work` runs the loop of work: it runs the machines of your machine order on the claims that your goals need and that are not accepted, and signs each exit. `praxis run` runs one machine on one claim, and is how you prove a claim yourself. Your goals and your machine order are choices that your named view names, a file outside the store.

## The loop of work

The goals are the claims that you want accepted. The goals need the least set of claims that contains each goal and, for each statement in the set, every claim that concludes the statement, together with that claim's premises. The work left is the claims that the goals need and that are neither accepted nor set aside.

```sh
praxis view goal px-3
praxis query work-left
praxis work
```

```text
px-4 3c1b3f3d: proved
px-2 3c1b3f3d: not proved
px-1: no machine of the order checks a claim of this form
```

Each line of `praxis work` names a claim, the first eight digits of the machine's hash, and the run's result. A machine's trace, what the machine wrote to its standard error, goes to the standard error of `praxis work`, under a line `trace of` and the run, so `praxis work 2>traces` keeps the result lines on the screen and the traces in the file `traces`. When it runs no machine, `praxis work` prints `nothing to work`.

```mermaid
sequenceDiagram
  accTitle: The loop of work
  participant A as You, running praxis work
  participant S as The store
  participant M as The machines of your machine order
  loop until no other claim is left
    A->>S: read the work left in your view
    S-->>A: a claim
    loop each machine of the order, until an exit other than 77
      A->>M: the claim's context, on standard input
      M-->>A: an exit code, and the trace on standard error
    end
    alt exit 0 or exit 1
      A->>S: a sign of the exit, signed with your key
    else a failed run, or 77 from every machine
      Note over A,S: no sign
    end
  end
```

The diagram shows the loop of work, drawn by hand as a sequence of messages between you, the store, and the machines. For each claim of the work left, the loop proceeds as [SPEC](../SPEC.md#the-loop-of-work) states:

1. It runs the machines of the machine order on the claim, in order, until one exits with a code other than 77. That machine is the claim's machine for this loop.
2. If the exit is 0 or 1, it writes a `sign` with that exit.
3. If the run failed, it writes nothing.

The loop then reads the view again, so a statement that a run made derived leaves the work left at once. It skips three kinds of claim: a claim that every machine answers with 77, a claim whose run has failed since the loop started, and a claim on which its machine already has a `sign` that counts or that your own key signed. A failed run does not pass the claim to the next machine, because a less exact machine would then answer in place of a more exact one.

- `praxis work '<query>'` runs the loop on the work left among the query's claims, such as `praxis work '"px-3"'` for one claim.
- `praxis query needed` lists the claims that the goals need, and `praxis query work-left` lists the work left.
- `praxis view goal --remove px-3` takes a claim out of the goals.

A claim that its machine did not prove needs a change that the loop of work cannot make: a division into premises, or a different claim. That change is the loop of claiming's.

## The machine order

The machine order is a sequence of machines, the most exact first. A machine exits 77 on a claim that is not of a form that it checks, and it decides so from the claim's context alone, before it asks a model or a person, so trying the machines in order costs little.

```sh
praxis view order ./sum $PREFIX/libexec/praxis/entails
```

`praxis view order` sets the order of the named view and keeps each machine's bytes under `~/.local/share/praxis/machines/`, by hash, where `praxis work` finds them. A named view with no order uses the installed machines `solver`, `git-entails`, and `entails`. An exit of a machine counts only in a named view that trusts the machine, so trust each machine of the order with `praxis view trust`. A machine that makes a claim so is never in the machine order: it runs only when you name both the machine and the claim, with `praxis run`.

The log records one `sign` from a key for one machine on one claim and refuses a second, so the first exit that you sign for a machine on a claim is final. The rule keeps an agent from repeating a run until the machine proves the claim.

## Proving a claim yourself

Your machine, the machine that asks you, is built into `praxis`, and its bytes contain the id of your key. Run it on a claim with `praxis run` and no machine named, in a terminal:

```sh
praxis run px-1
```

```text
Praxis asks the person whose key is 4287a675… whether this claim is true:

The fleet has 100 nodes

yes or no?
```

| Answer | The machine exits | Signed with your key |
|---|---|---|
| `yes` or `y` | 0, and proves the claim | `exit 0` |
| `no` or `n` | 1, and does not prove the claim | `exit 1` |
| Anything else | 2 | Nothing, and `praxis run px-1` asks again |

`praxis run px-1 <machine>` runs any other machine on the claim, named by its file or by its hash. To be asked by the loop of work, put your own machine in your machine order.

Your `sign` is final. To say later that a claim is untrue, set the claim aside, as [Corrections](08-revisions.md) describes. To say that a statement c is false, write the statement "not c" and prove it, and write the NOT of c and "not c", which holds by what the two statements say. Each premise of a NOT is a statement, so `praxis claim` refuses a NOT of a claim with premises.

## A lease

A lease is a temporary exclusive right to run one machine on one claim. `praxis work` and `praxis run` take one for each run: they lock the file `.praxis/lease/<claim>-<machine>` in the store's folder, and the machine's processes keep the lock until the last of them ends. A second run of the same machine on the same claim in that store waits for the lock, then finds the first run's `sign` under your key and runs nothing. The lock file is outside the log, and acceptance does not depend on one: two agents that run the same machine on the same claim write two `sign` actions under two keys, and under one key the store refuses the second. A lock holds on one computer, so a machine that changes the world, such as one that deploys, carries its own guard where several computers run it.
