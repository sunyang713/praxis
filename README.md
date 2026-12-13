# <picture><source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-dark.svg"><img src="brand/wordmark.svg" alt="Praxis" height="36"></picture>

Praxis is the language of knowledge and work. You write what you know as claims, write which claims give which, and give each claim a machine that checks it: a person, a script, a test, or a model. Praxis records each check under your SSH key, and tells you which claims you can rely on, which contradict each other, and which a change has undone.

```mermaid
flowchart BT
  accTitle: A trip that rested on a passport, after the passport claim is revised
  passport["My passport is valid until 2027"]:::revised
  expired["My passport expired in January"]:::accepted
  flight["My flight to Tokyo is booked for 3 March"]:::accepted
  rule(["⇒"]):::accepted
  trip["I can fly to Tokyo on 3 March<br/>no longer derived"]:::notaccepted
  passport --> rule
  flight --> rule
  rule --> trip
  passport -.->|revised by| expired
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
  classDef revised fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000
```

The trip rested on two claims, and the ⇒ states that they give it. Once the passport claim was revised, the trip was no longer derived, and it is work to do again. Green is accepted, gray is not, and gray with a dashed border is revised.

## Installation

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
```

Praxis signs each action that you write with your SSH key, and checks each signature. [Installing](docs/02-install.md) lists the key files that Praxis reads, a build from source, and the other requirements.

To use Praxis from Claude Code, also install the plugin. Its skills write claims, run the machines, and read the store, and its starter machines ask a model through Claude Code's `claude` command:

```sh
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

## An example

In an empty folder, write three claims and the claim that the first two give the third, and assign each to your own machine, which asks you whether a claim is true:

```sh
praxis init
praxis claim "My passport is valid until 2027"
praxis claim "My flight to Tokyo is booked for 3 March"
praxis claim "I can fly to Tokyo on 3 March"
praxis claim --premise px-1 --premise px-2 --conclusion px-3
praxis assign px-1 # me
praxis assign px-2 # me
praxis assign px-4 # me
praxis work
praxis query accepted
```

`praxis work` asks you about px-1, px-2, and px-4; answer `y` to each. px-3 is then accepted with no answer of its own, because it is derived: px-4 is accepted, and so are both of its premises. `praxis query accepted` prints:

```text
px-1 [accepted] My passport is valid until 2027
px-2 [accepted] My flight to Tokyo is booked for 3 March
px-3 [accepted] I can fly to Tokyo on 3 March
px-4 [accepted] {px-1, px-2} ⇒ px-3
```

Then the passport turns out to have expired. Write that as a revision of px-1. The assignment of px-1 applies to its revision, so `praxis work` asks you about px-5 too:

```sh
praxis claim "My passport expired in January"
praxis revise px-5 --revises px-1
praxis work
praxis query accepted
```

```text
px-2 [accepted] My flight to Tokyo is booked for 3 March
px-4 [accepted] {px-1, px-2} ⇒ px-3
px-5 [accepted] My passport expired in January
```

px-3 is no longer accepted: it rested on px-1, and px-1 is revised. `praxis diff` names px-3 with the revision as the cause, and `praxis tui` shows the store in the terminal. [A first store](docs/03-first-store.md) explains each command.

In a Claude Code session with the plugin, the request `Use praxis to ingest notes.md and show me its contradictions.` writes the file and each statement in it as claims, checks the statements against the file and against each other, and reports the statements that cannot all be true. [A first session](docs/01-first-session.md) gives every step.

## Motivation

Plans, releases, audits, and reports rest on claims and on checks of those claims, and most of the claims and checks are never written down: a plan assumes that a room is booked, a release assumes that its tests passed, and a report assumes that its figures add up. When one of those claims stops being true, no record lists the conclusions that rested on it. Praxis writes down the claims, the checks, and the reasons, so the record states what is known, on what evidence, and what a change undoes.

The design takes a part of each of several fields:

- **Logic and type theory.** The Curry–Howard correspondence identifies propositions with types and proofs with programs (Howard, "The Formulae-as-Types Notion of Construction", 1980; [Wadler, "Propositions as Types"](https://doi.org/10.1145/2699407)). In Praxis, a claim is a proposition, and a program that runs on the claim and exits 0 proves it.
- **Truth maintenance.** [Doyle's truth maintenance system](https://dspace.mit.edu/handle/1721.1/5733) records the reasons for each belief, so that a program can revise its beliefs when a discovery contradicts them. Praxis records the premises and the proofs of each claim, and a claim whose premise is revised is no longer accepted until it is proved again.
- **Cybernetics.** [Conant and Ashby](http://pespmc1.vub.ac.be/books/Conant_Ashby.pdf) showed that every good regulator of a system must be a model of that system, after Wiener's *Cybernetics* (1948). A store is that model: machines report on the world, and agents act where a claim is not accepted, in [four feedback loops](docs/13-four-loops.md).
- **Provenance.** A revision takes its form from `wasRevisionOf` in [W3C's PROV data model](https://www.w3.org/TR/prov-dm/#concept-revision), so every accepted claim traces back to the proofs under it.
- **Distributed systems.** Whether a claim is accepted is computed from AND and OR alone, so by the CALM theorem ([Hellerstein and Alvaro](https://arxiv.org/abs/1901.01930)) two agents that read the same actions and trust the same machines and keys accept the same claims, with no coordination between them.
- **Machine-checked proof.** A checker certifies that a proof is valid and never that a statement says what its author meant ([Pollack, "How to Believe a Machine-Checked Proof"](https://www.brics.dk/RS/97/18/BRICS-RS-97-18.pdf)). So each agent chooses the machines and the keys that it trusts, and two agents can read one log differently.

[The fields Praxis draws on](docs/26-fields.md) gives each field's sources and the part of Praxis that each gives.

## Documentation

- [A first session](docs/01-first-session.md): the first page to read, with every step from installing Praxis to a document's contradictions.
- [docs/](docs/README.md): every page, from the first steps and the concepts to the strategies and the reference.
- [SPEC.md](SPEC.md): the design of Praxis.
- [CONTRIBUTING.md](CONTRIBUTING.md): where to report a defect or ask a question.

Praxis is at version 0.0.0, and its license is [AGPL-3.0-only](LICENSE).
