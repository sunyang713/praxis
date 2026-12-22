# How Praxis reads a store

Praxis reads a store with one function, `view`, of four inputs: the store's actions, the machines that an agent trusts, the keys that the agent trusts, and the claims that the agent sets aside. The function returns the agent's view: the relations that the actions define, and which claims are accepted.

```text
a view = view(actions, machines, keys, aside)
              │        │         │     │
              │        │         │     └── the claims this agent sets aside
              │        │         └──────── the keys this agent trusts
              │        └────────────────── the machines this agent trusts
              └─────────────────────────── every claim and every `sign`, from every agent
```

The actions are the entries of the store's log, and every agent reads the same log. The machines, the keys, and the claims set aside are each agent's own choices, and no action records them. A named view, a file in the store's folder, names those choices together with the agent's goals and assigned machines. Two agents that make different choices have two views of one log, and neither view changes the log.

## The log

A store contains claims and a log of signed actions, and every claim in the store is written by an action of the log. Every action is signed with the SSH key of the agent that wrote it, and the store checks the signature before it adds the action. No action is edited once added. Each action is one of two types:

- `claim` records a new claim.
- `sign` records a machine's exit on a claim, `exit 0`, `exit 1`, or `exit 77`, signed by the agent that ran the machine.

Each action also names its predecessors, the actions that were the latest in the store when the action was written, so an action's id depends on the ids of the actions before it. The store contains no machine, no trace of a run, and no time of writing: a `sign` names a machine by its hash, and the machine's bytes stay in its file, with a copy in the store's folder, under `.praxis/machines/`, for each machine that Praxis has met by its file.

Praxis computes every query, every diff, and every screen of the terminal interface from the set of actions and from the agent's choices.

## Machines

A machine is any executable. A machine reads a claim's context on stdin: the claim's statement, or the statements of the claim's premises and conclusion. The machine exits 0 when it proves the claim, 1 when it does not, and 77 when the claim is not of a form that it checks; any other exit is a failed run and leaves nothing to sign.

Praxis names a machine by the SHA-256 of the machine's bytes, so an edited script is a different machine, and its `sign` actions count only in a named view that trusts it. [A changed machine](05-machines.md#a-changed-machine) shows which `sign` actions count after an edit.

## A view

Each type of action defines relations in a view, and the named view adds sets:

| Source | Relation or set |
|---|---|
| `claim` | The relations `premise` and `conclusion` |
| `sign` | The relations `accept`, `reject`, and `decline` |
| The claims set aside | The set `aside` |
| The goals | The set `goals` |

A `sign` counts in an agent's view when the agent trusts both the machine that the `sign` names and the key that signed it. From the relations and the sets, `view` computes which claims are accepted:

- A `sign` of exit 0 that counts is an `accept`, a member of the relation `accept`, a `sign` of exit 1 that counts is a `reject`, and a `sign` of exit 77 that counts is a `decline`, which accepts nothing, rejects nothing, and contests nothing. The code font tells the two relations apart from accepted, the state of a claim.
- A claim that is not set aside is accepted when it has an `accept`, or when it is the conclusion of an accepted claim whose premises are all accepted.
- A claim is contested when it has an `accept` and a `reject`.

The states of a ticket tracker map to words like these, which Praxis computes and no agent sets. A ticket is a claim, a blocker is a premise, and the assignees are the assigned machines, each of which runs on the claim once. A ticket is work to do while it is not accepted, and the ticket is done once it is accepted. [The two loops](13-four-loops.md) describes the loop of claiming and the loop of work.

## Two agents, one log

The same claims can be accepted in one agent's view and not in another's. An agent that trusts the calendar's machine and the booking system's machine sees Alice's trip as accepted and the room as work to do. A second agent signs exit 0 on the plan's claims with a key kept for a what-if, the what-if key, and sees the whole plan as accepted in a named view that trusts that key:

```mermaid
flowchart LR
  accTitle: One plan in two views
  subgraph known["The first agent's view: the calendar's machine and the booking system's machine"]
    k1["px-1: Alice is in New York on Tuesday"]:::accepted
    k2["px-2: A room in New York is booked for Tuesday"]:::notaccepted
    k4(["px-4"]):::notaccepted
    k3["px-3: Alice meets the client in New York on Tuesday"]:::notaccepted
    calendar[["the calendar's machine"]]
    k1 --> k4
    k2 --> k4
    k4 --> k3
    k1 ---|proved| calendar
  end
  subgraph whatifview["The named view what-if: the what-if key"]
    s1["px-1: Alice is in New York on Tuesday"]:::accepted
    s2["px-2: A room in New York is booked for Tuesday"]:::accepted
    s4(["px-4"]):::accepted
    s3["px-3: Alice meets the client in New York on Tuesday"]:::accepted
    whatif(("the what-if key"))
    s1 --> s4
    s2 --> s4
    s4 --> s3
    s1 ---|exit 0| whatif
    s2 ---|exit 0| whatif
    s4 ---|exit 0| whatif
  end
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

Each panel is the same claims in one view, and the diagram is drawn by hand. Green is accepted and gray is not accepted. A rectangle is a claim with a statement, the rounded box px-4 is the claim that px-1 and px-2 imply px-3, the double-sided box is a machine, the circle is a key, and each plain line is a `sign` that counts, labeled with the run's result or with the exit that the key states. In the first agent's view the booking system's machine has not yet run on px-2, so px-2 is work to do and px-3 is not derived. In the named view `what-if`, the what-if key's `sign` of exit 0 accepts px-1, px-2, and px-4, so px-3 is derived and the whole plan is accepted.

The command line saves each named view in the store's folder, in a file of `.praxis/views/`, with one line for each member of each choice:

```text
machine <the SHA-256 of a machine's bytes>
key <the SHA-256 of a public key>
aside <a claim's id>
goal <a claim's id>
assign <the SHA-256 of a machine's bytes>
```

The name is shorthand and nothing else: `view` takes the machines, the keys, and the claims set aside, and never a name, so two named views with the same three choices read the store as one view. The goals and the assigned machines decide the work, and leave the view unchanged.

## Not in Praxis

Five parts of other systems for work are absent from Praxis, and Praxis has something else in the place of each:

- A scheduler or a queue: `praxis work` reads the work left each time an agent runs it, and only an agent starts work.
- A rule that resolves a disagreement: a `sign` of exit 0 and a `sign` of exit 1 leave a claim contested in the view of every agent that trusts both machines and both keys, and an agent that trusts the machine and the key of only one of the two `sign` actions counts that one alone.
- A retry: one key signs one exit of one machine on one claim. An agent replaces a wrong machine by trusting another machine, and a wrong claim by writing a new claim and setting the old one aside.
- Version control: Praxis stores claims by their hashes and leaves files and repositories to the agents.
- Roles and permissions: any key can sign any action, but a `sign` counts in an agent's view only when the agent trusts the action's key and machine.
