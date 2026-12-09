---
name: what-if
description: Read what would follow if a claim were accepted, without accepting it, in a Praxis store. Use when the person asks what would follow from a hypothesis, a proposal, a document, or a change, or whether it would contradict what the store holds.
---

# A what-if

The what-if machine proves every claim it runs on and reads nothing. Assigned to a claim, it supposes that claim: a tag that trusts the what-if machine reads the claim as accepted, so what it gives follows and every contradiction it leads to comes up, while the person's own tag, which never trusts the what-if machine, reads the claim as it was.

The what-if machine is the file `libexec/praxis/what-if` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. Each command below runs in a shell.

## Supposing a claim

1. Write the claim, if the store does not hold it: `praxis claim "<statement>"`.
2. Assign the what-if machine to it: `praxis assign <claim> <what-if>`.
3. Add the what-if machine and the machines the person's own tag trusts to the tag `what-if`: `praxis trust --tag what-if <what-if> <each machine of the person's tag>`.
4. Run the work under the supposition: `praxis work --tag what-if`. The what-if machine proves the supposed claim, and each claim it makes ready runs.
5. Read what the supposition makes worse: `praxis diff --with what-if`. Each claim newly in a contradiction is printed with the NOT, its cause, and its provenance down to the supposed claim.

## Supposing a revision

A revision counts by the key that signs it, so a supposed revision signed with the person's key would be a candidate in the person's own tag. Sign it with a key kept for the what-if, which only the tag `what-if` trusts:

```sh
ssh-keygen -t ed25519 -N '' -f <folder>/what-if-key
praxis revise --key <folder>/what-if-key "<statement>" --revises <claim>
praxis assign --key <folder>/what-if-key <the revision> <what-if>
praxis trust --tag what-if <folder>/what-if-key.pub <what-if> <each machine of the person's tag>
praxis work --tag what-if
praxis diff --with what-if
```

## What a what-if leaves

Every sign a what-if gains from a machine other than the what-if machine stands on its exact claim and counts in any tag that trusts that machine and the key. So when the supposition is later accepted for real, only the work that makes it so is left. Report to the person what follows from the supposition and each contradiction it leads to, as supposed and not accepted.
