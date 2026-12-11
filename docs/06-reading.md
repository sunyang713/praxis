# How Praxis reads a store

Praxis reads a store with one function, `view`, of three inputs: the store's actions, the machines that an agent trusts, and the keys that the agent trusts. What `view` gives is the agent's view: the relations that the actions give, and which claims are accepted.

```text
a view = view(actions, machines, keys)
              │        │         │
              │        │         └── the keys this agent trusts
              │        └──────────── the machines this agent trusts
              └───────────────────── every claim, revision, assignment, and `sign`, from every agent
```

The actions are the entries of the store's log, and every agent reads the same log. The machines and the keys are each agent's own choice and are no action. An interface keeps a name for each set of them that an agent uses, a named view, outside the store. Two agents that trust different machines or keys have two views of one log, and neither view changes the log.

## The log

A store contains claims, the bytes of machines, and a log of signed actions, and everything in the store enters through an action of the log. Every action carries a signature by the SSH key of the agent that wrote the action, and the log checks the signature before the log adds the action. No action is edited once added, so a correction is a new action. Each action is one of five types:

- `claim` records a new claim.
- `revise` records a revision of a claim or a machine, with what it revises.
- `assign` records an assignment, which asks that a machine run on a claim until a `withdraw` ends it.
- `withdraw` records the end of one or more assignments.
- `sign` records a machine's exit on a claim, `exit 0` or `exit 1`, signed by the agent that ran the machine.

Praxis computes every query, every diff, and every screen of the terminal interface from the set of actions and from the machines and the keys that the agent trusts.

## Machines

A machine is any executable. A machine reads a claim's context on stdin: the claim's statement, or the statements of the claim's premises and conclusion. The machine exits 0 when it proves the claim and 1 when it does not, and any other exit gives nothing to sign.

Praxis names a machine by the SHA-256 of the machine's bytes, so an edited script is a different machine. To record the edit, run `praxis revise --machine <file> --revises <hash>`. The revision carries the earlier machine's assignments forward, and the command line adds the revision to each of your named views that trusts both the earlier machine and your key.

## A view

Each type of action gives a view a relation, and every other word of SPEC is a query over those relations:

| Action | Relation |
|---|---|
| `claim` | `premise` and `conclusion` |
| `revise` | `revises` |
| `assign` and `withdraw` | `assignment` |
| `sign` | `accept` and `reject` |

An action counts in an agent's view when the agent trusts the key that signed the action, and a `sign` counts when the agent also trusts the machine that the `sign` names. From the relations, `view` reads which claims are accepted:

- An accept is a `sign` of exit 0 that counts, and a reject is a `sign` of exit 1 that counts.
- A claim is accepted when it has an accept, or when it is the conclusion of an accepted claim whose premises are all accepted.
- A claim is contested when it has an accept and a reject.

The states of a ticket tracker map to words like these, which Praxis computes and no agent sets. A ticket is a claim, a blocker is a premise, and an assignee is a machine assigned to the claim. A ticket is work to do while the ticket's assignment has no `sign`, and the ticket is done once the ticket is accepted. [Reconciliation: the four loops](23-four-loops.md) gives, for each relation, the loop that keeps it.

## Two agents, one log

One set of claims reads two ways in two agents' views. An agent that trusts the calendar's machine and the booking system's machine reads Alice's trip as accepted and the room as work to do. A second agent assigns the what-if machine, which proves every claim it runs on, to the plan's claims, and reads the whole plan as accepted in a named view that trusts the what-if machine:

```mermaid
flowchart LR
  accTitle: One plan in two views
  subgraph known["The first agent's view: the calendar's machine and the booking system's machine"]
    k1["px-1: Alice is in New York on Tuesday"]:::accepted
    k2["px-2: A room in New York is booked for Tuesday<br/>unsigned"]:::notaccepted
    k4(["px-4"]):::notaccepted
    k3["px-3: Alice meets the client in New York on Tuesday"]:::notaccepted
    calendar[["the calendar's machine"]]
    booking[["the booking system's machine"]]
    k1 --> k4
    k2 --> k4
    k4 --> k3
    k1 ---|proved| calendar
    k2 ---|unsigned| booking
  end
  subgraph whatifview["The named view what-if: the what-if machine"]
    s1["px-1: Alice is in New York on Tuesday"]:::accepted
    s2["px-2: A room in New York is booked for Tuesday"]:::accepted
    s4(["px-4"]):::accepted
    s3["px-3: Alice meets the client in New York on Tuesday"]:::accepted
    whatif[["the what-if machine"]]
    s1 --> s4
    s2 --> s4
    s4 --> s3
    s1 ---|proved| whatif
    s2 ---|proved| whatif
    s4 ---|proved| whatif
    s3 ---|proved| whatif
  end
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

Each panel is the same claims in one view, and the diagram is drawn by hand. Green is accepted and gray is not accepted. A rectangle is a claim with a statement, the rounded box px-4 is the claim that px-1 and px-2 give px-3, the double-sided boxes are machines, and each plain line is an assignment labeled with what its machine's run gave. In the first agent's view the booking system's machine has not yet run on px-2, so px-2 is work to do and px-3 does not follow; in the named view `what-if` the what-if machine proves each claim that it is assigned to, and the whole plan reads accepted.

The command line keeps each named view in a file of `~/.config/praxis/views/`, with one line for each machine and each key that the agent trusts:

```text
machine <the SHA-256 of a machine's bytes>
key <the SHA-256 of a public key>
```

The name is shorthand and nothing else: `view` takes the machines and the keys and never a name, so two names for the same machines and keys give one view.

## Not in Praxis

Five parts of other systems for work are absent from Praxis, and Praxis has something else in the place of each:

- A scheduler or a queue: `praxis work` reads the assignments that have no `sign` each time an agent runs it, and only an agent starts work.
- A rule that resolves a disagreement: an accept and a reject leave a claim contested in the view of every agent that trusts both machines and both keys, and an agent that trusts the machine and the key of only one of the two `sign` actions reads that one alone.
- A retry: one key signs one exit of one machine on one claim, and an agent fixes a wrong machine by writing a revision of the machine.
- Version control: Praxis stores bytes by their hashes and leaves files and repositories to the agents.
- Roles and permissions: any key can sign any action, but an action counts in an agent's view only when the agent trusts the action's key.
