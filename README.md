# <picture><source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-dark.svg"><img src="brand/wordmark.svg" alt="Praxis" height="36"></picture>

Praxis records what you know and what is left to do. You write each thing that you know, or want to know, as a claim, such as "The invoice total is 42" or "Deploys run only on weekdays". You give each claim a machine: any program that checks the claim, such as a script, a test, a model, or a question to a person. Praxis runs the machines, records each result signed with your SSH key, and computes which claims you can rely on, which claims contradict each other, and which claims are still work to do. When a claim changes, Praxis lists what the change made worse.

```mermaid
flowchart LR
  accTitle: A machine runs on a claim, and its result decides whether the claim is accepted
  claim["a claim: 2 + 2 = 4"]
  machine[["a machine: sum"]]
  store[("the store")]
  machine -->|"runs on"| claim
  machine -->|"exit 0, signed with your key"| store
```

A rectangle is a claim, the box with doubled sides is a machine, and the cylinder is the store, which records every claim and every result and computes what is accepted.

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

A machine is any program that exits 0 when it proves a claim and 1 when it does not. This one checks sums:

```sh
cat > sum <<'EOF'
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 2; test "$(expr "$a" + "$b")" -eq "$c"; }
EOF
chmod +x sum
praxis claim --store . "2 + 2 = 4"
praxis claim "2 + 2 = 5"
praxis assign px-1 sum
praxis assign px-2 sum
praxis trust sum
praxis work
```

```text
px-1 7778955c: proved
px-2 7778955c: not proved
```

px-1 is now accepted, and px-2 is not. `praxis tui` shows the store in the terminal, and `praxis wui` shows it in a web browser. [A first store](docs/03-first-store.md) explains each command.

In a Claude Code session with the plugin, the request `Use praxis to ingest notes.md and show me its contradictions.` writes the file as one claim and each proposition that it states as a claim, checks each proposition against the file and against the store's other claims, and reports the statements that cannot all be true. [A first session](docs/01-first-session.md) gives every step.

## Motivation

Plans, releases, audits, and reports rest on claims and on checks of those claims, and most of the claims and checks are never written down: a plan assumes that a room is booked, a release assumes that its tests passed, and a report assumes that its figures add up. When one of those claims stops being true, no record lists the conclusions that rested on it. Praxis writes down the claims, the checks, and the reasons, so the record states what is known, on what evidence, and what a change undoes.

The design takes a part of each of several fields:

- **Logic and type theory.** The Curry–Howard correspondence identifies propositions with types and proofs with programs (Howard, "The Formulae-as-Types Notion of Construction", 1980; [Wadler, "Propositions as Types"](https://doi.org/10.1145/2699407)). In Praxis, a claim is a proposition, and a program that runs on the claim and exits 0 proves it.
- **Truth maintenance.** [Doyle's truth maintenance system](https://dspace.mit.edu/handle/1721.1/5733) records the reasons for each belief, so that a program can revise its beliefs when a discovery contradicts them. Praxis records the premises and the proofs of each claim, and a claim whose premise is revised is no longer accepted until it is proved again.
- **Cybernetics.** [Conant and Ashby](http://pespmc1.vub.ac.be/books/Conant_Ashby.pdf) showed that every good regulator of a system must be a model of that system, after Wiener's *Cybernetics* (1948). A store is that model: machines report on the world, and agents act where a claim is not accepted, in [four feedback loops](docs/15-four-loops.md).
- **Provenance.** A revision takes its form from `wasRevisionOf` in [W3C's PROV data model](https://www.w3.org/TR/prov-dm/#concept-revision), so every accepted claim traces back to the proofs under it.
- **Distributed systems.** Whether a claim is accepted is computed from AND and OR alone, so by the CALM theorem ([Hellerstein and Alvaro](https://arxiv.org/abs/1901.01930)) two agents that read the same actions and trust the same machines and keys accept the same claims, with no coordination between them.
- **Machine-checked proof.** A checker certifies that a proof is valid and never that a statement says what its author meant ([Pollack, "How to Believe a Machine-Checked Proof"](https://www.brics.dk/RS/97/18/BRICS-RS-97-18.pdf)). So each agent chooses the machines and the keys that it trusts, and two agents can read one log differently.

[The fields Praxis draws on](docs/28-fields.md) gives each field's sources and the part of Praxis that each gives, and [Prior art](docs/27-prior-art.md) gives the results from engineering that the design uses.

## Documentation

- [A first session](docs/01-first-session.md): the first page to read, with every step from installing Praxis to a document's contradictions.
- [docs/](docs/README.md): every page, in two reading orders. The first order covers claims, machines, the work, revisions, and git; the second covers strategies, such as the four loops, levels, the search, and giving up a claim.
- [SPEC.md](SPEC.md): the design of Praxis.
- [CONTRIBUTING.md](CONTRIBUTING.md): where to report a defect or ask a question.

Praxis is at version 0.0.0, and its license is [AGPL-3.0-only](LICENSE).
