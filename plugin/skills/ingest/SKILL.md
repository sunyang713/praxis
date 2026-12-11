---
name: ingest
description: Ingest a document into a Praxis store, so that its contradictions, with itself and with the store, appear. The document's bytes become one claim, the propositions it states become claims checked against it both ways, the propositions are checked against the store's claims by one NOT and, where the person chooses, pair by pair, and a what-if reads the document as accepted. Use when the person hands over a document, a design doc, a wiki page, notes, or any file of prose.
---

# Ingesting a document

A document describes a world outside itself, so reading the document proves only that the document states a proposition, and never the proposition itself. Write the document's bytes as one claim, which states that what the document says is so; the claim reads not accepted in the person's own named view until a machine of that named view proves it. Write each proposition that the document states as a claim of its own, check each against the document, and check that the propositions together state all of the document. Then check the propositions against the claims in the store: first by one NOT over all of them, halved to the claims that conflict, and then, where the person chooses the thorough check, pair by pair. Read the document under a what-if: the what-if machine, which proves every claim it runs on, is assigned to the document's claim, so the document's contradictions, with itself and with the store, appear in the named view `what-if`, and the person's own named view shows none of them.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Run each step as one command. Where your shell takes a description of a command, describe what the step does in the person's words, such as "Check whether px-2, px-3, and px-5 can all be true". Write no script file.
- `praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where a step asks for a machine's reasons. Give the reasons in a sentence of your own.
- Before a step that runs machines, say in one sentence what the step checks. After it, say in one sentence what the step found.

```mermaid
flowchart LR
  D["the document's bytes: one claim, assigned to the what-if machine"]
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

The machines are files in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. In each command, `<entails>`, `<solver>`, and `<what-if>` stand for the paths of the files of those names there. The same folder has two strategy programs, which need no model: `level` writes the claims of a level, and `build-again` writes the claims built again after a revision. `<level>` and `<build-again>` stand for their paths. Proposing a document's propositions needs a model, and you do it.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, by asking a model about the statements alone |
| `solver` | the same claims, by having a model translate the statements into logic and asking the solver `z3`; its trace lists the statements of `z3`'s unsat core, a set of statements that cannot all be true together |
| `what-if` | every claim it runs on, reading nothing |

## The steps

Run each command of the steps in a shell, in the folder whose store the person uses.

1. If an earlier version of the file is in the store, take the steps of the section on a later version in place of these. Otherwise, write the document's claim from its bytes: `praxis claim < <file>`, which prints the claim's id.
2. Read the document, and write each proposition that it states as a claim: `praxis claim "<proposition>"`. Write each proposition to stand alone: name each thing that the proposition speaks of, so that a reader with no other text understands it, and state one thing in each. Write every proposition that the document states, and only those.
3. For each proposition, write the claim with premises `{document} ⇒ proposition`, which states that the document states the proposition, and assign `entails` to that claim:
   ```sh
   praxis claim --premise <document> --conclusion <proposition>
   praxis assign <that claim> <entails>
   ```
   Then list the document and its propositions with their numbers, and name each by its number from here on:
   ```sh
   praxis query '(union "<document>" (image conclusion (image (converse premise) "<document>")))'
   ```
4. Write the claim with premises `{every proposition} ⇒ document`, which states that the propositions together state all that the document states, and assign `entails` to that claim:
   ```sh
   praxis claim --premise <proposition 1> --premise <proposition 2> ... --conclusion <document>
   praxis assign <that claim> <entails>
   ```
