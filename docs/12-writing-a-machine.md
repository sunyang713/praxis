# Writing a machine

A machine is a program together with a key that signs the exits of its runs, and the program is any executable that reads a claim's context on stdin: the claim's statement, or the statements of the claim's premises and conclusion. The program writes a trace, its account of the run, on stderr, and exits 0 when it proves the claim and with any other code when it does not. Praxis names a program by the SHA-256 of its bytes and keeps one key for each hash, so you trust a machine and assign it as the exact file it is. Write every setting of the machine, such as its model and its prompt, into the program's own bytes, so that a change to a setting produces another machine.

`praxis work` builds the context, runs the program, prints the trace on its own standard error, and writes a `sign` action under the machine's key, of exit 0 for the exit code 0 and of exit 1 for any other code. The key is the one that `praxis view machine` made. The program itself reads no key and opens no store: it reads its context and exits.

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
| Any other code | the machine did not prove the claim, which is no proof that the claim is false | writes a `sign` of `exit 1` |
| None, because a signal or the time limit ended the run | the run failed | writes no `sign`, and does not run the machine on the claim again in the same command |

Have the machine exit 1 when it is unsure, when the claim is not of a form that it checks, and when it fails, as when a model returns no answer: a code other than 0 states only that the machine did not prove the claim. Decide from the context alone that a claim is not of the machine's form, before the machine asks a model or a person, and assign the machine the claims of its form, so that `praxis work` does not run it on the others.

## A machine that computes

A machine of two lines proves a sum such as "2 + 2 = 4", and exits 1 on a wrong sum and on any other statement:

```sh
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 1; test "$(expr "$a" + "$b")" -eq "$c"; }
```

`sed -n 2p` reads the context's second line, which is the statement when the statement is one line.

## A machine that asks a model

Name the model, the effort, and the prompt in the machine's own bytes. To ask a model whether a NOT's premises can all be true, run Claude Code's `claude` with a JSON schema for the reply, and read the reply's `proved` with `jq`. The machine exits 1 on a statement and on a claim with a conclusion before it asks the model:

```sh
#!/usr/bin/env sh
context=$(cat)
case $context in statement*) exit 1 ;; esac
printf '%s\n' "$context" | grep -q '^conclusion [0-9][0-9]*$' && exit 1
answer=$(printf '%s' "$context" | claude -p --model claude-haiku-5-5 --effort low \
  --output-format json --json-schema '{"type":"object","properties":{"proved":{"type":"boolean"}},"required":["proved"]}' \
  'The input is records of premises. Say proved true when they cannot all be true together, and false when they can.')
printf '%s' "$answer" | jq -r '.result' >&2
case $(printf '%s' "$answer" | jq -r '.structured_output.proved') in
  true) exit 0 ;;
  false) exit 1 ;;
  *) exit 1 ;;
esac
```

The installed `entails`, `solver`, and `oracle` also ask a model, and are written in Rust. The installed `smt-decides` computes in place of asking: it links z3 and reads statements written in SMT-LIB, as [SMT-LIB statements](35-smt-lib.md) describes. [Machines](05-machines.md) lists them all.

## Trusting and running it

```sh
chmod +x mine
praxis view machine ./mine
praxis view trust <the machine's key>
praxis view assign <the machine's key> '<a query of the claims that it checks>'
praxis work px-1
praxis work
```

`praxis view machine` adds the program to your named view as a machine, makes the machine's key, and prints the named view's lines, among them the line `machine <key> <hash>` of the machine. `praxis view trust` makes the machine's exits count in your named view, and `praxis view assign` assigns the machine the claims that its query selects, such as `(image (converse premise) *)` for the claims with premises. `praxis work px-1` runs the machine on one claim that the query selects, and `praxis work` runs it on each such claim that your goals need. An edit to the file produces another machine, with another hash and another key, which your named view neither trusts nor assigns, so add the edited file, and trust and assign its key. [A changed machine](05-machines.md#a-changed-machine) shows which `sign` actions count in each named view after an edit.

## What a run covers

A run's result holds for what the machine read. A machine that computes from its context alone returns the same exit to every agent that runs it, as a calculator does. A machine that reads a source, such as a repository or a web page, proves a claim whose premise is the source's statement of one version, and the result stays true of that version. When the source has a later version, the agent writes the claims again with the later version as their premise, and the machine runs on the new claims. [Git](11-git.md) shows the case of a commit.
