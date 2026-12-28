---
name: praxis-write
description: Write claims to a Praxis store with the tools of Praxis's two MCP servers, make the person's claim a goal, and correct a claim that is wrong. Use when the person asks to put a claim of their own into Praxis, when the session learns or decides something worth keeping, to break a claim into premises, to correct a claim, or to bring a repository's code into a store.
---

# The loop of claiming

You write for the person. The MCP server `praxis mcp` signs each claim that you write with the person's key, the private key named `me` in the store's folder, and writing a claim is signing exit 0 on it. A claim that you write therefore reads as accepted in each named view that trusts that key, the person's own among them, so write a statement as the person states it. Any other reader accepts the claim only when a key that the reader trusts signs exit 0 on it, or when the claim is derived from accepted claims. A claim is a statement in a store, or a claim with premises, which states that its premises imply its conclusion, and a machine is a program with a key of its own: the program runs on a claim and proves the claim or does not, and the machine's key signs the run's exit. Work backward from the person's own claim: write premises that imply the claim, and make the claim a goal, so that the claims that no machine has proved are the work left. Praxis has two MCP servers: `praxis mcp` has one tool for each command of the top level of `praxis`, and `praxis view mcp` has one tool for each command under `praxis view`, which are `trust`, `aside`, `goal`, `assign`, `machine`, and `name`. A tool has its command's word, arguments, and description: the tool `claim` of `praxis mcp` writes a claim, the tool `goal` of `praxis view mcp` changes the goals, and the tool `work` of `praxis mcp` runs the machines, as the skill `praxis-work` describes.

```mermaid
flowchart TD
  T["1. Take a claim that no machine has proved"]
  S["2. Search the store for it and for claims that imply it"]
  P["3. Divide it: write premises and the claim with premises"]
  E["4. Take each premise"]
  G["5. Make the person's claim a goal"]
  T --> S --> P --> E --> G
  E -- "a premise that no machine has proved" --> T
```

## The steps

1. Take a claim that no machine has proved. The first is the person's own claim, in the person's words. Write it with `claim {statement}`, whether or not it joins a claim in the store.
2. Search the store for a claim that states it, with `query {query: "(match \"<words>\")"}`, and for the claims that imply it, with `query {query: "(image (converse conclusion) \"px-N\")"}`.
   - If a claim states it in other words, write a claim with premises each way, `claim {premise: [a], conclusion: b}` and `claim {premise: [b], conclusion: a}`, which together state that the two claims are equivalent.
   - If claims already imply it, take their premises at step 4 before you propose others.
3. Divide the claim: propose premises that together imply it, which needs a model and is yours to do. Write each premise with `claim {statement}`, and the claim with premises with `claim {premise: [...], conclusion: "px-N"}`. A fact that links the premises to the conclusion, such as "if it rains, the picnic moves", is one more premise.
4. Take each premise in turn:
   - For a claim in the store, name the claim by its px-N.
   - For a proposition about a repository's code, name the repository's folder between backticks in the proposition, and write the proposition as the conclusion of a claim with premises whose one premise is the repository's commit.
   - A statement that only the person can judge rests on the person's key, which signed exit 0 on it when you wrote it.
   - Leave any other premise for step 1 to take.
5. Make the person's own claim a goal of the session's named view, with `goal {claim: ["px-N"]}`. The goals need the claim, every claim that concludes it, those claims' premises, and so on down, with every NOT whose premises are all among them, and `query {query: "work-left"}` lists the needed claims on which an assigned machine still has to run.

The loop ends when each premise that you wrote is a claim already in the store, a claim about a source, or a statement that only the person can judge. Then run the work with the skill `praxis-work`, and report to the person the claims you wrote, the claims that a machine did not prove, and the claims that rest on the person's judgement alone, each claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and each machine by its name. Leave ids, hashes, traces, and the tools' replies out of the report.

## A statement

A machine reads a claim's statements and nothing else, so write each statement to stand alone: name each thing that the statement speaks of, so that a reader with no other text understands it, and state one proposition in each statement. Where a statement can become untrue, name the exact time or version that it is true of, such as a date, a commit's hash, or a release's number, in place of a word such as "now". Statements about two versions are two statements, and both stay true.

Each premise and each conclusion is a statement. Write `{a} ⇒ ({b} ⇒ c)` as `{a, b} ⇒ c`.

## A correction

