---
name: ingest
description: Ingest a document into a Praxis store, so that its contradictions, with itself and with the store, appear. The document's bytes become one claim, the propositions it states become claims checked against it both ways, the propositions are checked against the store's claims by one NOT and, where the person chooses, pair by pair, and a what-if reads the document as accepted. Use when the person hands over a document, a design doc, a wiki page, notes, or any file of prose.
---

# Ingesting a document

A document describes a world outside itself, so reading the document proves only that the document states a proposition, and never the proposition itself. Write the document's bytes as one claim, which states that what the document says is so; the claim reads not accepted in the person's own tag until a machine that the tag trusts proves it. Write each proposition that the document states as a claim of its own, check each against the document, and check that the propositions together state all of the document. Then check the propositions against the claims in the store: first by one NOT over all of them, halved to the claims that conflict, and then, where the person chooses the thorough check, pair by pair. Read the document under a what-if: the what-if machine, which proves every claim it runs on, is assigned to the document's claim, so the document's contradictions, with itself and with the store, appear in the tag `what-if`, and the person's own tag shows none of them.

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

The machines are files in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. In each command, `<entails>`, `<solver>`, and `<what-if>` stand for the paths of the files of those names there.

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
4. Write the claim with premises `{every proposition} ⇒ document`, which states that the propositions together state all that the document states, and assign `entails` to that claim:
   ```sh
   praxis claim --premise <proposition 1> --premise <proposition 2> ... --conclusion <document>
   praxis assign <that claim> <entails>
   ```
5. Read the document under a what-if: assign the what-if machine to the document's claim with `praxis assign <document> <what-if>`, and add the machines to the tag `what-if` with the Praxis tool `trust`, `trust {tag: "what-if", trust: ["<what-if>", "<entails>", "<solver>"]}`, which asks the person and changes the tag only when the person accepts. The tag `what-if` reads the document as accepted, and the person's own tag, which leaves the what-if machine out, reads the document as not accepted.
6. Run the work on the document's claims in the tag `what-if`: `praxis work --tag what-if '(union (image (converse premise) "<document>") (image (converse conclusion) "<document>"))'`. The machines check each proposition against the document, and the propositions together against the document. The query leaves out the pairs' claims of an earlier document, which may still wait to run.
7. Correct the propositions:
   - If a machine did not prove a claim `{document} ⇒ proposition`, the document does not state that proposition as written. Revise the proposition to what the document states, with `praxis revise "<proposition>" --revises <proposition>`. Each claim that names the proposition as a premise is built again with the revision, and every assignment of the claim it was built from applies to it.
   - If the claim of step 4 is not proved, read the trace that `praxis work` printed for it, which lists what the propositions leave out. Write each proposition that the trace lists, as in steps 2 and 3, and write the claim of step 4 again with every proposition, as a revision of the earlier claim: `praxis revise --premise ... --conclusion <document> --revises <earlier claim>`.
   - Then run step 6 again. Stop correcting when every claim of steps 3 and 4 is proved, or when a proposition stays not proved after one revision.
8. Check the propositions against the store by one NOT, as the section on the search gives it.
9. Ask the person whether to set each proposition against the store pair by pair, as the section on setting a claim against the store pair by pair gives it. Say what it costs and what it finds that the search does not.
10. Read the result, as the section on reading the result gives it.

## Setting a claim against the store pair by pair

The pair-by-pair check is the thorough one. For each new proposition and each claim with a statement in the store, other than a document, it writes three claims, which find what the proposition gives, what gives the proposition, and a conflict of the two that a machine can miss in a NOT of many claims. It takes three claims and four runs for each pair, at about five seconds a run, so one new proposition in a store of 300 claims takes about 100 minutes. Write its claims after the search, and run them in the background, as your shell allows, while the person goes on.

1. Find the claims to set each proposition against, with the query of step 3 of the section on the search.
2. For each pair of a new proposition P and another claim C of that list, taken once, write three claims. Assign `entails` to the first two, and `entails` and `solver` to the third, the NOT:
   ```sh
   praxis claim --premise <C> --conclusion <P>     # C gives P
   praxis claim --premise <P> --conclusion <C>     # P gives C
   praxis claim --premise <P> --premise <C>        # P and C are not both true
   ```
   The claims that a machine proves are how P joins C, and if a machine proves none of the three, P and C share nothing. A store of n such claims and a document of m propositions take three claims for each of m × n + m × (m − 1) / 2 pairs, so write them with a shell loop over the pairs.
3. Run `praxis work --tag what-if` in the background, and read its output when it ends. A NOT of a pair that a machine proves puts both claims in a contradiction in the tag `what-if`. If `entails` proves a NOT and `solver` does not, the NOT is contested, a claim with an accept and a reject, and the two machines' traces give each machine's reasons.

## The search

The search is the fast check of the propositions against the store: one NOT over the propositions and the store's claims, two runs when nothing conflicts. A NOT of three or more claims also states what no NOT of two states: claims that cannot all be true though every two of them can. Write one NOT over many claims, and, if a machine proves it, halve its premises until no premise can be left out. The search finds conflicts only, and a machine handed many claims can miss a conflict that it proves in a pair. A NOT proved over many claims would put every one of them in a contradiction, so assign and work the search's NOTs under a key kept for the search, which only the tag `search` trusts. Assign under the person's key only the minimal NOT that the search finds, a NOT from which no claim can be left out.

