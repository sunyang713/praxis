---
name: what-if
description: Read, in a Praxis store, what would follow if a claim were accepted, while the person's own tag reads the claim as before. Use when the person asks what would follow from a hypothesis, a proposal, a document, or a change, or whether one of those would contradict the claims in the store.
---

# A what-if

The what-if machine proves every claim it runs on and reads nothing. Assign it to a claim, and a tag that trusts the what-if machine reads that claim as accepted: what the claim gives follows, and every contradiction that the claim leads to appears in that tag. The person's own tag leaves the what-if machine out and reads the claim as before.

The what-if machine is the file `libexec/praxis/what-if` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. Run each command of this skill in a shell.

## A what-if on a claim

1. If the claim is not in the store, write it: `praxis claim "<statement>"`.
2. Assign the what-if machine to the claim: `praxis assign <claim> <what-if>`.
3. Add the what-if machine, and each machine that the person's own tag trusts, to the tag `what-if`, with the Praxis tool `trust`, which asks the person and changes the tag only when the person accepts: `trust {tag: "what-if", trust: ["<what-if>", <each machine of the person's tag>]}`.
4. Run the work in the tag `what-if`: `praxis work --tag what-if`. The what-if machine proves the claim, and each claim that the proof makes ready runs.
5. Read what the what-if makes worse: `praxis diff --with what-if`. Each claim newly in a contradiction is printed with the NOT, its cause, and its provenance down to the claim that the what-if machine proved.

## A what-if on a revision

A revision counts in each tag that trusts the key that signed the revision, so a revision for the what-if signed with the person's key would be a candidate in the person's own tag. Sign each action for the what-if with a key kept for the what-if, and trust that key only in the tag `what-if`:

```sh
ssh-keygen -t ed25519 -N '' -f <folder>/what-if-key
praxis revise --key <folder>/what-if-key "<statement>" --revises <claim>
praxis assign --key <folder>/what-if-key <the revision> <what-if>
```

Ask the person with the tool `trust`, `trust {tag: "what-if", trust: ["<folder>/what-if-key.pub", "<what-if>", <each machine of the person's tag>]}`, then run `praxis work --tag what-if` and `praxis diff --with what-if`.

## What a what-if leaves

Each `sign` that `praxis work --tag what-if` writes for a machine other than the what-if machine names its exact claim, and counts in any tag that trusts that machine and the key that signed the `sign`. When a machine of the person's own tag later proves the claim, only the work that makes claims so is left. Report to the person what follows from the what-if and each contradiction that the what-if leads to, as accepted under the what-if and not accepted in the person's own tag.
