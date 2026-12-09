---
name: revise
description: Record a change in a Praxis store as a revision, so that every claim built on the earlier version is built again and proved again. Use when something the store holds has changed, when the person corrects a claim, or when a machine did not prove a claim because what it states is wrong.
---

# Revising a claim

The log only grows, so a change is a new claim that revises the earlier one, and the earlier claim keeps what it had. A revision starts work: each claim that names the revised claim as a premise is built again with the revision in its place, every assignment of the claim it was built from applies to it, and its machines run on it again.

A revised claim that is not accepted reads revised at once. An accepted claim stays current until its revision is accepted, so a revision is a candidate until a machine proves it.

## Revising

| To revise | Write |
|---|---|
| A claim with a statement | `mutate {statement: "<new words>", revises: ["px-N"]}` |
| A claim with premises | `mutate {premises: [...], conclusion: "px-N", revises: ["px-M"]}` |
| A file's later version, in a shell | `praxis revise --revises <earlier id> < <file>` |
| A machine, in a shell | `praxis revise --machine <file> --revises <hash>`; each tag that trusts the earlier machine then trusts the new one |

A claim's id is the SHA-256 of its bytes, so an earlier version of a file is named by hashing its earlier bytes.

Restating an earlier claim gives that earlier claim, since the same bytes are the same claim. A way back that leaves the later claim revised is a new claim that names its own version.

## After a revision

1. Run the work, with the skill `work`, so the machines run on the claims built again.
2. Read what the change made worse, in a shell: `praxis diff <the store's last action before the revision>`. Each claim no longer accepted is printed with its cause, the revision, and its provenance.
3. Report to the person the claims built again, those proved again, and those that no longer follow.