5. Read the document under a what-if: assign the what-if machine to the document's claim with `praxis assign <document> <what-if>`. If the skill `work` has not set up the named view `what-if`, add the machines to it with the Praxis tool `trust`, `trust {view: "what-if", trust: ["<what-if>", "<entails>", "<solver>"]}`, which asks the person and changes the named view only when the person accepts. The named view `what-if` reads the document as accepted, and the person's own named view, which leaves the what-if machine out, reads the document as not accepted.
6. Run the work on the document and its checks in the named view `what-if`:
   ```sh
   praxis work --view what-if '(union "<document>" (union (image (converse premise) "<document>") (image (converse conclusion) "<document>")))' 2>>/tmp/praxis-traces
   ```
   The what-if machine proves the document's claim first, and the checks that the proof makes ready run in the same pass: the machines check each proposition against the document, and the propositions together against the document. The query leaves out the pairs' claims of an earlier document, which may still wait to run.
7. Correct the propositions:
   - If a machine did not prove a claim `{document} ⇒ proposition`, the document does not state that proposition as written. Write what the document states as a claim, with `praxis claim "<proposition>"`, which prints its id, and revise the proposition with it, with `praxis revise <its id> --revises <proposition>`, which builds no claim again. Then build again each claim that names the proposition, with the revision in its place, and write each claim built again as a revision of the claim it was built from, so that every assignment of that claim applies to it: `<build-again> --view keys claiming && <build-again> --view keys revising`. `keys` is a name with no file in `~/.config/praxis/views/`, which has the person's key and the person's own machine; `build-again` reads with a named view whose machines accepted nothing, and exits 2, writing nothing, when a claim is accepted in the named view it reads.
   - If the claim of step 4 is not proved, read its trace in `/tmp/praxis-traces`, under the line `trace of` and the claim's number, which lists what the propositions leave out. Write each proposition that the trace lists, as in steps 2 and 3, write the claim of step 4 again with every proposition, `praxis claim --premise ... --conclusion <document>`, which prints its id, and revise the earlier claim with it: `praxis revise <its id> --revises <earlier claim>`.
   - Then run step 6 again. Stop correcting when every claim of steps 3 and 4 is proved, or when a proposition stays not proved after one revision.
8. Check the propositions against the store by one NOT, as the section on the search gives it.
9. Ask the person whether to set each proposition against the store pair by pair, as the section on setting a claim against the store pair by pair gives it. Say what it costs and what it finds that the search does not.
10. Read the result, and report it, as the section on reading the result gives it.

## Setting a claim against the store pair by pair

The pair-by-pair check is the thorough one, level 2. For a pair of claims P and C, it writes three claims, which find what P gives, what gives P, and a conflict of the two that a machine can miss in a NOT of many claims:

```text
C ──► ({C}, P) ──► P          C gives P
P ──► ({P}, C) ──► C          P gives C
P ──┐
    ├──► ({P, C}, none)       P and C are not both true
C ──┘
```

The claims that a machine proves are how P joins C, and if a machine proves none of the three, P and C share nothing. The program `level` writes them for every pair of current claims with no premises, the documents among them, since a level reads no type of claim. A claim already in the store writes nothing, so the pairs written before are not written again, and a new proposition in a store of n such claims takes three claims and four runs for each of its n pairs, at about five seconds a run: about 100 minutes for 300 claims. Write the claims after the search, and run them in the background, as your shell allows, while the person goes on.

1. List the pairs that lack a claim, and tell the person their count: `<level> --view what-if --check 2 | wc -l`. The command reads the current claims in the named view `what-if`.
2. Write the pairs' claims, and assign machines to each claim that `level` writes: `entails` to each, and `solver` too to each NOT. Assigning is a loop of its own, after the claims are written:
   ```sh
   for c in $(<level> --view what-if 2); do
     praxis assign "$c" <entails> >/dev/null &&
       if [ -n "$(praxis query "(minus \"$c\" (image (converse conclusion) *))")" ]; then praxis assign "$c" <solver> >/dev/null; fi || exit 1
   done
   ```
   `level` prints the id of each claim it writes, and the query prints the claim when it has no conclusion, a NOT.
3. Run `praxis work --view what-if 2>>/tmp/praxis-traces` in the background, and read its output when it ends. A NOT of a pair that a machine proves puts both claims in a contradiction in the named view `what-if`. If `entails` proves a NOT and `solver` does not, the NOT is contested, a claim with an accept and a reject, and the two machines' traces give each machine's reasons.

