# Writing a machine

A machine is any executable that reads a claim's context on stdin: the claim's statement, or the statements of the claim's premises and conclusion. The machine writes a trace, its account of the run, on stderr, and exits 0 when it proves the claim, 1 when it does not, and any other code when it failed or the claim is not one it proves, which gives nothing to sign. Praxis names a machine by the SHA-256 of its bytes, so you trust, assign, and revise a machine as the exact file it is. Write every setting of the machine, such as its model and its prompt, into the machine's own bytes, so that a change to a setting produces another machine.

```mermaid
flowchart LR
  accTitle: A machine's input and outputs
  C[/"the claim's context, on stdin"/]
  M[["the machine"]]
  T[/"the trace, on stderr"/]
  E[/"the exit: 0 proved, 1 not proved, other: nothing to sign"/]
  S[/"praxis work signs exit 0 or exit 1"/]
  C -->|read by| M
  M -->|writes| T
  M -->|ends with| E
  E -->|read by| S
```

The box with doubled sides is the machine, each parallelogram is a thing outside the graph, and each arrow names how the two parts relate. The diagram is drawn by hand.

`praxis work` builds the context, runs the machine, prints the trace on its own standard error, and writes the exit as a `sign` action under the key of the agent that runs `praxis work`. The machine itself has no key and opens no store: it reads its context and exits.

## The context

The context is a sequence of records, each a word, a space, the length of the value in bytes, a newline, and the value. The length marks where each value ends, so a value may contain any bytes, newlines among them.

| Record | Value | Present |
|---|---|---|
| `statement` | the claim's statement | for a claim with no premises |
| `premise` | one premise's statement | once for each premise, in the order of the premises' ids |
| `conclusion` | the conclusion's statement | when the claim has a conclusion |

The context of a claim with no premises, "2 + 2 = 4", is one `statement` record:

```text
statement 9
2 + 2 = 4
```

The context of a claim with premises, `{a, b} ⇒ c`, contains a `premise` record for each premise and a `conclusion` record. The context of a NOT, `{a, b}` with no conclusion, contains the same records without the `conclusion` record:

```text
premise 26
Alice is in New York today
premise 44
A room in New York is booked for Alice today
conclusion 40
Alice meets the client in New York today
```

```text
premise 26
Alice is in New York today
premise 24
Alice is in London today
```

The context contains statements alone, with no id, no proof of a premise, and nothing else of the store, so a machine proves a claim from the statements alone.

## The exit

| Exit | Means | `praxis work` |
|---|---|---|
| 0 | the machine proved the claim | writes a `sign` of `exit 0` |
| 1 | the machine did not prove the claim; exit 1 is no proof that the claim is false | writes a `sign` of `exit 1` |
| any other, or a signal, or the time limit | the claim is not one the machine proves, or the machine failed | writes no `sign`, and the assignment stays unsigned |

Have the machine exit 1 when it is unsure, since exit 1 states only that the machine did not prove the claim. Have it exit above 1 for a claim of a shape it does not prove, such as a claim with no premises given to a machine that reads premises, and for a failure, such as a model that gives no answer.

## A machine that computes

A machine of two lines proves a sum such as "2 + 2 = 4", exits 1 on a wrong sum, and exits 2 on any other statement, which gives nothing to sign:

```sh
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 2; test "$(expr "$a" + "$b")" -eq "$c"; }
```

`sed -n 2p` reads the context's second line, which is the statement when the statement is one line.

## A machine that asks a model

Name the model, the effort, and the prompt in the machine's own bytes. To ask a model whether a NOT's premises can all be true, run Claude Code's `claude` with a JSON schema for the reply, and read the reply's `proved` with `jq`:

```sh
#!/usr/bin/env sh
context=$(cat)
answer=$(printf '%s' "$context" | claude -p --model claude-haiku-5-5 --effort low \
  --output-format json --json-schema '{"type":"object","properties":{"proved":{"type":"boolean"}},"required":["proved"]}' \
  'The input is records of premises. Say proved true when they cannot all be true together, and false when they can.')
printf '%s' "$answer" | jq -r '.result' >&2
case $(printf '%s' "$answer" | jq -r '.structured_output.proved') in
  true) exit 0 ;;
  false) exit 1 ;;
  *) exit 2 ;;
esac
```

The installed `entails`, `solver`, and `oracle` also ask a model, and are written in Rust. [Machines](05-machines.md) lists them.

## Trusting and assigning it

```sh
chmod +x mine
praxis trust ./mine
praxis assign px-1 ./mine
praxis work
```

The store contains the bytes it was given, and an edit to the file produces another machine, with another hash, that no assignment names. To make the earlier machine's assignments apply to the edited machine, write the edited machine as a revision of the earlier one: `praxis revise --machine ./mine --revises <the earlier machine's hash>`. The command also adds the edited machine to each of your named views that trusts the earlier machine and your key. [A changed machine](05-machines.md#a-changed-machine) shows which `sign` actions count in each named view after the revision.

## What a run covers

A run's result holds for what the machine read. A machine that computes from its context alone gives the same exit to every agent that runs it, as a calculator does. A machine that reads a source, such as a repository or a web page, proves a claim whose premise is the source's statement of one version. When the source has a later version, the agent that tracks the source writes the later version as a revision of the earlier one. The revision starts the work again once the programs [`propagate-claim` and `propagate-revise`](18-command-line.md#propagate-claim-and-propagate-revise) have propagated it to each claim that names the earlier version. [Git](13-git.md) shows the case of a commit.
