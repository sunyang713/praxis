---
name: revise
description: Write a change to a Praxis store as a revision, so that each claim built on the earlier claim is built again and proved again. Use when something that a claim in the store states has changed, when the person corrects a claim, or when a machine did not prove a claim because what the claim states is wrong.
---

# Revising a claim

The log only grows, so write a change as a new claim that revises the earlier claim; the earlier claim keeps what it had, its accepts among them. Write the new claim first, as any claim is written; then revise names that claim, which is in the store, and the claims it revises. A revision writes one `revise` action and builds no claim again. Building again is a strategy that the program `build-again` runs: for each claim that names the revised claim, as a premise or as its conclusion, `build-again claiming` writes the claim built again, with the revision in that place, and `build-again revising` writes a `revise` in which the claim built again revises the claim it was built from. By that `revise`, every assignment of the claim it was built from applies to the claim built again, so the same machines run on it. Until `build-again` runs, a claim that followed through the revised claim reads not accepted.

A claim that is not accepted reads revised as soon as it has a revision. An accepted claim stays current until its revision is accepted, and until then the revision is a candidate beside it.

## Revising

| To revise | First write | Then write |
|---|---|---|
| A claim with a statement | `mutate {statement: "<new words>"}` | `mutate {id: "<its px-N>", revises: ["px-N"]}` |
| A claim with premises | `mutate {premises: [...], conclusion: "px-N"}` | `mutate {id: "<its px-N>", revises: ["px-M"]}` |
| A file's later version, in a shell | `praxis claim < <file>`, which prints its id | `praxis revise <its id> --revises <earlier id>` |
| A machine, in a shell | nothing | `praxis revise --machine <file> --revises <hash>`; each named view that has the earlier machine and the person's key then has the new one too |

To name an earlier version of a file, hash the earlier bytes: a claim's id is the SHA-256 of its bytes.

Restating an earlier claim gives that earlier claim, since the same bytes are the same claim, so a restatement leaves the later claim current. To go back so that the later claim reads revised, write a new claim that names its own version, such as "release 8 runs commit Z".

## After a revision

`build-again` is the file `libexec/praxis/build-again` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints; `<build-again>` below stands for its path. Run each command in a shell.

1. Build the claims again, then write their revisions:
   ```sh
   <build-again> --view keys claiming && <build-again> --view keys revising
   ```
   `build-again` reads the `revise` actions through the query's `revises`, which leaves out a revision that is not accepted of a claim that is, so it reads with a named view whose machines accepted nothing. `keys` is a name with no file in `~/.config/praxis/views/`, which has the person's key and the person's own machine. `build-again` exits 2, and writes nothing, when a claim is accepted in that named view; tell the person the line it prints. The named view `keys` counts the `revise` actions of the person's key, the key that `mutate` and `praxis revise` sign with.
2. Run the work with the skill `work`, so that the machines run on the claims built again.
3. Read what the change made worse, in a shell: `praxis diff <the store's last action before the revision>`. `praxis diff` prints each claim no longer accepted with its provenance and its cause, the revision.
4. Report to the person the claims built again, those proved again, and those that no longer follow, each claim by its number and its own words, and each machine by its name. Leave ids, hashes, traces, and the commands' output out of the report.
