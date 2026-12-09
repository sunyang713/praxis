---
name: read
description: Read what a Praxis store holds before answering or writing: what is accepted and why, what is not yet accepted, what is contested, and what is in a contradiction. Use when the person asks a question the store may answer, asks why something is believed, or before writing a claim the store may already hold.
---

# Reading a store

A store holds claims, and a tag reads them with the machines and the keys it trusts. A claim is accepted in a tag when a machine the tag trusts proved it under a key the tag trusts, or when it is the conclusion of an accepted claim whose premises are all accepted. Not accepted never means false: it means no trusted machine has proved the claim yet. So an answer from the store names the claim, how it reads, and why.

The MCP server's tool `query` reads the store. `query {q}` takes a query, and `query {id}` takes one claim, by px-N or id, and returns it in full: its statement, its premises and conclusion, the claims that name it, its revisions, and its machines.

| To find | Query |
|---|---|
| A claim in the person's words | `(match "<words>")` |
| What is accepted | `accepted` |
| What is not yet accepted | `(minus current accepted)` |
| The work still to do: no machine has proved the claim or failed to | `(minus (minus current accepted) (image (converse reject) (image reject *)))` |
| What a machine ran on and did not prove | `(intersect (minus current accepted) (image (converse reject) (image reject *)))` |
| Claims a machine proved and another did not | `contested` |
| Claims that cannot all stand, each the premise of an accepted NOT | `contradiction` |
| The premises of a claim | `(image premise "px-N")` |
| The claims that give a claim | `(image (converse conclusion) "px-N")` |
| The claims that name a claim as a premise | `(image (converse premise) "px-N")` |
| The machines that proved a claim | `(image accept "px-N")` |
| Claims waiting for a machine | `unsigned` |

## Why a claim is accepted

Follow a claim down: `query {id}` shows the claims that give it, and each of those has premises, until each branch ends at a claim a machine proved. Report that path to the person with the machine at each end, such as "px-12 is accepted because px-9 and px-10 give it; `entails` proved that they do; px-9 the person proved, and px-10 the commit's machine proved."

## A what-if

A tag that trusts the what-if machine reads the claims assigned to it as accepted. `query {q, tag: "what-if"}` reads in that tag, and in a shell, `praxis diff --with what-if` prints each claim the supposition makes worse, with its cause. A claim accepted only under a what-if is supposed, not accepted: say so to the person.

## Answering

Answer from the store when it holds the answer, and name each claim by its px-N with how it reads. Where the store holds a contradiction or a contested claim that bears on the question, say so first, with the claims on each side. Where the store holds nothing that bears on it, say so, and answer from elsewhere as such.
