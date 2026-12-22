# <picture><source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-dark.svg"><img src="brand/wordmark.svg" alt="Praxis" height="36"></picture>

Praxis is the language of knowledge and work. You write what you know as claims, write which claims imply which, and choose the machines that check them: a script, a test, or a model. Praxis records each check, and each judgement of your own, under your SSH key, and tells you which claims you can rely on, which contradict each other, and which a change has undone.

```mermaid
flowchart BT
  accTitle: A picnic that two accepted claims imply, and a claim not yet checked that cannot be true with it
  forecast["The forecast for Saturday is sun"]:::accepted
  permit["The park permit is approved"]:::accepted
  picnic["The picnic is on Saturday"]:::accepted
  closed["The park is closed on Saturday"]:::work
  forecast -->|and| picnic
  permit -->|and| picnic
  picnic ---|not both| closed
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef work fill:#e2e3e5,stroke:#6c757d,color:#000
```

The forecast and the permit together imply the picnic, so the picnic is accepted. "The park is closed on Saturday" is not checked yet, so it is work to do, and it cannot be true together with the picnic: if a check accepts it, Praxis shows the contradiction. Green is accepted, and gray is work to do.

## Installation

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
```

Praxis signs each action that you write with your SSH key, and checks each signature. [Installing](docs/02-install.md) lists the key files that Praxis reads, a build from source, and the other requirements.

To use Praxis from Claude Code, install Praxis's skills with [`skills`](https://github.com/vercel-labs/skills), an installer of agent skills, and install the plugin, which starts Praxis's MCP server. The skills write claims, run the machines, and read the store, and the starter machines ask a model through Claude Code's `claude` command:

```sh
npx skills add sunyang713/praxis -g
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

## An example

In an empty folder, write the picnic's three claims and the claim that the first two imply the third, and sign exit 0, your own judgement that a claim is true, on each claim that nothing implies:

```sh
praxis init
praxis claim "The forecast for Saturday is sun"
praxis claim "The park permit is approved"
praxis claim "The picnic is on Saturday"
praxis claim --premise px-1 --premise px-2 --conclusion px-3
praxis sign px-1 0
praxis sign px-2 0
praxis sign px-4 0
praxis query accepted
```

Each `praxis sign` records your judgement of its claim under your key, and prints the id of the action that it writes. px-3 is then accepted with no `sign` of its own, because it is derived: px-4 is accepted, and so are both of its premises. `praxis query accepted` prints:

```text
px-1 [accepted] The forecast for Saturday is sun
px-2 [accepted] The park permit is approved
px-3 [accepted] The picnic is on Saturday
px-4 [accepted] {px-1, px-2} ⇒ px-3
```

Then the park turns out to be closed. Write that, and the NOT of it and the picnic, the claim that the two are not both true, and sign exit 0 on both:

```sh
praxis claim "The park is closed on Saturday"
praxis claim --premise px-3 --premise px-5
praxis sign px-5 0
praxis sign px-6 0
praxis query contradiction
```

```text
px-3 [accepted, in a contradiction] The picnic is on Saturday
px-5 [accepted, in a contradiction] The park is closed on Saturday
```

The picnic and the closed park are in a contradiction: both are accepted, and so is the NOT that says they are not both true. [Giving up a claim](docs/18-giving-up-a-claim.md) lists the ways to end it, and `praxis tui` shows the store in the terminal. [A first store](docs/03-first-store.md) explains each command.

In a Claude Code session with the skills and the plugin, the request `Use praxis to ingest notes.md and show me its contradictions.` writes the file and each statement in it as claims, checks the statements against the file and against each other, and reports the statements that cannot all be true. [A first session](docs/01-first-session.md) lists every step.

## Motivation

Plans, releases, audits, and reports rest on claims and on checks of those claims, and most of the claims and checks are never written down: a plan assumes that a room is booked, a release assumes that its tests passed, and a report assumes that its figures add up. When one of those claims stops being true, no record lists the conclusions that rested on it. Praxis writes down the claims, the checks, and the reasons, so the record states what is known, on what evidence, and what a change undoes.

The design takes a part of each of several fields:

- **Logic and type theory.** The Curry–Howard correspondence identifies propositions with types and proofs with programs (Howard, "The Formulae-as-Types Notion of Construction", 1980; [Wadler, "Propositions as Types"](https://doi.org/10.1145/2699407)). In Praxis, a claim is a proposition, and a program that runs on the claim and exits 0 proves it.
- **Truth maintenance.** [Doyle's truth maintenance system](https://dspace.mit.edu/handle/1721.1/5733) records the reasons for each belief, so that a program can revise its beliefs when a discovery contradicts them. Praxis records the premises and the proofs of each claim, so when you set a claim aside, each claim derived only through it is no longer accepted in your view.
- **Cybernetics.** [Conant and Ashby](http://pespmc1.vub.ac.be/books/Conant_Ashby.pdf) showed that every good regulator of a system must be a model of that system, after Wiener's *Cybernetics* (1948). A store is that model: machines report on the world, and agents act where a claim is not accepted, in [two loops](docs/13-four-loops.md), the loop of claiming and the loop of work.
- **Provenance.** The provenance of a query's answer, why each answer holds, has a general algebraic form for Datalog ([Green, Karvounarakis, and Tannen, "Provenance Semirings"](https://doi.org/10.1145/1265530.1265535)). Praxis computes its instance for the rules of acceptance, so every accepted claim traces back to the proofs under it.
- **Distributed systems.** Whether a claim is accepted is computed from AND and OR alone, so by the CALM theorem ([Hellerstein and Alvaro](https://arxiv.org/abs/1901.01930)) two agents that read the same actions, trust the same machines and keys, and set aside the same claims accept the same claims, with no coordination between them.
- **Machine-checked proof.** A checker certifies that a proof is valid and never that a statement says what its author meant ([Pollack, "How to Believe a Machine-Checked Proof"](https://www.brics.dk/RS/97/18/BRICS-RS-97-18.pdf)). So each agent chooses the machines and the keys that it trusts, and two agents can read one log differently.

[The fields Praxis draws on](docs/26-fields.md) lists each field's sources and what Praxis takes from each.

## Documentation

- [A first session](docs/01-first-session.md): the first page to read, with every step from installing Praxis to a document's contradictions.
- [docs/](docs/README.md): every page, from the first steps and the concepts to the strategies and the reference.
- [SPEC.md](SPEC.md): the design of Praxis.
- [CONTRIBUTING.md](CONTRIBUTING.md): where to report a defect or ask a question.

Praxis is at version 0.0.0, and its license is [AGPL-3.0-only](LICENSE).
