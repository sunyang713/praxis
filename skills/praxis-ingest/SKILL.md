---
name: praxis-ingest
description: Ingest a document into a Praxis store, so that its contradictions, with itself and with the store, appear. The document's bytes become one claim, the propositions it states become claims checked against it both ways, the propositions are checked against the store's claims by one NOT and, where the person chooses, pair by pair, and a what-if reads the document as accepted. Use when the person hands over a document, a design doc, a wiki page, notes, or any file of prose.
---

# Ingesting a document

A document describes a world outside itself, so reading the document proves only that the document states a proposition, and never the proposition itself. Write the document's bytes as one claim, which states that what the document says is so; the claim reads not accepted in the person's own named view until a key that the named view trusts signs exit 0 on it. Write each proposition that the document states as a claim of its own, check each against the document, and check that the propositions together state all of the document. Then check the propositions against the claims in the store: first by one NOT over all of them, halved to the claims that conflict, and then, where the person chooses the thorough check, pair by pair. Read the document under a what-if: sign exit 0 on the document's claim with the what-if key, a key that only the named view `what-if` trusts, so the document's contradictions, with itself and with the store, appear in the named view `what-if`. Write every other claim with the person's key, `me`. Each such claim is accepted in every view that trusts the person's key, so the person's own named view and the named view `what-if` accept each proposition, each claim with premises, and each NOT when the ingest writes it. The named view `search` trusts the key of `solver` alone and accepts a NOT only on that machine's proof.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Run each step as one command. Where your shell takes a description of a command, describe what the step does in the person's words, such as "Check whether px-2, px-3, and px-5 can all be true". Write no script file.
- The tool `work` answers with one line for each run, and each machine's trace under a line `trace of` and the run. Read a trace only where a step asks for a machine's reasons, and state the reasons in a sentence of your own.
- Before a step that runs machines, say in one sentence what the step checks. After it, say in one sentence what the step found.

```mermaid
flowchart LR
  D["the document's bytes: one claim, signed with the what-if key"]
  P1["proposition 1"]
  P2["proposition 2"]
  B(["{every proposition} ⇒ the document"])
  C["a claim in the store"]
  N(["NOT {proposition 2, the claim}"])
  D -->|"{document} ⇒ proposition"| P1
  D -->|"{document} ⇒ proposition"| P2
  P1 --> B
  P2 --> B
  B --> D
  P2 --> N
  C --> N
```

## The machines

The machines are files in the folder that `praxis help --machines` prints. In each command, `<solver>` stands for the path of the file of that name there. The same folder has the strategy program `level`, which needs no model and writes the claims of a level; `<level>` stands for its path. Proposing a document's propositions needs a model, and you do it.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, by asking a model about the statements alone |
| `solver` | the same claims, by having a model translate the statements into logic and asking the solver `z3`; its trace lists the statements of `z3`'s unsat core, a set of statements that cannot all be true together |

The skill `praxis-work` sets up the named view `what-if`, which trusts the keys of `git-entails` and `entails` and assigns each the claims of its form, so the tool `work {view: "what-if"}` runs each on the needed claims that its query selects. `solver` is the machine of the named view `search`, which the section on the search sets up, and `work {view: "search", query: ["<claim>"]}` runs `solver` on one claim.

## The keys

An ingest signs with two private keys of the store's folder. The what-if key, the private key named `what-if`, signs exit 0 on the document, and only the named view `what-if` trusts it. The person's key, `me`, writes every other claim of the ingest, so each of those claims is accepted in every view that trusts the person's key, the person's own named view and the named view `what-if` among them. A machine that does not prove such a claim leaves it contested in those views and still accepted. A view that does not trust the person's key, such as the named view `search`, accepts such a claim only where a key that the view trusts signs exit 0 on the claim or where the claim is derived. If the tool `key {public: true, name: "what-if"}` answers with an error because the store's folder has no file `.praxis/keys/what-if`, make the key with `key {name: "what-if"}`. In the commands, `<what-if key>` stands for the 64 digits that `key {public: true, name: "what-if"}` answers with.

