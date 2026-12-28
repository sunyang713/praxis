---
name: praxis-read
description: Read what a Praxis store contains before answering or writing: what is accepted and why, what is not yet accepted, what is contested, and what is in a contradiction. Use when the person asks a question the store may answer, asks why something is believed, or before writing a claim that may already be in the store.
---

# Reading a store

A store contains claims, and the person reads them in a view: the store read with the person's choices, which are the keys that the person trusts and the claims that the person sets aside. A named view is a file that names one such set of choices, with the person's goals and assigned machines. A claim is accepted in a named view when a key that the named view trusts signed exit 0 on the claim, or when the claim is the conclusion of an accepted claim whose premises are all accepted, and the named view does not set the claim aside. A key is a person's, which signs the person's judgement of a claim, or a machine's, which signs the exit of a run of the machine's program. Not accepted means that no trusted key has signed exit 0 on the claim and that the claim is not derived; not accepted never means false. In each answer from the store, name the claim, how the claim reads, and why.

Praxis has two MCP servers: `praxis mcp` has one tool for each command of the top level of `praxis`, and `praxis view mcp` has one tool for each command under `praxis view`, which are `trust`, `aside`, `goal`, `assign`, `machine`, and `name`. A tool has its command's word, arguments, and description, and this skill calls the tools of `praxis mcp` alone. The tool `query` reads the store: `query {query}` takes a query and answers with one line for each claim or key that the query selects, a claim as its number, how it reads, and its statement. The tool `context {claim}` answers with a claim's statements in full, and the tool `diff` answers with each claim that a second view makes worse. The tool `log` reads the store in no named view: it answers with each claim as its number and its statement, and then with each action of the log in order, as the action's id, its key, its exit, the claim that it is on, and the ids of the actions that its `from` names.

| To find | Query |
|---|---|
| A claim in the person's words | `(match "<words>")` |
| What is accepted | `accepted` |
| What is not yet accepted | `(minus * accepted)` |
| The goals, and the claims that they need | `goals`, `needed` |
| The work left: each needed claim that is not set aside and on which an assigned machine whose query selects the claim still has to run | `work-left` |
| What a machine ran on and did not prove | `(intersect (minus * accepted) (image (converse reject) (image reject *)))` |
| Contested claims: a trusted key signed exit 0 on the claim and another signed exit 1 | `contested` |
| Claims in a contradiction: each a premise of an accepted NOT, a claim with premises and no conclusion, whose premises are all accepted | `contradiction` |
| The claims set aside | `aside` |
| The premises of a claim | `(image premise "px-N")` |
| The claims that imply a claim | `(image (converse conclusion) "px-N")` |
| The claims that name a claim as a premise | `(image (converse premise) "px-N")` |
| The trusted keys that signed exit 0 on a claim | `(image accept "px-N")` |

## Why a claim is accepted

Trace a claim down: `query {query: "(image (converse conclusion) \"px-N\")"}` lists the claims that imply the claim, `query {query: "(image premise \"px-M\")"}` lists the premises of each of those, and `query {query: "(image accept \"px-N\")"}` lists the trusted keys that signed exit 0 on a claim. Trace each premise in turn until each branch ends at a claim on which a trusted key signed exit 0, a machine's key or a person's. Report that path to the person with the signer at each end, such as "px-12 is accepted because px-9 and px-10 imply it, and `entails` proved that they do; the person's key signed px-9 as true, and the commit's machine proved px-10."

## A what-if

The named view `what-if` trusts the what-if key, a key kept for a what-if, and reads each claim on which the what-if key signed exit 0 as accepted. `query {query, view: "what-if"}` reads in that named view, and the tool `diff {with: "what-if"}` answers with each claim that the what-if makes worse, with its cause. Tell the person that a claim accepted only in the named view `what-if` is accepted under the what-if and not accepted in the person's own named view.

## Answering

Answer from the store when the store contains the answer, in plain sentences. Name each claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", with how the claim reads, and each machine by its name, such as `entails`; leave ids, hashes, and the replies of `query` out of the answer. If a contradiction or a contested claim in the store bears on the question, report it first, with the claims on each side. If no claim in the store bears on the question, say so, and mark the answer as one from outside the store.
