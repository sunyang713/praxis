# How Praxis reads a store

Praxis has three fundamentals, and one equation relates them:

```text
accepted = reconcile(actions, machines, keys)
                     │        │         │
                     │        │         └── the keys this agent trusts
                     │        └──────────── the machines this agent trusts
                     └───────────────────── every claim, assignment, and `sign`, from every agent
```

The actions are the store's log, and every agent reads the same log. The machines and keys are each agent's own choice, kept in a tag outside the store. Two agents that trust different machines or keys get different readings of one log, and neither reading changes the log.

## The log

A store is a log of signed actions, and the log is the store's only state. Every action carries the signature of the SSH key that wrote it, and the log checks the signature before it adds the action. An action is added once and never edited, and a correction is a new action. The log has five kinds of action:

| Action | Records |
|---|---|
| `claim` | A new claim |
| `revise` | A revision of a claim or a machine, with what it revises |
| `assign` | An assignment, which asks that a machine run on a claim until a `withdraw` ends it |
| `withdraw` | The end of one or more assignments |
| `sign` | A machine's exit on a claim, `exit 0` or `exit 1`, signed by the agent that ran the machine |

A query, a diff, and the terminal interface each compute what they show from the set of actions.

## Machines

A machine is any executable. It reads a claim's context on stdin and exits 0 when it proves the claim, 1 when it does not, and with any other code when there is nothing to sign.

Praxis names a machine by the SHA-256 of its bytes, so an edited script is a different machine. `praxis revise --machine <file> --revises <hash>` records the edit as a revision that takes over the earlier machine's assignments, and each tag that trusts the earlier machine then trusts the new one too.

## Reconcile

`reconcile` computes which claims are accepted from three inputs: the set of actions, the machines the agent trusts, and the keys the agent trusts.

| Reading | Holds when |
|---|---|
| A `sign` counts | The agent trusts both its machine and its key |
| A claim is accepted | It has an accept, a `sign` of exit 0 that counts, or it is the conclusion of an accepted claim whose premises are all accepted |
| A claim is contested | It has an accept and a reject, a `sign` of exit 1 that counts |

A ticket tracker's states are readings like these, computed and never set. A ticket is a claim, a blocker is a premise, and an assignee is a machine assigned to the claim. A ticket is to do while its assignment has no `sign`, and done once its claim is accepted.

## Two agents, one log

One part of a graph reads two ways. An agent that trusts the calendar and the booking system reads Alice's trip as accepted and the room as work to do. An agent that trusts the what-if machine, which proves every claim, reads the whole plan as supposed:

```mermaid
flowchart BT
  subgraph known["Read with the calendar and the booking system"]
    k1["Alice is in New York on Tuesday<br/>accepted"]:::accepted
    k2["A room in New York is booked for Tuesday<br/>to do"]:::todo
    k3["Alice meets the client in New York on Tuesday<br/>not accepted"]:::todo
    k1 --> k3
    k2 --> k3
  end
  subgraph supposed["Read with the what-if machine"]
    s1["Alice is in New York on Tuesday<br/>supposed"]:::supposed
    s2["A room in New York is booked for Tuesday<br/>supposed"]:::supposed
    s3["Alice meets the client in New York on Tuesday<br/>supposed"]:::supposed
    s1 --> s3
    s2 --> s3
  end
  classDef accepted fill:#d4edda
  classDef todo fill:#ffffff
  classDef supposed fill:#fff3cd
```

Green is accepted, white is not accepted, and yellow is supposed by the what-if machine. A tag lists what one agent trusts:

```text
machine <the SHA-256 of a machine's bytes>
key <the SHA-256 of a public key>
```

## Truth over time

A claim about code has the commit it was proved at as a premise, so a new commit makes it work to do again. The claim "In the repository at `/path/to/praxis`, the function `run` takes a lease" is the conclusion of a claim with premises whose one premise is commit A, stated as the bytes git hashes for it. The commit's machine runs on the premise, and `git-entails` runs on the claim with premises. [Git](08-git.md) covers both machines.

| Event | Actions written | Does the claim about `run` follow? |
|---|---|---|
| The commit's machine proves the premise, and `git-entails` proves the claim with premises | Two `sign` actions | Yes |
| Master moves to commit B, and git's hook writes commit B as a revision of commit A | `revise` actions for the premise and for the claim with premises, which is built again with the new premise | Yes, from commit A, until the new premise is accepted |
| The commit's machine proves the new premise | A `sign` action | No: commit A's claim is revised, and the new claim with premises has no `sign` |
| `git-entails` proves the new claim with premises | A `sign` action | Yes |

The `sign` actions on commit A stay in the log.

## Not in Praxis

Praxis has no scheduler, no resolver of disagreements, no retry, no version control, and no roles:

| Absent | In its place |
|---|---|
| A scheduler or a queue | `praxis work` reads the unsigned assignments each time an agent runs it, and Praxis starts no work |
| A rule that resolves a disagreement | An accept and a reject leave a claim contested, and nothing resolves it; an agent that trusts one of the two keys reads that key's `sign` alone |
| A retry | One key signs one exit of one machine on one claim, and a machine that is wrong is revised |
| Version control | Praxis stores bytes and hashes, and files and repositories belong to the agents |
| Roles and permissions | Any key can sign an action, and an agent's tag decides which keys count |