## The steps

Praxis has two MCP servers: `praxis mcp` has one tool for each command of the top level of `praxis`, and `praxis view mcp` has one tool for each command under `praxis view`, which are `trust`, `aside`, `goal`, `assign`, `machine`, and `name`. A tool has its command's word and arguments, and a tool of `praxis mcp` signs with the session's key, `me`. Run in a shell, in the folder whose store the person uses, the commands that name a key, which are `praxis claim --key`, and the program `level`. Call the tool of the command's name for every other step.

1. Write the document's claim from its bytes with the what-if key: `praxis claim --key what-if < <file>`, which signs exit 0 on the claim and prints the claim's id. For a later version of a file that is in the store, take the steps of the section on a later version after these.
2. Read the document, and write each proposition that it states as a claim: `praxis claim --key me "<proposition>"`. Write each proposition to stand alone: name each thing that the proposition speaks of, so that a reader with no other text understands it, and state one thing in each. Write every proposition that the document states, and only those.
3. For each proposition, write the claim with premises `{document} ⇒ proposition`, which states that the document states the proposition:
   ```sh
   praxis claim --key me --premise <document> --conclusion <proposition>
   ```
   Then list the document and its propositions with their numbers, and name each by its number from here on:
   ```text
   query {query: "(union \"<document>\" (image conclusion (image (converse premise) \"<document>\")))"}
   ```
4. Write the claim with premises `{every proposition} ⇒ document`, which states that the propositions together state all that the document states:
   ```sh
   praxis claim --key me --premise <proposition 1> --premise <proposition 2> ... --conclusion <document>
   ```
5. Read the document under a what-if. If the skill `praxis-work` has not set up the named view `what-if`, take its steps for the first session now. Then take step 2 of the skill `praxis-what-if`, which asks the person to make the named view `what-if` trust the what-if key, with which step 1 signed exit 0 on the document's claim. The named view `what-if` reads the document as accepted, and the person's own named view, which does not trust the what-if key, reads the document as not accepted.
6. Make the propositions goals of the named view `what-if`, and run the work there:
   ```text
   goal {view: "what-if", claim: ["<proposition 1>", "<proposition 2>", ...]}
   work {view: "what-if"}
   ```
   The goals need each proposition, the claim that concludes it from the document, the document, and the claim of step 4, so the machines check each proposition against the document, and the propositions together against the document.
7. Correct the propositions:
   - If a machine did not prove a claim `{document} ⇒ proposition`, the document does not state that proposition as written. Take the proposition out of the goals, with `goal {view: "what-if", remove: true, claim: ["<proposition>"]}`, write what the document states as a new proposition, as in steps 2 and 3, and make it a goal. The earlier proposition and its claim stay in the store, accepted in each view that trusts the person's key, and the claim is contested there.
   - If the claim of step 4 is not proved, read its trace in the answer of the tool `work`, under the line `trace of` and the claim's number, which lists what the propositions leave out. Write each proposition that the trace lists, as in steps 2 and 3, and write the claim of step 4 again with every proposition.
   - Then run step 6 again. Stop correcting when every claim of steps 3 and 4 is proved, or when a proposition stays not proved after one correction.
8. Check the propositions against the store by one NOT, as the section on the search describes it.
9. Ask the person whether to set each proposition against the store pair by pair, as the section on setting a claim against the store pair by pair describes it. Say what it costs and what it finds that the search does not.
10. Read the result, and report it, as the section on reading the result describes it.

## Setting a claim against the store pair by pair

The pair-by-pair check is the thorough one, level 2. For a pair of claims P and C, it writes three claims, which find what P implies, what implies P, and a conflict of the two that a machine can miss in a NOT of many claims:

```text
C ──► ({C}, P) ──► P          C implies P
P ──► ({P}, C) ──► C          P implies C
P ──┐
    ├──► ({P, C}, none)       P and C are not both true
C ──┘
```

