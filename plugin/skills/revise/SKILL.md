---
name: revise
description: Write a change to a Praxis store as a revision, so that each claim built on the earlier claim is built again and proved again. Use when something that a claim in the store states has changed, when the person corrects a claim, or when a machine did not prove a claim because what the claim states is wrong.
---

# Revising a claim

The log only grows, so write a change as a new claim that revises the earlier claim; the earlier claim keeps what it had, its accepts among them. A revision starts work: each claim that names the revised claim as a premise, and that no claim revises, is built again with the revision in that premise's place. Every assignment of the claim it was built from applies to the claim built again, so the same machines run on it.

A claim that is not accepted reads revised as soon as it has a revision. An accepted claim stays current until its revision is accepted, and until then the revision is a candidate beside it.

## Revising

| To revise | Write |
|---|---|
| A claim with a statement | `mutate {statement: "<new words>", revises: ["px-N"]}` |
| A claim with premises | `mutate {premises: [...], conclusion: "px-N", revises: ["px-M"]}` |
| A file's later version, in a shell | `praxis revise --revises <earlier id> < <file>` |
| A machine, in a shell | `praxis revise --machine <file> --revises <hash>`; each named view that has the earlier machine and the person's key then has the new one too |

To name an earlier version of a file, hash the earlier bytes: a claim's id is the SHA-256 of its bytes.

Restating an earlier claim gives that earlier claim, since the same bytes are the same claim, so a restatement leaves the later claim current. To go back so that the later claim reads revised, write a new claim that names its own version, such as "release 8 runs commit Z".

## After a revision

1. Run the work with the skill `work`, so that the machines run on the claims built again.
2. Read what the change made worse, in a shell: `praxis diff <the store's last action before the revision>`. `praxis diff` prints each claim no longer accepted with its provenance and its cause, the revision.
3. Report to the person the claims built again, those proved again, and those that no longer follow, each claim by its number and its own words, and each machine by its name. Leave ids, hashes, traces, and the commands' output out of the report.
