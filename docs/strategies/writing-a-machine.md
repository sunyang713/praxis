# Writing a machine

A machine is any executable that reads a claim's context on stdin, writes a trace on stderr, and exits 0 when it proves the claim, 1 when it does not, and any other code when there is nothing to sign. Praxis names a machine by the SHA-256 of its bytes, so a machine is trusted, assigned, and revised as the file it is, and every setting it has, such as a model or a prompt, is part of those bytes.

```mermaid
flowchart LR
  C["the claim's context, on stdin"]
  M["the machine"]
  T["the trace, on stderr"]
  E["the exit: 0 proved, 1 not proved, other: nothing to sign"]
  S["praxis work signs exit 0 or exit 1"]
  C --> M
  M --> T
  M --> E
  E --> S
```

`praxis work` builds the context, runs the machine, prints the trace, and signs the exit with the agent's key. A machine holds no key and reaches no store.

## The context

The context is records, each a word, a space, the length of the value in bytes, a newline, and the value. A length, not a delimiter, ends each value, so a value may hold any bytes.

| Record | Holds | Present |
|---|---|---|
| `statement` | the claim's statement | always; empty for a claim with premises |
| `premise` | one premise's statement | once for each premise, in the order of the premises' ids |
| `conclusion` | the conclusion's statement | when the claim has a conclusion |

A claim with no premises, "2 + 2 = 4":

```text
statement 9
2 + 2 = 4
```

A claim with premises, `{a, b} ⇒ c`, and a NOT, `{a, b}` with no conclusion:

```text
statement 0
premise 26
Alice is in New York today
premise 44
A room in New York is booked for Alice today
conclusion 40
Alice meets the client in New York today
```

```text
statement 0
premise 26
Alice is in New York today
premise 24
Alice is in London today
```

The context holds statements only, never an id, a proof of a premise, or anything of the store, so a machine proves a claim from the claim alone.

## The exit

| Exit | Means | `praxis work` |
|---|---|---|
| 0 | the machine proved the claim | signs `exit 0` |
| 1 | it did not prove the claim, which is no proof that the claim is false | signs `exit 1` |
| any other, or a signal, or the time limit | it ran on a claim it does not prove, or it failed | signs nothing, and the assignment waits |

A machine that is unsure exits 1. An exit above 1 is for a claim of a shape the machine does not prove, such as a claim with no premises given to a machine that reads premises, or for a failure, such as a model that gives no answer.

## A machine that computes

This machine proves a sum such as "2 + 2 = 4", exits 1 on a wrong sum, and gives nothing to sign on any other statement:

```sh
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 2; test "$(expr "$a" + "$b")" -eq "$c"; }
```

`sed -n 2p` takes the second line, the statement, of a context whose statement is one line.

## A machine that asks a model

A machine that asks a model names its model, its effort, and its prompt in its own bytes. This one asks Claude Code's `claude` whether a NOT's premises can all hold, and reads a yes or no from a reply held to a schema; it needs `jq`:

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

The installed `entails`, `solver`, and `oracle` are machines of this kind, written in Rust; [Machines](../05-machines.md) lists them.

## Trusting and assigning it

```sh
chmod +x mine
praxis trust ./mine
praxis assign px-1 ./mine
praxis work
```

The store keeps the bytes it was given, so an edit to the file makes another machine, which runs on nothing until it is written as a revision of the earlier one: `praxis revise --machine ./mine --revises <the earlier machine's hash>`. [A changed machine](../05-machines.md#a-changed-machine) covers what each tag then reads.

## What a run covers

A run covers what the machine read. A machine that reads only its context gives the same exit to every agent that runs it, as a calculator does. A machine that reads a source, such as a repository or a web page, proves a claim whose premise is the source's statement of one version, so a later version of the source is a revision that starts the work again; [Git](../08-git.md) shows the case of a commit.
