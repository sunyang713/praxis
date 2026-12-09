---
name: write
description: Write claims and assignments into a Praxis store, through the Praxis MCP server's query and mutate tools, and set each new claim against the claims the store holds. Use when the person asks to put a claim of their own into Praxis, when a session learns or decides something worth keeping, to break a claim into premises, to bring a repository's code into a store, or to hydrate a store.
---

# The loop of writing

An agent writes claims and assignments, and its writing accepts nothing: a claim it writes is accepted only when a machine assigned to it proves it, or when it follows from accepted claims. The agent works backward from the person's own claim, writes premises that give it, and assigns each claim a machine that can prove it, so the claims that no machine has proved are the work still to do. `praxis work` does that work, and the person runs it. `mutate` writes nothing that runs a machine or changes what a tag trusts.

```mermaid
flowchart TD
  T["1. Take a claim that is not accepted"]
  S["2. Search the store for it and for claims that give it"]
  P["3. Write premises, the claim with premises, and its assignment"]
  E["4. Take each premise"]
  N["5. Set each new claim against the store's claims"]
  T --> S --> P --> E --> N
  E -- "a premise that no machine runs on yet" --> T
```

## The loop

1. Take a claim that is not accepted. The first is the person's own claim, in the person's words. Write it with `mutate {statement}`, whether or not it joins a claim the store holds.
2. Search the store for a claim that states it, with `query {q: "(match \"<words>\")"}`, and for the claims that give it, with `query {q: "(image (converse conclusion) \"px-N\")"}`.
   - Where a claim states it in other words, write a claim with premises each way, `{premises: [a], conclusion: b}` and `{premises: [b], conclusion: a}`, which state that the two are equivalent.
   - Where claims already give it, take their premises at step 4 before proposing others.
3. Propose premises that together give the claim. Write each premise with `mutate {statement}`, write the claim with premises with `mutate {premises: [...], conclusion: "px-N"}`, and assign it a machine with `mutate {id, machine}`.
4. Take each premise in turn:
   - A claim the store holds is named by its px-N.
   - A proposition about a repository's code names the repository's folder between backticks, and is the conclusion of a claim with premises whose one premise is the repository's commit. The machine `git-entails` is assigned to that claim with premises.
   - A statement that only the person can prove is assigned to the person's machine with `mutate {id, machine}`, where `machine` is the hash that each reply's first line gives after "your machine is". The person answers it yes or no with `praxis work` in a terminal.
   - Any other premise is not accepted, and step 1 takes it.
5. Set each claim with no premises just written, other than the person's own claim, against each current claim with no premises that the store holds, `query {q: "(minus current (image (converse premise) *))"}`. For a new claim P and a claim C, write three claims and assign `entails` to each:
   - `mutate {premises: [C], conclusion: P}`: C gives P.
   - `mutate {premises: [P], conclusion: C}`: P gives C.
   - `mutate {premises: [P, C]}`: P and C are not both true.

   Those that a machine proves are how P joins C, and where none is, the two share nothing. A store of many claims takes three claims for each pair, so in a shell a loop over the pairs writes them with `praxis claim --premise ... --conclusion ...` and `praxis assign`.

The loop ends when each premise it wrote is a claim the store held, a claim about a source, or a statement assigned to the person's machine. The agent then reports the claims it wrote, the ones still not accepted, and the ones the person is to prove.

## A statement

A machine reads a claim's statements and nothing else, so a statement names each thing it speaks of and is read with no other text. A statement states one proposition. A statement that can become untrue names what pins it, such as a commit, and never a time.

Every claim with no premises that the loop writes, other than the person's own claim, is set against the claims the store holds, at step 5: it joins them as what a claim gives, as what gives a claim, or under a NOT. A claim must be written before another claim can name it, so a claim that joins none stays written, and the claims that set it against the others stay not accepted.

The agent writes a revision, `mutate` with `revises`, only where the person says what moved, or where a machine did not prove a claim with premises because a section now states other propositions. Git's hook alone revises a repository's commit.

## A repository

A repository enters the store as one claim: the commit at a branch's tip, whose statement is the bytes git hashes for that commit. The person writes the first one when setting the repository up, and git's hook writes each later one as a revision, so the agent writes none and finds the claim by its id:

| The repository uses | The claim's id is what this prints |
|---|---|
| SHA-256 | `git -C <folder> rev-parse <branch>` |
| SHA-1 | `{ printf 'commit %s\0' "$(git -C <folder> cat-file -s <branch>)"; git -C <folder> cat-file commit <branch>; } \| shasum -a 256` |

`git -C <folder> rev-parse --show-object-format` prints which the repository uses, and `query {id: "<id>"}` returns the claim. Where the store holds no claim with that id, the repository is not set up or the store is behind the branch: the agent tells the person so and writes no claim about the code.

A claim about the code names the repository's folder in its own words, as an absolute path between backticks, such as ``In the repository at `<folder>`, the function `run` takes a lease``. The machine `git-entails` finds the repository by that path and reads the files of the commit in the premise.

A document, in a repository or anywhere else, enters by the skill `ingest`: its bytes are one claim, its propositions are claims checked against it both ways, and a what-if reads it as accepted.

## The machines

The machines are files in the install's folder `libexec/praxis/`, and `mutate {id, machine}` takes a machine's absolute path. That folder is beside the `bin/` folder of the file that `praxis` on `PATH` resolves to, and `praxis` on `PATH` is a link where Homebrew installed it: `brew --prefix praxis` prints the install's folder there, and `realpath "$(command -v praxis)"` prints the file anywhere. The person's machine has no file, and `mutate {id, machine}` takes its hash.

| Machine | Its file | It runs on |
|---|---|---|
| `entails` | `libexec/praxis/entails` | a claim with premises, and a NOT, from the premises' statements alone |
| `solver` | `libexec/praxis/solver` | a claim with premises, and a NOT, by translating the statements into logic for the solver `z3` |
| `git-entails` | `libexec/praxis/git-entails` | a claim with premises one of which is a commit, whose other words name the repository's folder, by reading the files of that commit |
| the commit's machine | a file the person made from `libexec/praxis/git-commit` and a key's id | a commit, from the commit's signature; the person assigns it when setting the repository up, and the agent does not |
| `oracle` | `libexec/praxis/oracle` | a claim with no premises, from its statement alone; it does not prove what it cannot tell |
| the person's machine | none: the hash in each reply's first line | any claim, by showing the claim to the person at a terminal and asking |

An assignment to a machine that the person's tag does not trust is written, and the reply says so and gives the `praxis trust` command. `praxis work` runs that machine only once the person has run that command, and the agent's report gives it to the person.
