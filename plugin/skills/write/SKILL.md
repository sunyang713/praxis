---
name: write
description: Write claims and assignments to a Praxis store with the Praxis MCP server's query and mutate tools, and set each new claim against the claims in the store. Use when the person asks to put a claim of their own into Praxis, when the session learns or decides something worth keeping, to break a claim into premises, to bring a repository's code into a store, or to hydrate a store.
---

# The loop of claiming

Your writing accepts nothing. A claim that you write is accepted only when a machine assigned to the claim proves it under a key that the reading agent trusts, or when the claim follows from accepted claims. A claim is a statement in a store, or a claim with premises, which states that its premises give its conclusion, and a machine is a program that runs on a claim and proves the claim or does not. Work backward from the person's own claim: write premises that give the claim, and assign each claim a machine that can prove it, so that the claims that no machine has proved are the work still to do. `mutate` writes claims, revisions, and assignments, and `praxis work` runs the machines; the skill `work` runs `praxis work` in your shell.

```mermaid
flowchart TD
  T["1. Take a claim that is not accepted"]
  S["2. Search the store for it and for claims that give it"]
  P["3. Write premises, the claim with premises, and its assignment"]
  E["4. Take each premise"]
  N["5. Check each new claim against the store's claims: one NOT, then pairs if chosen"]
  T --> S --> P --> E --> N
  E -- "a premise that no machine runs on yet" --> T
```

## The loop

1. Take a claim that is not accepted. The first is the person's own claim, in the person's words. Write it with `mutate {statement}`, whether or not it joins a claim in the store.
2. Search the store for a claim that states it, with `query {q: "(match \"<words>\")"}`, and for the claims that give it, with `query {q: "(image (converse conclusion) \"px-N\")"}`.
   - If a claim states it in other words, write a claim with premises each way, `{premises: [a], conclusion: b}` and `{premises: [b], conclusion: a}`, which together state that the two claims are equivalent.
   - If claims already give it, take their premises at step 4 before you propose others.
3. Propose premises that together give the claim. Write each premise with `mutate {statement}`, write the claim with premises with `mutate {premises: [...], conclusion: "px-N"}`, and assign it a machine with `mutate {id, machine}`.
4. Take each premise in turn:
   - For a claim in the store, name the claim by its px-N.
   - For a proposition about a repository's code, name the repository's folder between backticks in the proposition, and write the proposition as the conclusion of a claim with premises whose one premise is the repository's commit. Assign `git-entails` to that claim with premises.
   - For a statement that only the person can prove, assign the person's machine with `mutate {id, machine}`, where `machine` is the hash that each reply's first line gives after "your machine is". The person answers yes or no with `praxis work` in a terminal.
   - Leave any other premise not accepted, for step 1 to take.
5. Set each claim with no premises that you just wrote, other than the person's own claim, against the current claims with no premises in the store, `query {q: "(minus current (image (converse premise) *))"}`. Two checks do it, and the person chooses whether to run the second:
   - One NOT, first: check the NOT of the new claims and the store's claims, and halve it if a machine proves it, as the skill `ingest`'s section on the search gives it. It takes one claim and two runs when nothing conflicts, and finds conflicts only.
   - Pair by pair, the thorough check: for a new claim P and a claim C, write three claims and assign `entails` to each, and `solver` to the NOT:
     - `mutate {premises: [C], conclusion: P}`: C gives P.
     - `mutate {premises: [P], conclusion: C}`: P gives C.
     - `mutate {premises: [P, C]}`: P and C are not both true, a NOT.

     The claims that a machine proves are how P joins C, and if a machine proves none of the three, P and C share nothing. The check also finds a conflict of a pair that a machine can miss in a NOT of many claims. It takes three claims and four runs for each claim of the store, so in a shell, write the claims with a loop over the pairs, `praxis claim --premise ... --conclusion ...` and `praxis assign`, in one command, and run `praxis work 2>>/tmp/praxis-traces` on them in the background while the person goes on. `praxis work` prints each machine's trace on standard error, so the traces go to that file.