The log only grows, so a correction is a new claim and the setting aside of the old one. Write the new claim with `claim {statement}`, and write again, with the new claim in the old claim's place, each claim with premises that named the old claim. Then ask the person to set the old claim aside, with the tool `aside` of `praxis view mcp`: `aside {claim: ["px-N"]}`. The tool asks the person and changes the named view only when the person accepts. A claim set aside is not accepted in the named view, whatever key signed exit 0 on it, and neither is a statement derived only through it. Make the claims that the correction is to prove again goals, and run the work.

To read what a correction would cost before the person sets the claim aside, ask the person to set the claim aside in a second named view, `aside {view: "trial", claim: ["px-N"]}`, and call `diff {with: "trial"}`: it answers with each claim that the second named view no longer accepts, with its cause.

## A repository

A repository enters the store as the commits at a branch's tips, each a claim whose statement is the bytes that git hashes for that commit. The person writes the first commit's claim when setting the repository up, and git's hook writes each later commit's claim. The store records no order between the commits. Find a commit's claim by its id, and leave the writing of commits' claims to the person and the hook. The id is what the command for the repository's hash prints:

| The repository uses | The command that prints the claim's id |
|---|---|
| SHA-256 | `git -C <folder> rev-parse <branch>` |
| SHA-1 | `{ printf 'commit %s\0' "$(git -C <folder> cat-file -s <branch>)"; git -C <folder> cat-file commit <branch>; } \| shasum -a 256` |

`git -C <folder> rev-parse --show-object-format` prints which hash the repository uses, and `query {query: "\"<id>\""}` answers with the claim's line. If the answer has no line for a claim with that id, the repository is not set up, or the store is behind the branch. Tell the person that the store contains no claim for the commit, and write claims about the code only once the commit's claim is in the store.

A claim about the code names the repository's folder in its own words, as an absolute path between backticks, such as ``In the repository at `<folder>`, the function `run` takes a lease``, and is the conclusion of a claim with premises whose one premise is the commit. The claim is true of that commit: at a later commit, write the claim with premises again with the later commit as its premise. The machine `git-entails` finds the repository by that path and reads the files of the commit in the premise.

A document, in a repository or anywhere else, enters by the skill `praxis-ingest`: its bytes are one claim, its propositions are claims checked against it both ways, and a what-if reads it as accepted.

## The machines

The loop of work runs each assigned machine of the named view once on each claim that the goals need and that the machine's query selects, and signs each exit with the machine's own key: 0 when the machine proved the claim, and 1 when it did not. The machines are files in the install's folder `libexec/praxis/`, beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints.

| Machine | Its file | It checks |
|---|---|---|
| `entails` | `libexec/praxis/entails` | a claim with premises, and a NOT, by asking a model about the statements alone |
| `solver` | `libexec/praxis/solver` | a claim with premises, and a NOT, by asking a model to translate the statements into logic for the solver `z3` |
| `smt-decides` | `libexec/praxis/smt-decides` | a claim with premises, and a NOT, whose statements are SMT-LIB declarations and assertions, by computing with z3 and asking no model; each statement declares every symbol that it uses, and a `;` comment on its first line gives a reader its English |
| `git-entails` | `libexec/praxis/git-entails` | a claim with premises exactly one of which is a commit and whose other statements name the repository's folder, by asking a model that reads the files of that commit |
| the commit's machine | a file the person made from `libexec/praxis/git-commit` and a key's id | a commit, from the commit's signature; the person runs it when setting the repository up |
| `oracle` | `libexec/praxis/oracle` | any claim, by asking a model about the statements alone; it proves a claim only when the model is sure |

Of the tools of `praxis view mcp`, `assign {key: ["<the machine's key>"], query: "<a query>"}` assigns a machine of a named view the claims that the query selects, the machine named by the key that its `machine` line in the named view gives, and `machine {program}` writes that line and makes the machine's key. Assigning a machine does not trust its key: an exit of a machine counts only in a named view that trusts the machine's key, so ask the person with the tool `trust` of `praxis view mcp`, `trust {key: ["<the machine's key>"]}`, which shows the person a dialog and changes the named view only when the person accepts. A statement that only the person can judge takes no machine: the person states an exit on it with the person's own key. Your session acts for the person, so when the person tells you their judgement of a claim that the person's key has not signed, sign it with the tool `sign`, which signs with that key: `sign {claim: "px-N", exit: "0"}` where the person judges the claim true, or `sign {claim: "px-N", exit: "1"}` where the person judges it not proved. Sign only the judgement that the person stated.
