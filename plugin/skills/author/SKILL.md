---
name: author
description: Write claims and assignments into a Praxis store as its author, through the Praxis MCP server's query and mutate tools. Use when the person asks to put a claim they act on into Praxis, to break a claim into premises, to bring a repository's code or a document into a store, or to hydrate a store.
---

# The author's loop

An author writes claims and assignments and accepts nothing: a claim it writes is accepted only when a machine assigned to it proves it, or when it follows from accepted claims. The author works backward from the claim the person acts on, writes premises that give it, and assigns each claim a machine that can prove it, so the claims that no machine has proved are the work still to do. A worker does that work, and the person starts the worker with `praxis work`. `mutate` has no act that runs a machine or changes what a tag trusts.

```mermaid
flowchart TD
  T["1. Take a claim that is not accepted"]
  S["2. Search the store for it and for claims that give it"]
  P["3. Write premises, the claim with premises, and its assignment"]
  E["4. Take each premise"]
  N["5. Write a NOT where claims cannot all stand"]
  T --> S --> P --> E --> N
  E -- "a premise that no machine runs on yet" --> T
```

## The loop

1. Take a claim that is not accepted. The first is the claim the person acts on, in the person's words. Write it with `mutate {statement}`, whether or not it joins a claim the store holds.
2. Search the store for a claim that states it, with `query {q: "(match \"<words>\")"}`, and for the claims that give it, with `query {q: "(image (converse conclusion) \"px-N\")"}`.
   - Where a claim states it in other words, write a claim with premises each way, `{premises: [a], conclusion: b}` and `{premises: [b], conclusion: a}`, which state that the two are equivalent.
   - Where claims already give it, take their premises at step 4 before proposing others.
3. Propose premises that together give the claim. Write each premise with `mutate {statement}`, write the claim with premises with `mutate {premises: [...], conclusion: "px-N"}`, and assign it a machine with `mutate {id, machine}`.
4. Take each premise in turn:
   - A claim the store holds is named by its px-N.
   - A proposition about a repository's code names the repository's folder between backticks, and is the conclusion of a claim with premises whose one premise is the repository's commit. Git's machine is assigned to that claim with premises.
   - A statement that only the person can prove is assigned to the person's machine with `mutate {id, machine}`, where `machine` is the hash that each reply's first line gives after "your machine is". The person answers it yes or no with `praxis work` in a terminal.
   - Any other premise is not accepted, and step 1 takes it.
5. Where a claim just written cannot stand with claims the store holds, write the NOT of them with `mutate {premises: [...]}` and assign `entails` to it.

The loop ends when each premise it wrote is a claim the store held, a claim about a source, or a statement assigned to the person's machine. The author then reports the claims it wrote, the ones still not accepted, and the ones the person is to prove.

## A statement

A machine reads a claim's statements and nothing else, so a statement names each thing it speaks of and is read with no other text. A statement states one proposition. A statement that can become untrue names what pins it, such as a commit, and never a time.

Every claim with no premises that the loop writes, other than the claim the person acts on, joins the claims the store holds: as a premise of a claim with premises, which is AND; as the premise of a second claim with the same conclusion, which is OR; or under a NOT. A claim that joins in none of these ways is not written.

The author writes a revision, `mutate` with `revises`, only where the person says what moved, or where a machine did not prove a claim with premises because a section now states other propositions. Git's hook alone revises a repository's commit.

## A repository

A repository enters the store as one claim: the commit at a branch's tip, whose statement is the bytes git hashes for that commit. The person writes the first one when setting the repository up, and git's hook writes each later one as a revision, so the author writes none and finds the claim by its id:

| The repository uses | The claim's id is what this prints |
|---|---|
| SHA-256 | `git -C <folder> rev-parse <branch>` |
| SHA-1 | `{ printf 'commit %s\0' "$(git -C <folder> cat-file -s <branch>)"; git -C <folder> cat-file commit <branch>; } \| shasum -a 256` |

`git -C <folder> rev-parse --show-object-format` prints which the repository uses, and `query {id: "<id>"}` returns the claim. Where the store holds no claim with that id, the repository is not set up or the store is behind the branch: the author tells the person so and writes no claim about the code.

A claim about the code names the repository's folder in its own words, as an absolute path between backticks, such as ``In the repository at `<folder>`, the function `run` takes a lease``. Git's machine finds the repository by that path and reads the files of the commit in the premise.

A document in a repository, such as SPEC.md, enters one section at a time. The claim the person acts on is ``What the section "<heading>" of <file> in the repository at `<folder>` says is so``. Its premises are the repository's commit and each proposition the section states, each a statement of its own. Git's machine is assigned to it: the machine reads the file at that commit and proves the claim when those propositions are what the section states. Step 1 then takes each proposition.

## The machines

The machines are files in the install's folder `libexec/praxis/`, and `mutate {id, machine}` takes a machine's absolute path. That folder is beside the `bin/` folder of the file that `praxis` on `PATH` resolves to, and `praxis` on `PATH` is a link where Homebrew installed it: `brew --prefix praxis` prints the install's folder there, and `realpath "$(command -v praxis)"` prints the file anywhere. The person's machine has no file, and `mutate {id, machine}` takes its hash.

| Machine | Its file | It runs on |
|---|---|---|
| `entails` | `libexec/praxis/entails` | a claim with premises, and a NOT, from the premises' statements alone |
| git's machine | `libexec/praxis/git` | a claim with premises one of which is a commit, whose other words name the repository's folder, by reading the files of that commit |
| the commit's machine | a file the person made from `libexec/praxis/git-commit` and a key's id | a commit, from the commit's signature; the person assigns it when setting the repository up, and the author does not |
| `oracle` | `libexec/praxis/oracle` | a claim with no premises, from its statement alone; it does not prove what it cannot tell |
| the person's machine | none: the hash in each reply's first line | any claim, by showing the claim to the person at a terminal and asking |

An assignment to a machine that the person's tag does not trust is written, and the reply says so and gives the `praxis trust` command. A worker runs that machine only once the person has run that command, and the author's report gives it to the person.
