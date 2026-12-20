---
name: praxis-what-if
description: Read, in a Praxis store, what would be derived if a claim were accepted, or what would be lost if a claim were set aside, while the person's own named view reads the store as before. Use when the person asks what would be derived from a hypothesis, a proposal, a document, or a change, or whether one of those would contradict the claims in the store.
---

# A what-if

The what-if machine proves every claim it runs on and reads nothing. Run it on a claim, and a named view that trusts the what-if machine reads that claim as accepted: what the claim implies is derived, and every contradiction that the claim leads to appears in that named view. The person's own named view does not trust the what-if machine and reads the claim as before.

The what-if machine is the file `libexec/praxis/what-if` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints; `<what-if>` stands for its path. Run each command of this skill in a shell.

`praxis work --view what-if` runs the assigned machines of the named view `what-if`, and runs nothing where the named view assigns none. Before the first `praxis work --view what-if`, assign it `git-entails` and `entails`, as the skill `praxis-work` does: `praxis view assign --view what-if <git-entails> <entails>`, where `<git-entails>` and `<entails>` stand for the paths of the files of those names beside the what-if machine. A machine already assigned stays assigned once.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- `praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where you need a machine's reasons. State the reasons in a sentence of your own.

## A what-if on a claim

1. If the claim is not in the store, write it: `praxis claim "<statement>"`.
2. Run the what-if machine on the claim: `praxis work <claim> -- <what-if>`. The command signs the exit with the person's key, and the `sign` counts only in a named view that trusts the what-if machine.
3. If the named view `what-if` does not trust the what-if machine and each machine that the person's own named view trusts, ask the person with the Praxis tool `trust`, which changes the named view only when the person accepts: `trust {view: "what-if", trust: ["<what-if>", <each machine of the person's named view>]}`.
4. Write the claims that state what the claim would imply or conflict with, as the skill `praxis-write` describes them, make them goals of the named view `what-if` with `praxis view goal --view what-if <claim>...`, and run the work there: `praxis work --view what-if 2>>/tmp/praxis-traces`.
5. Read what the what-if makes worse: `praxis diff --with what-if`. Each claim newly in a contradiction is printed with the NOT, its cause, and its provenance down to the claim that the what-if machine proved.

## A what-if on a correction

A correction is a new claim and the setting aside of the old one, and a named view's claims set aside are the person's to change. To read what a correction would cost, make it in a second named view:

1. Write the new claim, and each claim with premises that named the old claim again with the new claim in its place.
2. Run the what-if machine on the new claim: `praxis work <new claim> -- <what-if>`.
3. Ask the person to set the old claim aside in the named view `what-if`, with the tool `trust`: `trust {view: "what-if", aside: ["<old claim>"]}`.
4. Run `praxis work --view what-if 2>>/tmp/praxis-traces`, then `praxis diff --with what-if`, which prints each claim that is no longer accepted with the old claim set aside, and each claim newly in a contradiction.

## What a what-if leaves

Each `sign` that `praxis work --view what-if` writes for a machine other than the what-if machine names its exact claim, and counts in any named view that trusts that machine and the key that signed the `sign`. When a machine that the person's own named view trusts later proves the claim, the person's own named view accepts the claim, and each `sign` of the what-if's work already counts there. Report to the person what is derived from the what-if and each contradiction that the what-if leads to, each claim by its number and its words, as accepted under the what-if and not accepted in the person's own named view.
