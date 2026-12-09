---
name: work
description: Run the machines on the claims assigned to them in a Praxis store, so that claims are proved or not proved. Use when claims wait for a machine, after writing claims and assignments, when the person asks to check or prove what the store holds, or when a reply names a `praxis trust` command.
---

# The loop of work

An assignment asks that a machine run on a claim. Writing a claim and its assignment proves nothing: the machine runs only when an agent runs it, and `praxis work` is how. Each run's exit is signed with the person's key, exit 0 when the machine proved the claim and exit 1 when it did not, and a tag counts the sign when it trusts both the machine and the key.

## Trusting the machines

A tag runs and counts only the machines it trusts, and a new tag trusts the person's key and the person's own machine alone. The machines an install holds are files in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. In a shell:

```sh
praxis trust <libexec/praxis>/entails <libexec/praxis>/solver <libexec/praxis>/oracle
```

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, by asking a model about the statements alone |
| `solver` | the same claims, by translating the statements into logic for the solver `z3` |
| `oracle` | a claim with no premises, by asking a model whether it holds |
| `git-entails` | a claim with premises one of which is a commit, by reading that commit's files |
| `what-if` | every claim it runs on; only the tag `what-if` trusts it |

The tag `what-if` is for suppositions, and the person's own tag never trusts the what-if machine.

## Running

```sh
praxis work                      # the person's own tag
praxis work --tag what-if        # under the supposition
praxis work '(match "deploy")'   # only the claims a query selects
```

`praxis work` runs each trusted machine on each current claim assigned to it that has no sign from it and has every premise accepted. It prints one line per run, proved, not proved, or no sign, with the machine's trace, and it reads the store again after each run, so a claim that a run makes ready is run in the same pass. A claim whose premises are not all accepted waits; it runs once they are.

The person's own machine asks the person, at the terminal `praxis work` runs in. A session has no terminal, so its run of that machine prints no sign, and the person proves those claims by running `praxis work` in a terminal of their own. Tell the person which claims wait for them.

## After the work

Read what changed with `praxis diff <the store's last action before the work>`, or with the skill `read`. Report the claims proved, the claims not proved with their traces, and the claims that wait for the person.
