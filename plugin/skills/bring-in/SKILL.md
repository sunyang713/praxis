---
name: bring-in
description: Bring a document into a Praxis store, so that where it contradicts itself or the store comes up. Its bytes become one claim, the propositions it states become claims checked against it both ways, each proposition is set against every claim the store holds, and a what-if reads the document as accepted. Use when the person hands over a document, a design doc, a wiki page, notes, or any file of prose.
---

# Bringing a document in

A document describes a world outside itself, so the store never takes it as true. Its bytes are one claim, which states that what the document says is so, and no machine the person relies on proves it. The propositions it states are claims of their own, each checked against the document, and together checked to state all of it. Each proposition is then set against every claim the store holds. A what-if reads the document as accepted, so its contradictions, with itself and with the store, come up there and nowhere else.

```mermaid
flowchart LR
  D["the document's bytes: one claim, supposed in the what-if tag"]
  P1["proposition 1"]
  P2["proposition 2"]
  B(["{every proposition} ⇒ the document"])
  C["a claim the store holds"]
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

The machines are files in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. Below, `<entails>`, `<solver>`, and `<what-if>` are the paths of the files of those names there.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, by asking a model about the statements alone |
| `solver` | the same claims, by having a model translate the statements into logic and asking the solver `z3`; its trace names the smallest set of statements that cannot all hold together |
| `what-if` | every claim it runs on, reading nothing |

## The steps

Each command below runs in a shell, in the folder whose store the person uses.

1. Write the document's claim from its bytes: `praxis claim < <file>`. It prints the claim's id. Where the store holds an earlier version of the file, the section on a later version applies instead.
2. Read the document, and write each proposition it states as a claim: `praxis claim "<proposition>"`. A proposition stands alone: it names each thing it speaks of, and a reader with no other text understands it. It states one thing. Write every proposition the document states, and none that it does not.
3. For each proposition, write the claim that the document states it, and assign `entails` to that claim:
   ```sh
   praxis claim --premise <document> --conclusion <proposition>
   praxis assign <that claim> <entails>
   ```
4. Write the claim that the propositions together state all that the document states, and assign `entails` to it:
   ```sh
   praxis claim --premise <proposition 1> --premise <proposition 2> ... --conclusion <document>
   praxis assign <that claim> <entails>
   ```
5. Suppose the document. Assign the what-if machine to the document's claim, and add the machines to the tag `what-if`:
   ```sh
   praxis assign <document> <what-if>
   praxis trust --tag what-if <what-if> <entails> <solver>
   ```
   The person's own tag does not trust the what-if machine, so it reads the document as not accepted, and the tag `what-if` reads it as accepted.
6. Set each proposition against the store, as the next section gives it.
7. Run the work under the supposition, `praxis work --tag what-if`, and read the result, as the last section gives it.
8. Correct the propositions:
   - A claim `{document} ⇒ proposition` that a machine did not prove names a proposition that the document does not state. Revise that proposition so that the document states it, with `praxis revise "<proposition>" --revises <proposition>`. Each claim that names it as a premise is built again with the revision and keeps its assignments.
   - Where the claim of step 4 is not proved, the trace that `praxis work` printed for it says what the propositions leave out. Write the propositions it names as in steps 2 and 3, and write the claim of step 4 again with every proposition, as a revision of the earlier one: `praxis revise --premise ... --conclusion <document> --revises <earlier claim>`.
   - Then set each new proposition against the store, and run step 7 again.

The steps end when every claim of steps 3 and 4 is proved, or when a proposition stays not proved after one revision. Report what stays not proved to the person.

## Setting a claim against the store

Each new proposition is set against every claim with a statement that the store holds, other than a document. This is what ties the document to the rest of the store.

1. Find the claims to set it against, under the supposition: the current claims with no premises, without the documents, which are the claims assigned to the what-if machine.
   ```sh
   shasum -a 256 <what-if>
   praxis query --tag what-if '(minus (minus current (image (converse premise) *)) (image (converse assignment) "<what-if hash>"))'
   ```
2. For each new proposition P and each other claim C in that list, taken as a pair once, write three claims and assign `entails` to each:
   ```sh
   praxis claim --premise <C> --conclusion <P>     # C gives P
   praxis claim --premise <P> --conclusion <C>     # P gives C
   praxis claim --premise <P> --premise <C>        # P and C are not both true
   ```
   Those that a machine proves are how P joins C. Where none is proved, P and C share nothing. A store of n such claims and a document of m propositions take three claims for each of m × n + m × (m − 1) / 2 pairs, so a shell loop over the pairs writes them.
3. Write one NOT whose premises are every proposition and every claim the tag `what-if` reads as accepted, from `praxis query --tag what-if '(intersect accepted <the list above>)'`, and assign `solver` and `entails` to it. It finds claims that cannot all hold though every two of them can.
4. After `praxis work --tag what-if`, where `solver` proved that NOT, its trace lists the statements that cannot all hold together. Write the NOT of exactly the claims it lists, and assign `solver` and `entails` to it. Where `entails` too proves it, the two machines agree.

## A later version

A claim's id is the SHA-256 of its bytes, so the earlier version of a file is named by hashing its earlier bytes, such as `git show <commit>:<path> | shasum -a 256` for a file in a repository, or by the id step 1 printed.

1. Write the later bytes as a revision of the earlier: `praxis revise --revises <earlier id> < <file>`. Each claim `{document} ⇒ proposition` is built again with the later version and keeps its assignment to `entails`, and the what-if machine's assignment applies to the later version.
2. Run `praxis work --tag what-if`. Each proposition is proved again against the later version, and one it no longer states is not proved.
3. The claim of step 4 names the document as its conclusion and is not built again. Write the propositions the later version adds, as in steps 2 and 3, and write the claim of step 4 for the later version, with every proposition it states.

## Reading the result

| To read | Command |
|---|---|
| What the supposition makes worse: each claim newly in a contradiction, with its NOT and its provenance down to the document | `praxis diff --with what-if` |
| The claims in a contradiction under the supposition | `praxis query --tag what-if contradiction` |
| What a proposition joins | `praxis query --tag what-if '(intersect accepted (image (converse premise) "<proposition>"))'` |
| What is still not proved | `praxis query --tag what-if '(minus current accepted)'` |

Report to the person each contradiction, with the statements that cannot all hold and the document each came from; each proposition the document check did not prove; and what each proposition gives or is given by among the store's claims. Not accepted never means false: a claim that no machine proved stays work to do.
