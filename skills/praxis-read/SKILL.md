---
name: praxis-read
description: Read what a Praxis store contains before answering or writing: what is accepted and why, what is not yet accepted, what is contested, and what is in a contradiction. Use when the person asks a question the store may answer, asks why something is believed, or before writing a claim that may already be in the store.
---

# Reading a store

A store contains claims, and the person reads them in a view: the store read with the machines and the keys that the person trusts. A named view is a name that an interface keeps for one such set of machines and keys. A claim is accepted in a named view when a machine of the named view proved the claim under a key of the named view, or when the claim is the conclusion of an accepted claim whose premises are all accepted. Not accepted means that no trusted machine has proved the claim and that the claim is not derived; not accepted never means false. In each answer from the store, name the claim, how the claim reads, and why.

The MCP server's tool `query` reads the store. `query {q}` takes a query, and `query {id}` takes one claim, by px-N or id, and returns the claim in full: its statement, its premises and conclusion, the claims that name it, its revisions, and the machines assigned to it.

| To find | Query |
|---|---|
| A claim in the person's words | `(match "<words>")` |
| What is accepted | `accepted` |
| What is not yet accepted | `(minus current accepted)` |
| The work still to do: each claim that is not accepted and has no reject | `(minus (minus current accepted) (image (converse reject) (image reject *)))` |
| What a machine ran on and did not prove | `(intersect (minus current accepted) (image (converse reject) (image reject *)))` |
| Contested claims: a machine proved the claim and another did not | `contested` |
| Claims in a contradiction: each a premise of an accepted NOT, a claim with premises and no conclusion, whose premises are all accepted | `contradiction` |
| The premises of a claim | `(image premise "px-N")` |
| The claims that imply a claim | `(image (converse conclusion) "px-N")` |
| The claims that name a claim as a premise | `(image (converse premise) "px-N")` |
| The machines that proved a claim | `(image accept "px-N")` |
| Claims with an assignment whose machine has neither an accept nor a reject on them | `unsigned` |

## Why a claim is accepted

Trace a claim down: `query {id}` shows the claims that imply the claim, and each of those names its premises. Trace each premise in turn until each branch ends at a claim that a machine proved. Report that path to the person with the machine at each end, such as "px-12 is accepted because px-9 and px-10 imply it, and `entails` proved that they do; the person proved px-9, and the commit's machine proved px-10."

## A what-if

A named view that has the what-if machine reads each claim that the what-if machine is assigned to as accepted. `query {q, view: "what-if"}` reads in that named view, and in a shell, `praxis diff --with what-if` prints each claim that the what-if makes worse, with its cause. Tell the person that a claim accepted only in the named view `what-if` is accepted under the what-if and not accepted in the person's own named view.

## Answering

Answer from the store when the store contains the answer, in plain sentences. Name each claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", with how the claim reads, and each machine by its name, such as `entails`; leave ids, hashes, and the replies of `query` out of the answer. If a contradiction or a contested claim in the store bears on the question, report it first, with the claims on each side. If no claim in the store bears on the question, say so, and mark the answer as one from outside the store.