## The search

The search is the fast check of the propositions against the store: one NOT over the propositions and the store's claims, two runs when nothing conflicts. A NOT of three or more claims also states what no NOT of two states: claims that cannot all be true though every two of them can. Write one NOT over many claims, and, if a machine proves it, halve its premises until no premise can be left out. The search finds conflicts only, and a machine handed many claims can miss a conflict that it proves in a pair. A NOT proved over many claims would put every one of them in a contradiction, so assign and work the search's NOTs under a key kept for the search, which only the named view `search` has. Assign under the person's key only the minimal NOT that the search finds, a NOT from which no claim can be left out.

1. If `~/.config/praxis/search-key` is not a file, make the search's key and named view, once for the person's home, beside the person's named views and outside every project folder:
   ```sh
   mkdir -p ~/.config/praxis && ssh-keygen -q -t ed25519 -N '' -C 'praxis search' -f ~/.config/praxis/search-key
   ```
   Then ask the person with the tool `trust`: `trust {view: "search", trust: ["<what-if>", "<entails>", "<solver>", "<home>/.config/praxis/search-key.pub"]}`, with `<home>` the person's home folder. The named view starts with the person's key and machine, so it reads the document as the named view `what-if` does, and reads the search's NOTs besides.
2. To check a set of claims X, write the NOT of X under the search's key, assign both machines to it, run them, and read whether the NOT is accepted in the named view `search`, all in one command:
   ```sh
   not=$(praxis claim --key ~/.config/praxis/search-key --premise <x1> --premise <x2> ...) &&
     praxis assign --key ~/.config/praxis/search-key "$not" <solver> >/dev/null &&
     praxis assign --key ~/.config/praxis/search-key "$not" <entails> >/dev/null &&
     praxis work --key ~/.config/praxis/search-key --view search "\"$not\"" >/dev/null 2>>/tmp/praxis-traces &&
     praxis query --view search "(intersect accepted \"$not\")"
   ```
   Name each claim of X by its number, and describe the command as a check of those numbers. The check passes when the command prints the NOT, as it does once either machine proves the NOT. The same claims make the same NOT, so for a set checked before, or for a pair whose NOT you wrote while setting a claim against the store, run the last line alone with the NOT's number.
3. Take as the search's claims every proposition of the document, and every current claim with no premises that the named view `what-if` reads as accepted, other than the documents, which are the claims assigned to the what-if machine. Put the what-if machine's hash, which the first command prints, in place of `<what-if hash>`:
   ```sh
   shasum -a 256 <what-if>
   praxis query --view what-if '(intersect accepted (minus (minus current (image (converse premise) *)) (image (converse assignment) "<what-if hash>")))'
   ```
   Leave out one claim of each NOT that a machine has proved under the person's key, whether a pair's NOT or a NOT that an earlier search found, since that conflict is already found.
4. Check the search's claims. If the check does not pass, end the search.
5. If `solver` proved the NOT, its trace in `/tmp/praxis-traces` lists the statements of `z3`'s unsat core, which cannot all be true together. Check exactly the claims whose statements the trace lists. If that check passes, those claims are the claims to halve; otherwise, all of the search's claims are.
6. Halve the claims to halve, as the section on halving gives it, into a minimal NOT.
7. Assign that NOT under the person's key, and run its machines:
   ```sh
   praxis assign <the NOT> <solver> && praxis assign <the NOT> <entails> && praxis work --view what-if '"<the NOT>"' 2>>/tmp/praxis-traces
   ```
   Once a machine proves the minimal NOT, its claims are in a contradiction in the named view `what-if`.
8. To find the next conflict, leave out one claim of that NOT, and go to step 4 with the claims left.

### Halving

Halving is Junker's QuickXplain. `find(B, C)` returns the claims of C that, with the claims B, make a NOT from which no claim can be left out. Check the NOT of B alone only where the step that called `find` added claims to B.

