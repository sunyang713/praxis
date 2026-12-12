# <picture><source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-dark.svg"><img src="brand/wordmark.svg" alt="Praxis" height="36"></picture>

Praxis is the language of knowledge and work. A claim is true or false, and a claim that is not yet accepted is work to do. Praxis records claims, runs the machines assigned to them when you run `praxis work`, and computes which claims are accepted: those that a machine you trust proved, and those that follow from them.

```mermaid
flowchart BT
  accTitle: A plan as claims, with AND, OR, and NOT
  NY["Alice is in New York on Tuesday"]
  LDN["Alice is in London on Tuesday"]
  R4["Room 4 in New York is booked for Tuesday"]
  R5["Room 5 in New York is booked for Tuesday"]
  ROOM["A room in New York is booked for Tuesday"]
  MEET["Alice meets the client in New York on Tuesday"]
  g1(["⇒"])
  g2(["⇒"])
  g3(["⇒"])
  n1{{"NOT"}}
  NY -- "and" --> g1
  ROOM -- "and" --> g1
  g1 --> MEET
  R4 --> g2
  R5 --> g3
  g2 -- "or" --> ROOM
  g3 -- "or" --> ROOM
  NY --> n1
  LDN --> n1
```

- Each box is a claim, and each ⇒ says that its premises give its conclusion.
- A NOT says that its premises are not all true: Alice is not in two cities on one day.
- A machine runs on each claim and proves it or does not: a calendar, a booking system, a script, a model, or a program that asks a person.
- A claim that no machine has proved is work to do.

Planning already uses this logic, mostly unwritten, and Praxis writes it down.

## Install

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install --HEAD sunyang713/praxis/praxis
```

Praxis signs each action that you write with your SSH key, and checks each signature. [Installing](docs/02-install.md) lists the key files that Praxis reads, a build from source, and the other requirements.

## Try it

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

`praxis tui` shows the store in the terminal, and `praxis wui` shows it in a web browser. [A first store](docs/03-first-store.md) explains each command.

## With Claude Code

The plugin adds skills that write claims, run the machines, and read the store, and the starter machines ask a model through Claude Code's `claude` command:

```sh
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

A session uses the nearest `.praxis` in or above the folder that it starts in, or `~/.praxis` when there is none, so `praxis init` in a new folder makes a separate store for a trial. In a session, the request `Use praxis to ingest notes.md and show me its contradictions.` writes the file as one claim and each proposition that it states as a claim, checks each proposition against the file and against the store's claims, and reports the statements that cannot all be true. [A first session](docs/01-first-session.md) gives every step.

## Learn more

- [A first session](docs/01-first-session.md): the first page to read, with every step from installing Praxis to a document's contradictions.
- [docs/](docs/README.md): every page, in two reading orders. The first order covers claims, machines, the work, revisions, and git; the second covers strategies, such as the four loops, levels, the search, and giving up a claim.
- [SPEC.md](SPEC.md): the design of Praxis.
- [CONTRIBUTING.md](CONTRIBUTING.md): where to report a defect or ask a question.

Praxis is at version 0.0.0, and its license is [AGPL-3.0-only](LICENSE).
