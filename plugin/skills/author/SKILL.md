---
name: author
description: Write claims and assignments into a Praxis store as its author, through the Praxis MCP server's query and mutate tools. Use when the person asks to put a claim they act on into Praxis, to break a claim into premises, to bring a repository's code or a document into a store, or to hydrate a store.
---

# The author's loop

An author writes claims and assignments and accepts nothing: a claim it writes is accepted only when a machine assigned to it accepts it, or when it follows from accepted claims. The author works backward from the claim the person acts on, writes premises that give it, and assigns each claim a machine that can judge it, so the claims that no machine has accepted are the work still to do. A worker does that work, and the person starts the worker with `praxis work`. `mutate` has no act that runs a machine or changes what a tag trusts.

```mermaid
flowchart TD
  T["1. Take a claim that is not accepted"]
  S["2. Search the store for it and for claims that give it"]
  P["3. Write premises, the claim with premises, and its assignment"]
  E["4. Take each premise"]
  N["5. Write a NOT where claims cannot all stand"]
  T --> S --> P --> E --> N
  E -- "a premise that no machine judges yet" --> T
```

## The loop

1. Take a claim that is not accepted. The first is the claim the person acts on, in the person's words. Write it with `mutate {statement}`, whether or not it joins a claim the store holds.
2. Search the store for a claim that states it, with `query {q: "(match \"<words>\")"}`, and for the claims that give it, with `query {q: "(image (converse conclusion) \"px-N\")"}`.
   - Where a claim states it in other words, write a claim with premises each way, `{premises: [a], conclusion: b}` and `{premises: [b], conclusion: a}`, which state that the two are equivalent.
   - Where claims already give it, take their premises at step 4 before proposing others.
3. Propose premises that together give the claim. Write each premise with `mutate {statement}`, write the claim with premises with `mutate {premises: [...], conclusion: "px-N"}`, and assign it a machine with `mutate {id, machine}`.
4. Take each premise in turn:
   - A claim the store holds is named by its px-N.
   - A proposition about a repository's code is the conclusion of a claim with premises whose one premise is the repository's commit claim, and git's machine is assigned to that claim with premises.
   - A statement that only the person can judge is assigned to the person's machine with `mutate {id, machine}`, where `machine` is the hash that each reply's first line gives after "your machine is". The person judges it with `praxis work` in a terminal.
   - Any other premise is not accepted, and step 1 takes it.
5. Where a claim just written cannot stand with claims the store holds, write the NOT of them with `mutate {premises: [...]}` and assign `follows` to it.

The loop ends when each premise it wrote is a claim the store held, a claim about a source, or a statement assigned to the person's machine. The author then reports the claims it wrote, the ones still not accepted, and the ones the person is to judge.

## A statement

A machine reads a claim's statements and nothing else, so a statement names each thing it speaks of and is read with no other text. A statement states one proposition. A statement that can become untrue names what pins it, such as a commit, and never a time.

Every claim with no premises that the loop writes, other than the claim the person acts on, joins the claims the store holds: as a premise of a claim with premises, which is AND; as the premise of a second claim with the same conclusion, which is OR; or under a NOT. A claim that joins in none of these ways is not written.

The author writes a revision, `mutate` with `supersedes`, only where the person says what moved, or where a machine rejected a claim with premises because a section now states other propositions. Git's hook alone revises a repository's commit claim.

## A repository

A repository enters the store as one claim, `<branch> of <repository> has reached commit <hash>`, where `<repository>` is what `git -C <folder> rev-parse --path-format=absolute --git-common-dir` prints and `<hash>` is what `git -C <folder> rev-parse <branch>` prints. Before writing one, the author searches with `query {q: "(intersect current (match \"<branch> of <repository> has reached commit\"))"}` and names the claim the store holds, since git's hook revises that claim when the branch moves. The author writes a new one only where the store holds none, and assigns git's machine to it.

A document in a repository, such as SPEC.md, enters one section at a time. The claim the person acts on is `What the section "<heading>" of <file> says is so`. Its premises are the repository's commit claim and each proposition the section states, each a statement of its own. Git's machine is assigned to it: the machine reads the file at that commit and judges whether those propositions are what the section states. Step 1 then takes each proposition.

## The machines

The machines are files in the install's folder `libexec/praxis/`, and `mutate {id, machine}` takes a machine's absolute path. That folder is beside the `bin/` folder of the file that `praxis` on `PATH` resolves to, and `praxis` on `PATH` is a link where Homebrew installed it: `brew --prefix praxis` prints the install's folder there, and `realpath "$(command -v praxis)"` prints the file anywhere. The person's machine has no file, and `mutate {id, machine}` takes its hash.

| Machine | Its file | It judges |
|---|---|---|
| `follows` | `libexec/praxis/follows` | a claim with premises, and a NOT, from the premises' statements alone |
| git's machine | `libexec/praxis/git` | a repository's commit claim, and a claim with premises that names one commit claim, by reading the files of that commit |
| a command machine | a copy of `libexec/praxis/command` whose last line is `command: <command>` | a claim with premises whose one premise is a commit claim, by running its command in the files of that commit; exit 0 accepts |
| `oracle` | `libexec/praxis/oracle` | a claim with no premises, from its statement alone; it rejects what it cannot tell |
| the person's machine | none: the hash in each reply's first line | any claim, by showing the claim to the person at a terminal and asking |

A command machine runs its command on the worker's computer, so the author makes one only for a command the person names. An assignment to a machine that the person's tag does not trust is written, and the reply says so and gives the `praxis trust` command. A worker runs that machine only once the person has run that command, and the author's report gives it to the person.