The claims that a machine proves are how P joins C, and if a machine proves none of the three, P and C share nothing. The program `level` writes them for every pair of claims with no premises, the documents among them, since a level reads no type of claim. A claim already in the store writes nothing, so the pairs written before are not written again, and a new proposition in a store of n such claims takes three claims and three runs for each of its n pairs, at about five seconds a run. Write the claims after the search, and run them in the background, as your shell allows, while the person goes on.

1. List the pairs that lack a claim, and tell the person their count: `<level> --view what-if --check 2 | wc -l`.
2. Write the pairs' claims, and make each claim that `level` writes a goal of the named view `what-if`:
   ```sh
   <level> --key me --view what-if 2
   ```
   `level` prints the id of each claim it writes. Where it prints an id, call `goal {view: "what-if", claim: [<each id>]}`.
3. Call `work {view: "what-if"}`, and read its answer when it ends. The named view `what-if` trusts the person's key, so it accepts each pair's three claims when `level` writes them, and reads the two claims of each pair, where it accepts both, as in a contradiction before a machine runs. The answer of `work` names each NOT that a machine proved, and a NOT that a machine did not prove is contested in the named view `what-if`. To check a proved NOT a second way, run `solver` on it, once the section on the search has set up the named view `search`: `work {view: "search", query: ["<the NOT>"]}`. If `entails` proves a NOT and `solver` does not, the two machines disagree, and the two machines' traces state each machine's reasons.

## The search

The search is the fast check of the propositions against the store: one NOT over the propositions and the store's claims, two runs when nothing conflicts. A NOT of three or more claims also states what no NOT of two states: claims that cannot all be true though every two of them can. Write one NOT over many claims, and, if a machine proves it, halve its premises until no premise can be left out. The search finds conflicts only, and a machine handed many claims can miss a conflict that it proves in a pair. The person's key writes each NOT of the search, so every view that trusts that key, the person's own named view and the named view `what-if` among them, accepts the NOT at once and reads its accepted premises as in a contradiction, whether or not a machine proved the NOT. Read each check in the named view `search`, which trusts the key of `solver` alone. Run the machines of the named view `what-if` only on the minimal NOT that the search finds, a NOT from which no claim can be left out.

1. A named view is a file in its store's folder, so each store has a named view `search` of its own. If the store's folder has no file `.praxis/views/search`, add `solver` to the named view `search`, which makes the machine's key:
   ```text
   machine {view: "search", program: "<solver>"}
   ```
   The tool answers with the named view's lines, and the line `machine KEY HASH` gives the key of `solver`. Assign the machine the claims with premises, naming the machine by its program, with `assign {view: "search", key: ["<solver>"], query: "(image (converse premise) *)"}`, and ask the person with the tool `trust` of `praxis view mcp` to trust that key there: `trust {view: "search", key: ["<solver>"]}`. The named view `search` trusts no other key, so it accepts a NOT exactly when `solver` proved the NOT.
2. To check a set of claims X, write the NOT of X with the person's key in a shell, which prints the NOT's id, then run `solver` on the NOT, and read whether the NOT is accepted in the named view `search`:
   ```text
   praxis claim --key me --premise <x1> --premise <x2> ...
   work {view: "search", query: ["\"<the NOT's id>\""]}
   query {view: "search", query: "(intersect accepted \"<the NOT's id>\")"}
   ```
   Name each claim of X by its number, and describe the command as a check of those numbers. The check passes when the tool `query` answers with the NOT's line, as it does once `solver` proves the NOT. The same claims make the same NOT, so for a set checked before, or for a pair whose NOT you wrote while setting a claim against the store, make the last call alone with the NOT's number.
3. Take as the search's claims every proposition of the document, and every claim with no premises that the named view `what-if` reads as accepted, other than the documents, which are the claims that the what-if key signed:
   ```text
   query {view: "what-if", query: "(intersect accepted (minus (minus * (image (converse premise) *)) (image (converse accept) \"<what-if key>\")))"}
   ```
   Leave out one claim of each NOT that an answer of the tool `work` reports as proved, whether a pair's NOT or a NOT that an earlier search found, since that conflict is already found.
