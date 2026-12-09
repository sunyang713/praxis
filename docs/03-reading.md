# How Praxis reads a store

Praxis reads a store with one function, `reconcile`, of three inputs: the store's actions, the machines that an agent trusts, and the keys that the agent trusts.

```text
accepted = reconcile(actions, machines, keys)
                     │        │         │
                     │        │         └── the keys this agent trusts
                     │        └──────────── the machines this agent trusts
                     └───────────────────── every claim, assignment, and `sign`, from every agent
```

The actions are the entries of the store's log, and every agent reads the same log. The machines and the keys are each agent's own choice, kept outside the store in a tag, a named set of the machines and the keys that the agent trusts. Two agents that trust different machines or keys read one log two ways, and neither reading changes the log.

## The log

A store holds claims, the bytes of machines, and a log of signed actions, and everything in the store enters through an action of the log. Every action carries a signature by the SSH key of the agent that wrote the action, and the log checks the signature before the log adds the action. No action is edited once added, so a correction is a new action. Each action is one of five types:

| Action | Records |
|---|---|
| `claim` | A new claim |
| `revise` | A revision of a claim or a machine, with what it revises |
| `assign` | An assignment, which asks that a machine run on a claim until a `withdraw` ends it |
| `withdraw` | The end of one or more assignments |
| `sign` | A machine's exit on a claim, `exit 0` or `exit 1`, signed by the agent that ran the machine |

Praxis computes every query, every diff, and every screen of the terminal interface from the set of actions and from the machines and the keys of the agent's tag.

## Machines

A machine is any executable. A machine reads a claim's context on stdin: the claim's statement, or the statements of the claim's premises and conclusion. The machine exits 0 when it proves the claim and 1 when it does not, and any other exit gives nothing to sign.

Praxis names a machine by the SHA-256 of the machine's bytes, so an edited script is a different machine. To record the edit, run `praxis revise --machine <file> --revises <hash>`. The revision takes over the earlier machine's assignments, and each of your tags that trusts both the earlier machine and your key then trusts the revision too.

## Reconcile

`reconcile` computes which claims are accepted from three inputs: the set of actions, the machines the agent trusts, and the keys the agent trusts.

| Reading | Holds when |
|---|---|
| A `sign` counts | The agent trusts both its machine and its key |
| A claim is accepted | It has an accept, a `sign` of exit 0 that counts, or it is the conclusion of an accepted claim whose premises are all accepted |
| A claim is contested | It has an accept and a reject, a `sign` of exit 1 that counts |

The states of a ticket tracker map to readings like these, which Praxis computes and no agent sets. A ticket is a claim, a blocker is a premise, and an assignee is a machine assigned to the claim. A ticket is work to do while the ticket's assignment has no `sign`, and the ticket is done once the ticket is accepted.

## Two agents, one log

One set of claims reads two ways under two tags. An agent that trusts the calendar's machine and the booking system's machine reads Alice's trip as accepted and the room as work to do. A second agent assigns the what-if machine, which proves every claim it runs on, to the plan's claims, and reads the whole plan as accepted in a tag that trusts the what-if machine:

```mermaid
flowchart BT
  subgraph known["Read with the calendar and the booking system"]
    k1["Alice is in New York on Tuesday<br/>accepted"]:::accepted
    k2["A room in New York is booked for Tuesday<br/>to do"]:::todo
    k3["Alice meets the client in New York on Tuesday<br/>not accepted"]:::todo
    k1 --> k3
    k2 --> k3
  end
  subgraph whatif["Read with the what-if machine"]
    s1["Alice is in New York on Tuesday<br/>accepted in the what-if"]:::whatif
    s2["A room in New York is booked for Tuesday<br/>accepted in the what-if"]:::whatif
    s3["Alice meets the client in New York on Tuesday<br/>accepted in the what-if"]:::whatif
    s1 --> s3
    s2 --> s3
  end
  classDef accepted fill:#d4edda
  classDef todo fill:#ffffff
  classDef whatif fill:#fff3cd
```

Green is accepted, white is not accepted, and yellow is accepted only in the what-if, where the what-if machine proves each claim. A tag is a file in `~/.config/praxis/tags/` with one line for each machine and each key that one agent trusts:

```text
machine <the SHA-256 of a machine's bytes>
key <the SHA-256 of a public key>
```

## Truth over time

A claim about code has as its premise the commit at which a machine proved the claim, so a new commit makes the claim work to do again. The claim "In the repository at `/path/to/praxis`, the function `run` takes a lease" is the conclusion of a claim with premises whose one premise is commit A, stated as the bytes that git hashes for the commit. The commit's machine, which proves a commit that one key signed, runs on the premise, and `git-entails` runs on the claim with premises. [Git](08-git.md) covers both machines.

| Event | Actions written | Does the claim about `run` follow? |
|---|---|---|
| The commit's machine proves the premise, and `git-entails` proves the claim with premises | Two `sign` actions | Yes |
| Master moves to commit B, and git's hook writes commit B as a revision of commit A | `revise` actions for the premise and for the claim with premises, which is built again with the new premise | Yes, from commit A, until the new premise is accepted |
| The commit's machine proves the new premise | A `sign` action | No: commit A's claim is revised, and the new claim with premises has no `sign` |
| `git-entails` proves the new claim with premises | A `sign` action | Yes |

The `sign` actions on commit A stay in the log.

## Not in Praxis

Five parts of other systems for work are absent from Praxis, and something else stands in the place of each:

| Absent | In its place |
|---|---|
| A scheduler or a queue | `praxis work` reads the assignments that have no `sign` each time an agent runs it, and only an agent starts work |
| A rule that resolves a disagreement | An accept and a reject leave a claim contested for every agent that counts both; an agent whose tag counts only one of the two `sign` actions reads that one alone |
| A retry | One key signs one exit of one machine on one claim; an agent fixes a wrong machine by writing a revision of the machine |
| Version control | Praxis stores bytes by their hashes and leaves files and repositories to the agents |
| Roles and permissions | Any key can sign any action, but an action counts for an agent only when the agent's tag trusts the action's key |
