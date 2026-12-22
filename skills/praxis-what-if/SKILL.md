---
name: praxis-what-if
description: Read, in a Praxis store, what would be derived if a claim were accepted, or what would be lost if a claim were set aside, while the person's own named view reads the store as before. Use when the person asks what would be derived from a hypothesis, a proposal, a document, or a change, or whether one of those would contradict the claims in the store.
---

# A what-if

A what-if reads the store in a named view of its own, `what-if`, in which a claim that the person's own named view does not accept is accepted. The what-if key is a key kept for the what-if, which only the named view `what-if` trusts. Sign exit 0 on a claim with the what-if key, and the named view `what-if` reads that claim as accepted: what the claim implies is derived, and every contradiction that the claim leads to appears in that named view. The person's own named view does not trust the what-if key and reads the claim as before.

The what-if key is the SSH key `~/.praxis/what-if-key`, in the folder of Praxis's own files in the person's home; `<what-if key>` stands for its path. If `~/.praxis/what-if-key` is not a file, make the key, once for the person's home:

```sh
mkdir -p ~/.praxis && ssh-keygen -q -t ed25519 -N '' -C 'praxis what-if' -f ~/.praxis/what-if-key
```

Run each command of this skill in a shell. Sign with `praxis sign` under the what-if key alone: a `sign` of a judgement under the person's key is the person's to write.

`praxis work --view what-if` runs the assigned machines of the named view `what-if`, and runs nothing where the named view assigns none. Before the first `praxis work --view what-if`, assign it `git-entails` and `entails`, as the skill `praxis-work` does: `praxis view assign --view what-if <git-entails> <entails>`, where `<git-entails>` and `<entails>` stand for the paths of the files of those names in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. A machine already assigned stays assigned once.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- `praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where you need a machine's reasons. State the reasons in a sentence of your own.

## A what-if on a claim

1. If the claim is not in the store, write it: `praxis claim "<statement>"`.
2. Sign exit 0 on the claim with the what-if key: `praxis sign --key <what-if key> <claim> 0`. The `sign` names the what-if key's id where a `sign` names a machine, so it counts only in a named view that trusts the what-if key and, as a machine, that id.
3. Read the what-if key's id: `praxis query --key <what-if key> --view what-if-key '(image accept "<claim>")'` prints the word `machine` and the 64 digits of the id. The named view `what-if-key` has no file, and a named view with no file trusts the key that the command names and that key's id.
4. If the named view `what-if` does not trust the what-if key, its id, and each machine that the person's own named view trusts, ask the person with the Praxis tool `trust`, which changes the named view only when the person accepts: `trust {view: "what-if", trust: ["<what-if key>.pub", "<the what-if key's id>", <each machine of the person's named view>]}`.
5. Write the claims that state what the claim would imply or conflict with, as the skill `praxis-write` describes them, make them goals of the named view `what-if` with `praxis view goal --view what-if <claim>...`, and run the work there: `praxis work --view what-if 2>>/tmp/praxis-traces`.
6. Read what the what-if makes worse: `praxis diff --with what-if`. Each claim newly in a contradiction is printed with the NOT, its cause, and its provenance down to the claim that the what-if key signed.

## A what-if on a correction

A correction is a new claim and the setting aside of the old one, and a named view's claims set aside are the person's to change. To read what a correction would cost, make it in a second named view:

1. Write the new claim, and each claim with premises that named the old claim again with the new claim in its place.
2. Sign exit 0 on the new claim with the what-if key, `praxis sign --key <what-if key> <new claim> 0`, and make the named view `what-if` trust the what-if key as steps 3 and 4 of the section above do.
3. Ask the person to set the old claim aside in the named view `what-if`, with the tool `trust`: `trust {view: "what-if", aside: ["<old claim>"]}`.
4. Run `praxis work --view what-if 2>>/tmp/praxis-traces`, then `praxis diff --with what-if`, which prints each claim that is no longer accepted with the old claim set aside, and each claim newly in a contradiction.

## What a what-if leaves

The `sign` of the what-if key counts only in a named view that trusts the what-if key. Each `sign` that `praxis work --view what-if` writes names its machine and its exact claim, and counts in any named view that trusts that machine and the key that signed the `sign`. When a machine that the person's own named view trusts later proves the claim, the person's own named view accepts the claim, and each `sign` of the what-if's work already counts there. Report to the person what is derived from the what-if and each contradiction that the what-if leads to, each claim by its number and its words, as accepted under the what-if and not accepted in the person's own named view.