4. Check the search's claims. If the check does not pass, end the search.
5. If `solver` proved the NOT, its trace in the answer of the tool `work` lists the statements of `z3`'s unsat core, which cannot all be true together. Check exactly the claims whose statements the trace lists. If that check passes, those claims are the claims to halve; otherwise, all of the search's claims are.
6. Halve the claims to halve, as the section on halving describes it, into a minimal NOT.
7. Make that NOT a goal of the named view `what-if`, and run the work there, which runs `entails` on the NOT:
   ```text
   goal {view: "what-if", claim: ["<the NOT>"]}
   work {view: "what-if"}
   ```
   The named view `what-if` reads the accepted claims of the minimal NOT as in a contradiction from the time the NOT is written. Where `entails` proves the NOT, a machine's proof stands behind that contradiction, and where `entails` does not prove it, the NOT is contested there.
8. To find the next conflict, leave out one claim of that NOT, and go to step 4 with the claims left.

### Halving

Halving is Junker's QuickXplain. `find(B, C)` returns the claims of C that, with the claims B, make a NOT from which no claim can be left out. Check the NOT of B alone only where the step that called `find` added claims to B.

1. If the caller added claims to B and the check of B passes, return no claims.
2. If C contains one claim, return that claim.
3. Split C into a first half C1 and a second half C2.
4. Let D2 be `find(B and C1, C2)`, which has added C1 to B.
5. Let D1 be `find(B and D2, C1)`, which has added D2 to B.
6. Return D1 and D2.

`find(no claims, the claims to halve)` returns the claims of a minimal NOT. Make each check as step 2 of the search describes it, and keep the calls in your own notes in the order that you make them: each call makes at most one check, and a NOT of k claims among n takes at most 2k·log₂(n/k) + 2k checks.

## A later version

A later version of a file is another claim, since a claim's id is the SHA-256 of its bytes, and the store records no order between the two versions. Take steps 1 to 6 for the later version, and name each proposition that it still states by the number that the proposition has: writing a claim already in the store returns that claim. A proposition that the later version drops gets no claim `{later version} ⇒ proposition`, so take it out of the goals. To stop reading the earlier version as accepted in the named view `what-if`, ask the person to set its claim aside there, with the tool `aside` of `praxis view mcp`: `aside {view: "what-if", claim: ["<earlier version>"]}`.

## Reading the result

| To read | Call |
|---|---|
| What the what-if makes worse: each claim newly in a contradiction, with its NOT and its provenance down to the document | `diff {with: "what-if"}` |
| The claims in a contradiction in the named view `what-if` | `query {view: "what-if", query: "contradiction"}` |
| What a proposition joins | `query {view: "what-if", query: "(intersect accepted (image (converse premise) \"<proposition>\"))"}` |
| Where two machines disagree | `query {view: "what-if", query: "contested"}` |
| The work left | `query {view: "what-if", query: "work-left"}` |
| What a machine ran on and did not prove | `query {view: "what-if", query: "(intersect (minus * accepted) (image (converse reject) (image reject *)))"}` |

The named view `what-if` trusts the person's key, so `contradiction` and `diff` also list the claims under each NOT that the ingest wrote and that no machine proved. Report as a contradiction only the claims of a NOT that an answer of the tool `work` reports as proved.

Start `praxis wui` in a shell, in the background, as your shell allows: the web interface has no tool. Its first line names the address of the page, and the document is in focus at that address with `&focus=<the document's number>&hood=1` appended. The page shows the document's claim in the graph of the store, the propositions that rest on it with the state of each, and the NOTs that name a proposition as a premise.

Report to the person in this order, one short line for each item:

1. Each contradiction: its claims, each by its number and its words, and the machines that proved its NOT.
2. Each contested NOT: its claims, and each machine's reason, from its trace, in a sentence of your own.
3. Each proposition that the document's check did not prove, and what the document states in its place.
4. What each proposition implies, or is implied by, among the store's claims, where the pair-by-pair check ran.
5. The work left, in one sentence.
6. The address of the document's page.

Read not accepted as work to do, and never as false: a claim that no machine proved stays work to do, and the claims of a pair that no machine joins share nothing.