1. Make the search's key and tag, once for each folder. The tag starts with the person's key and machine, and the command adds the machines of the tag `what-if` and the search's key:
   ```sh
   ssh-keygen -t ed25519 -N '' -f <folder>/search-key
   ```
   Then ask the person with the tool `trust`: `trust {tag: "search", trust: ["<what-if>", "<entails>", "<solver>", "<folder>/search-key.pub"]}`.
2. To check a set of claims X, write the NOT of X under the search's key, assign both machines to it, run them, and read whether the tag `search` accepts the NOT:
   ```sh
   praxis claim --key <folder>/search-key --premise <x1> --premise <x2> ...
   praxis assign --key <folder>/search-key <that NOT> <solver>
   praxis assign --key <folder>/search-key <that NOT> <entails>
   praxis work --key <folder>/search-key --tag search '"<that NOT>"'
   praxis query --tag search '(intersect accepted "<that NOT>")'
   ```
   The check passes when the last command prints the NOT, as it does once either machine proves the NOT. The same claims make the same NOT, so for a set checked before, or for a pair whose NOT you wrote while setting a claim against the store, run the last command alone. Name a claim in a query by its px-N or its whole id, because a query reads the first digits of an id as no claim.
3. Take as the search's claims every proposition of the document, and every current claim with no premises that the tag `what-if` reads as accepted, other than the documents, which are the claims assigned to the what-if machine. Put the what-if machine's hash, which the first command prints, in place of `<what-if hash>`:
   ```sh
   shasum -a 256 <what-if>
   praxis query --tag what-if '(intersect accepted (minus (minus current (image (converse premise) *)) (image (converse assignment) "<what-if hash>")))'
   ```
   Leave out one claim of each NOT that a machine has proved under the person's key, whether a pair's NOT or a NOT that an earlier search found, since that conflict is already found.
4. Check the search's claims. If the check does not pass, end the search.
5. If `solver` proved the NOT, its trace lists the statements of `z3`'s unsat core, which cannot all be true together. Check exactly the claims that the trace lists. If that check passes, those claims are the claims to halve; otherwise, all of the search's claims are.
6. Halve the claims to halve, as the section on halving gives it, into a minimal NOT.
7. Assign that NOT under the person's key, `praxis assign <the NOT> <solver>` and `praxis assign <the NOT> <entails>`, and run `praxis work --tag what-if '"<the NOT>"'`. Once a machine proves the minimal NOT, its claims are in a contradiction in the tag `what-if`.
8. To find the next conflict, leave out one claim of that NOT, and go to step 4 with the claims left.

### Halving

Halving is Junker's QuickXplain. `find(B, C)` returns the claims of C that, with the claims B, make a NOT from which no claim can be left out. Check the NOT of B alone only where the step that called `find` added claims to B.

1. If the caller added claims to B and the check of B passes, return no claims.
2. If C contains one claim, return that claim.
3. Split C into a first half C1 and a second half C2.
4. Let D2 be `find(B and C1, C2)`, which has added C1 to B.
5. Let D1 be `find(B and D2, C1)`, which has added D2 to B.
6. Return D1 and D2.

`find(no claims, the claims to halve)` returns the claims of a minimal NOT. Write down the calls in the order that you make them: each call makes at most one check, and a NOT of k claims among n takes at most 2k·log₂(n/k) + 2k checks.

## A later version

A claim's id is the SHA-256 of its bytes, so name the earlier version of a file by the id that step 1 printed, or by the hash of the earlier bytes, such as `git show <commit>:<path> | shasum -a 256` for a file in a repository.

1. Write the later bytes as a revision of the earlier bytes: `praxis revise --revises <earlier id> < <file>`. Each claim `{document} ⇒ proposition` is built again with the later version, and its assignment to `entails` applies to the claim built again, as the what-if machine's assignment applies to the later version.
2. Run `praxis work --tag what-if '(image (converse premise) "<later id>")'`. The machines check each proposition again against the later version, and the claim of a proposition that the later version drops is not proved.
3. The claim of step 4 names the earlier version as its conclusion, so the revision leaves it as it was. Write the propositions that the later version adds, as in steps 2 and 3, and write the claim of step 4 for the later version, with every proposition that the later version states.

## Reading the result

| To read | Command |
|---|---|
| What the what-if makes worse: each claim newly in a contradiction, with its NOT and its provenance down to the document | `praxis diff --with what-if` |
| The claims in a contradiction in the tag `what-if` | `praxis query --tag what-if contradiction` |
| What a proposition joins | `praxis query --tag what-if '(intersect accepted (image (converse premise) "<proposition>"))'` |
| Where two machines disagree | `praxis query --tag what-if contested` |
| The work still to do: claims that are not accepted and have no reject | `praxis query --tag what-if '(minus (minus current accepted) (image (converse reject) (image reject *)))'` |
| What a machine ran on and did not prove | `praxis query --tag what-if '(intersect (minus current accepted) (image (converse reject) (image reject *)))'` |

Report to the person each contradiction, with the statements that cannot all be true, the document each came from, and the machines that proved its NOT; each contested NOT, with both machines' traces; each proposition that the document's check did not prove; and what each proposition gives or is given by among the store's claims. Read not accepted as work still to do, and never as false: a claim that no machine proved stays work to do, and the claims of a pair that no machine joins share nothing.