1. If the caller added claims to B and the check of B passes, return no claims.
2. If C contains one claim, return that claim.
3. Split C into a first half C1 and a second half C2.
4. Let D2 be `find(B and C1, C2)`, which has added C1 to B.
5. Let D1 be `find(B and D2, C1)`, which has added D2 to B.
6. Return D1 and D2.

`find(no claims, the claims to halve)` returns the claims of a minimal NOT. Make each check as its own command, as step 2 of the search gives it, and keep the calls in your own notes in the order that you make them: each call makes at most one check, and a NOT of k claims among n takes at most 2k·log₂(n/k) + 2k checks.

## A later version

A claim's id is the SHA-256 of its bytes, so name the earlier version of a file by the id that step 1 printed, or by the hash of the earlier bytes, such as `git show <commit>:<path> | shasum -a 256` for a file in a repository.

1. Write the later bytes as a claim, revise the earlier bytes with it, then build again each claim that names the earlier version, and write each claim built again as a revision of the claim it was built from:
   ```sh
   later=$(praxis claim < <file>) &&
     praxis revise "$later" --revises <earlier id> &&
     <build-again> --view keys claiming && <build-again> --view keys revising
   ```
   `praxis revise` builds no claim again, and `build-again` does: each claim `{document} ⇒ proposition` is built again with the later version as its premise, and the claim of step 4 with the later version as its conclusion. By each `revise` that `build-again revising` writes, the assignment to `entails` of the claim it was built from applies to the claim built again, as the what-if machine's assignment applies to the later version. `keys` is a name with no file in `~/.config/praxis/views/`, which has the person's key and the person's own machine; `build-again` reads with a named view whose machines accepted nothing, and exits 2, writing nothing, when a claim is accepted in the named view it reads.
2. Run `praxis work --view what-if '(union "<later id>" (union (image (converse premise) "<later id>") (image (converse conclusion) "<later id>")))' 2>>/tmp/praxis-traces`. The machines check each proposition again against the later version, and the claim of a proposition that the later version drops is not proved.
3. Where the later version states more than the propositions do, a machine does not prove the claim of step 4 built again. Write the propositions that the later version adds, as in steps 2 and 3, and write the claim of step 4 for the later version, with every proposition that the later version states.

## Reading the result

| To read | Command |
|---|---|
| What the what-if makes worse: each claim newly in a contradiction, with its NOT and its provenance down to the document | `praxis diff --with what-if` |
| The claims in a contradiction in the named view `what-if` | `praxis query --view what-if contradiction` |
| What a proposition joins | `praxis query --view what-if '(intersect accepted (image (converse premise) "<proposition>"))'` |
| Where two machines disagree | `praxis query --view what-if contested` |
| The work still to do: claims that are not accepted and have no reject | `praxis query --view what-if '(minus (minus current accepted) (image (converse reject) (image reject *)))'` |
| What a machine ran on and did not prove | `praxis query --view what-if '(intersect (minus current accepted) (image (converse reject) (image reject *)))'` |

Start `praxis wui` in the background, as your shell allows. Its first line names the address of the page, and the document's page is that address followed by `source/<the document's number>?view=what-if`. The page shows the document beside its propositions, each with whether a machine proved that the document states it, and the NOTs that it is under.

Report to the person in this order, one short line for each item:

1. Each contradiction: its claims, each by its number and its words, and the machines that proved its NOT.
2. Each contested NOT: its claims, and each machine's reason, from its trace, in a sentence of your own.
3. Each proposition that the document's check did not prove, and what the document states in its place.
4. What each proposition gives, or is given by, among the store's claims, where the pair-by-pair check ran.
5. The work still to do, in one sentence.
6. The address of the document's page.

Read not accepted as work still to do, and never as false: a claim that no machine proved stays work to do, and the claims of a pair that no machine joins share nothing.