The loop ends when each premise that you wrote is a claim already in the store, a claim about a source, or a statement assigned to the person's machine. Then report to the person the claims you wrote, the claims still not accepted, and the claims the person is to prove, each claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and each machine by its name. Leave ids, hashes, traces, and the tools' replies out of the report.

## A statement

A machine reads a claim's statements and nothing else, so write each statement to stand alone: name each thing that the statement speaks of, so that a reader with no other text understands it, and state one proposition in each statement. Where a statement can become untrue, name the exact version that it is true of, such as a commit's hash or a release's number, in place of a time such as "now".

A claim is written before another claim can name it, so a claim that joins no claim of the store at step 5 stays written, and the claims that set it against the store stay not accepted.

Write a revision, `mutate` with `revises`, in two cases: where the person says what changed, and where a machine did not prove a claim with premises because the source now states other propositions. Leave a repository's commits to git's hook, which writes each commit's claim as a revision of the earlier commit's.

## A repository

A repository enters the store as one claim: the commit at a branch's tip, whose statement is the bytes that git hashes for that commit. The person writes the first commit's claim when setting the repository up, and git's hook writes each later commit's claim as a revision. Find the commit's claim by its id, and leave the writing of commits' claims to the person and the hook. The id is what the command for the repository's hash prints:

| The repository uses | The command that prints the claim's id |
|---|---|
| SHA-256 | `git -C <folder> rev-parse <branch>` |
| SHA-1 | `{ printf 'commit %s\0' "$(git -C <folder> cat-file -s <branch>)"; git -C <folder> cat-file commit <branch>; } \| shasum -a 256` |

`git -C <folder> rev-parse --show-object-format` prints which hash the repository uses, and `query {id: "<id>"}` returns the claim. If the reply contains no claim with that id, the repository is not set up, or the store is behind the branch. Tell the person that the store contains no claim for the commit, and write claims about the code only once the commit's claim is in the store.

A claim about the code names the repository's folder in its own words, as an absolute path between backticks, such as ``In the repository at `<folder>`, the function `run` takes a lease``. The machine `git-entails` finds the repository by that path and reads the files of the commit in the premise.

A document, in a repository or anywhere else, enters by the skill `ingest`: its bytes are one claim, its propositions are claims checked against it both ways, and a what-if reads it as accepted.

## The machines

The machines are files in the install's folder `libexec/praxis/`; pass a machine's absolute path to `mutate {id, machine}`. The folder `libexec/praxis/` is beside the `bin/` folder of the file that `praxis` on `PATH` resolves to. `realpath "$(command -v praxis)"` prints that file under any install, and under Homebrew, where `praxis` on `PATH` is a link, `brew --prefix praxis` prints the install's folder. The person's machine has no file: pass its hash to `mutate {id, machine}`.

| Machine | Its file | It runs on |
|---|---|---|
| `entails` | `libexec/praxis/entails` | a claim with premises, and a NOT, by asking a model about the statements alone |
| `solver` | `libexec/praxis/solver` | a claim with premises, and a NOT, by asking a model to translate the statements into logic for the solver `z3` |
| `git-entails` | `libexec/praxis/git-entails` | a claim with premises exactly one of which is a commit and whose other statements name the repository's folder, by asking a model that reads the files of that commit |
| the commit's machine | a file the person made from `libexec/praxis/git-commit` and a key's id | a commit, from the commit's signature; the person assigns it when setting the repository up, so leave its assignment to the person |
| `oracle` | `libexec/praxis/oracle` | any claim, by asking a model about the statements alone; it proves a claim only when the model is sure |
| the person's machine | none: the hash in each reply's first line | any claim, by showing the claim to the person at a terminal and asking |

`mutate` writes an assignment to a machine that the person's named view lacks, and the reply names the machine. `praxis work` runs the machine once the named view has it, so ask the person with the tool `trust`, `trust {trust: ["<the machine>"]}`, which shows the person a dialog and changes the named view only when the person accepts.
