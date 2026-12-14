---
name: praxis-what-if
description: Read, in a Praxis store, what would be derived if a claim were accepted, while the person's own named view reads the claim as before. Use when the person asks what would be derived from a hypothesis, a proposal, a document, or a change, or whether one of those would contradict the claims in the store.
---

# A what-if

The what-if machine proves every claim it runs on and reads nothing. Assign it to a claim, and a named view that has the what-if machine reads that claim as accepted: what the claim implies is derived, and every contradiction that the claim leads to appears in that named view. The person's own named view leaves the what-if machine out and reads the claim as before.

The what-if machine is the file `libexec/praxis/what-if` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. Run each command of this skill in a shell.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- `praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where you need a machine's reasons. State the reasons in a sentence of your own.

## A what-if on a claim

1. If the claim is not in the store, write it: `praxis claim "<statement>"`.
2. Assign the what-if machine to the claim: `praxis assign <claim> <what-if>`.
3. Add the what-if machine, and each machine of the person's own named view, to the named view `what-if`, with the Praxis tool `trust`, which asks the person and changes the named view only when the person accepts: `trust {view: "what-if", trust: ["<what-if>", <each machine of the person's named view>]}`.
4. Run the work in the named view `what-if`: `praxis work --view what-if 2>>/tmp/praxis-traces`. The what-if machine proves the claim, and each claim that the proof makes ready runs.
5. Read what the what-if makes worse: `praxis diff --with what-if`. Each claim newly in a contradiction is printed with the NOT, its cause, and its provenance down to the claim that the what-if machine proved.

## A what-if on a revision

A revision counts in each named view that has the key that signed the revision, so a revision for the what-if signed with the person's key would be a candidate in the person's own named view. Sign each action for the what-if with a key kept for the what-if, and trust that key only in the named view `what-if`. Keep the key beside the person's named views, outside every project folder, and make it once for the person's home, if `~/.config/praxis/what-if-key` is not a file:

```sh
mkdir -p ~/.config/praxis && ssh-keygen -q -t ed25519 -N '' -C 'praxis what-if' -f ~/.config/praxis/what-if-key
```

Then write the revision as a claim, revise with it, and write its assignment under that key, and propagate the revision, under the same key, to each claim that names the revised claim. `praxis claim` prints the revision's id:

```sh
praxis claim --key ~/.config/praxis/what-if-key "<statement>"
praxis revise --key ~/.config/praxis/what-if-key <the revision> --revises <claim>
praxis assign --key ~/.config/praxis/what-if-key <the revision> <what-if>
<propagate-claim> --key ~/.config/praxis/what-if-key --view what-if
<propagate-revise> --key ~/.config/praxis/what-if-key --view what-if
```

`praxis revise` writes one action and nothing else. `<propagate-claim>` and `<propagate-revise>` stand for the files of those names in `libexec/praxis/`, beside the what-if machine. `propagate-claim` writes each propagated revision, a new claim with the revision in the revised claim's place, and `propagate-revise` writes a `revise` in which each propagated revision revises the claim that names the revised claim, so the assignments of that claim apply to it. Both read in the named view `what-if`, which has the what-if's key, so the `revise` that the what-if's key signs counts there. If `<propagate-claim>` printed an id, run the two again, since a claim that names a propagated revision gets its own on the next run. The propagated revisions and their `revise` actions are signed with the what-if's key, so they count only where that key is trusted.

Ask the person with the tool `trust`, `trust {view: "what-if", trust: ["<home>/.config/praxis/what-if-key.pub", "<what-if>", <each machine of the person's named view>]}`, with `<home>` the person's home folder, then run `praxis work --view what-if 2>>/tmp/praxis-traces` and `praxis diff --with what-if`.

## What a what-if leaves

Each `sign` that `praxis work --view what-if` writes for a machine other than the what-if machine names its exact claim, and counts in any named view that has that machine and the key that signed the `sign`. When a machine of the person's own named view later proves the claim, only the work that makes claims so is left. Report to the person what is derived from the what-if and each contradiction that the what-if leads to, each claim by its number and its words, as accepted under the what-if and not accepted in the person's own named view.
