---
name: praxis-what-if
description: Read, in a Praxis store, what would be derived if a claim were accepted, or what would be lost if a claim were set aside, while the person's own named view reads the store as before. Use when the person asks what would be derived from a hypothesis, a proposal, a document, or a change, or whether one of those would contradict the claims in the store.
---

# A what-if

A what-if reads the store in a named view of its own, `what-if`, in which a claim that the person's own named view does not accept is accepted. The what-if key is a key kept for the what-if, which only the named view `what-if` trusts. Sign exit 0 on a claim with the what-if key, and the named view `what-if` reads that claim as accepted: what the claim implies is derived, and every contradiction that the claim leads to appears in that named view. The person's own named view does not trust the what-if key and reads the claim as before.

The what-if key is the private key named `what-if` in the store's folder, the file `.praxis/keys/what-if`. `praxis key --public what-if` prints its key as 64 hexadecimal digits, and `<what-if key>` stands for those digits. If that command fails because the file is absent, make the key, once for the store:

```sh
praxis key what-if
```

Run each command of this skill in a shell. A what-if signs with the what-if key and writes its proposals with the key named `search`; the person's key, `me`, signs only what the person states. The key `search` is a private key that no named view trusts, so a claim that it writes is accepted only where a trusted key signs exit 0 on the claim or where the claim is derived. If `praxis key --public search` fails because the file `.praxis/keys/search` is absent, make that key with `praxis key search`.

`praxis work --view what-if` runs the assigned machines of the named view `what-if`, and runs nothing where the named view assigns none. Before the first `praxis work --view what-if`, add the machines `git-entails` and `entails` to the named view, ask the person to trust their keys there, and assign both, as steps 4 to 6 of the first session of the skill `praxis-work` do.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- `praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where you need a machine's reasons. State the reasons in a sentence of your own.

## A what-if on a claim

1. Sign exit 0 on the claim with the what-if key. Writing a claim is signing exit 0 on it, so for a claim that is not in the store, write the claim with that key: `praxis claim --key what-if "<statement>"`. For a claim in the store, sign it: `praxis sign --key what-if <claim> 0`. The `sign` counts only in a named view that trusts the what-if key.
2. If the named view `what-if` does not trust the what-if key and each key that the person's own named view trusts, ask the person with the Praxis tool `trust`, which changes the named view only when the person accepts: `trust {view: "what-if", trust: ["<what-if key>", <each key of a line `trust` in the file `.praxis/views/default`>]}`.
3. Write the claims that state what the claim would imply or conflict with, each with the key `search`: `praxis claim --key search --premise <claim> --premise <another claim> --conclusion <what they imply>`, or the same command with no `--conclusion` for a NOT. Make them goals of the named view `what-if` with `praxis view goal --view what-if <claim>...`, and run the work there: `praxis work --view what-if 2>>/tmp/praxis-traces`.
4. Read what the what-if makes worse: `praxis diff --with what-if`. Each claim newly in a contradiction is printed with the NOT, its cause, and its provenance down to the claim that the what-if key signed.

## A what-if on a correction

A correction is a new claim and the setting aside of the old one, and a named view's claims set aside are the person's to change. To read what a correction would cost, make it in a second named view:

1. Write the new claim with the what-if key, `praxis claim --key what-if "<new claim>"`, which signs exit 0 on it, and write with the key `search` each claim with premises that named the old claim, again with the new claim in its place.
2. Make the named view `what-if` trust the what-if key as step 2 of the section above does.
3. Ask the person to set the old claim aside in the named view `what-if`, with the tool `trust`: `trust {view: "what-if", aside: ["<old claim>"]}`.
4. Run `praxis work --view what-if 2>>/tmp/praxis-traces`, then `praxis diff --with what-if`, which prints each claim that is no longer accepted with the old claim set aside, and each claim newly in a contradiction.

## What a what-if leaves

The `sign` of the what-if key counts only in a named view that trusts the what-if key. Each `sign` that `praxis work --view what-if` writes is signed with the key of the machine that ran, on the exact claim, and counts in any named view that trusts that key. When a key that the person's own named view trusts later signs exit 0 on the claim, the person's own named view accepts the claim, and each `sign` of the what-if's work already counts there. Report to the person what is derived from the what-if and each contradiction that the what-if leads to, each claim by its number and its words, as accepted under the what-if and not accepted in the person's own named view.
