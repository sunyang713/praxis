---
name: praxis-revise
description: Write a change to a Praxis store as a revision, so that each claim that names the earlier claim gets a propagated revision and is proved again. Use when something that a claim in the store states has changed, when the person corrects a claim, or when a machine did not prove a claim because what the claim states is wrong.
---

# Revising a claim

The log only grows, so write a change as a new claim that revises the earlier claim; the earlier claim keeps what it had, its accepts among them. Write the new claim first, as any claim is written; then revise names that claim, which is in the store, and the claims it revises. A revision writes one `revise` action and nothing else. Propagation is the strategy by which a revision reaches each claim that names the revised claim, as a premise or as its conclusion: that claim gets a propagated revision, a new claim with the revision in that place. Two programs run propagation, one for each loop: `propagate-claim` writes each propagated revision, and `propagate-revise` writes a `revise` in which the propagated revision revises the claim that names the revised claim. By that `revise`, every assignment of the claim it revises applies to the propagated revision, so the same machines run on it. Until both programs run, a claim that was derived through the revised claim reads not accepted.

A claim that is not accepted reads revised as soon as it has a revision. An accepted claim stays current until its revision is accepted, and until then the revision is a candidate beside it.

## Revising

| To revise | First write | Then write |
|---|---|---|
| A claim with a statement | `mutate {statement: "<new words>"}` | `mutate {id: "<its px-N>", revises: ["px-N"]}` |
| A claim with premises | `mutate {premises: [...], conclusion: "px-N"}` | `mutate {id: "<its px-N>", revises: ["px-M"]}` |
| A file's later version, in a shell | `praxis claim < <file>`, which prints its id | `praxis revise <its id> --revises <earlier id>` |
| A machine, in a shell | nothing | `praxis revise --machine <file> --revises <hash>`; each named view that has the earlier machine and the person's key then has the new one too |

To name an earlier version of a file, hash the earlier bytes: a claim's id is the SHA-256 of its bytes.

Restating an earlier claim returns that earlier claim, since the same bytes are the same claim, so a restatement leaves the later claim current. To go back so that the later claim reads revised, write a new claim that names its own version, such as "release 8 runs commit Z".

## After a revision

`propagate-claim` and `propagate-revise` are the files of those names in `libexec/praxis/`, beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints; `<propagate-claim>` and `<propagate-revise>` below stand for their paths. Run each command in a shell.

1. Write the propagated revisions, then their `revise` actions:
   ```sh
   <propagate-claim> && <propagate-revise>
   ```
   `<propagate-claim>` prints the id of each claim it writes. Both programs read the store in the named view `default`; `--view NAME` names another. Each program exits 2 when `praxis` refuses a query or a write, and prints the refusal; tell the person that line.
2. If `<propagate-claim>` printed an id, run the two commands of step 1 again. A propagated revision is a revision, so a claim that names a claim that a propagated revision revises gets a propagated revision of its own on the next run. When `<propagate-claim>` prints nothing, the store contains every propagated revision that its revisions call for.
3. Run the work with the skill `praxis-work`, so that the machines run on the propagated revisions.
4. Read what the change made worse, in a shell: `praxis diff <the store's last action before the revision>`. `praxis diff` prints each claim no longer accepted with its provenance and its cause, the revision.
5. Report to the person the propagated revisions, those proved again, and those that are no longer derived, each claim by its number and its own words, and each machine by its name. Leave ids, hashes, traces, and the commands' output out of the report.
