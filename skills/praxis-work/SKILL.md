---
name: praxis-work
description: Set up Praxis for a first session, and run the machines on the claims assigned to them so that each claim is proved or not proved. Use at the start of a session that uses Praxis, after writing claims and assignments, when the person asks to check or prove what is in the store, or when a reply says that a named view lacks a machine.
---

# The loop of work

An assignment asks that a machine, a program that proves a claim or does not, run on a claim. A machine runs only when an agent runs it, so a claim and its assignment stay unproved until you run `praxis work`. `praxis work` records each run's exit in a `sign` action, signed with the person's key: exit 0 when the machine proved the claim, and exit 1 when it did not. A named view is a name for a set of the machines and the keys that the person trusts, and a `sign` counts in it when it has both the machine that the `sign` names and the key that signed it.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- `praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where you need a machine's reasons. State the reasons in a sentence of your own.

## The first session

Run each command of this section in a shell. The machines that Praxis installs are files in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. In the commands, `<entails>`, `<solver>`, `<oracle>`, and `<what-if>` stand for the paths of the files of those names in that folder.

1. Check the key: run `praxis query accepted`. If the command fails because none of the key files that Praxis reads is in `~/.ssh`, tell the person to make a key with `ssh-keygen -t ed25519` in a terminal of their own, or with `! ssh-keygen -t ed25519` in Claude Code, and wait until the person has made it. The person makes the key in `~/.ssh`; you name the command.
2. Trust the starter machines in the person's own named view, `default`, and in the named view `what-if`, with the Praxis tool `trust`. The tool asks the person in a dialog, and changes a named view only when the person accepts:
   - `trust {trust: ["<entails>", "<solver>", "<oracle>"]}`
   - `trust {view: "what-if", trust: ["<what-if>", "<entails>", "<solver>", "<oracle>"]}`

   Each reply says whether the person accepted, and lists the named view's machines and keys. A new named view starts with the person's key and the person's own machine, the machine that asks the person, so the one machine of the list that is not a file of the call is the person's machine. Keep its hash for the claims that wait for the person. If the reply says that the client cannot ask the person, show the person the commands that the reply names, to run in a terminal.
3. Run the work: `praxis work 2>>/tmp/praxis-traces`, then `praxis work --view what-if 2>>/tmp/praxis-traces`.
4. Tell the person, in a few lines, what the setup did: the key that Praxis signs with, the machines of each named view now, by name, and what the work ran.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, a claim with premises and no conclusion that states its premises are not all true, by asking a model about the statements alone |
| `solver` | a claim with premises, or a NOT, by asking a model to translate the statements into SMT-LIB and asking the solver `z3` whether they can all be true |
| `oracle` | any claim, by asking a model whether the claim is true |
| `git-entails` | a claim with premises exactly one of which is a commit, by asking a model that reads that commit's files |
| `what-if` | every claim it runs on; only the named view `what-if` has it |

The named view `what-if` has the what-if machine, so it reads a what-if, a view in which the what-if machine proves each claim that it is assigned to. Keep the what-if machine out of the person's own named view. A later release of Praxis may install machines with other bytes, and a machine with other bytes is another machine, with no assignment. Write each such machine as a revision of the earlier one: `praxis revise --machine <file> --revises <the earlier machine's hash>`. The revision carries the earlier machine's assignments forward to the new machine, and adds the new machine to each named view that has the earlier machine and the person's key.

## Running

Run the work after each batch of writes, so that what you wrote is proved or not proved before you read it.

```sh
praxis work 2>>/tmp/praxis-traces                      # the person's own named view
praxis work --view what-if 2>>/tmp/praxis-traces       # the named view of the what-if
praxis work '(match "deploy")' 2>>/tmp/praxis-traces   # only the claims a query selects
```

`praxis work` runs each trusted machine on each current claim that is assigned to the machine, has no `sign` from the machine, and has every premise accepted. It prints a line for each run, proved, not proved, or no sign, on standard output, and the machine's trace on standard error, and reads the store again after each run, so a claim that one run makes ready runs in the same pass. A claim whose premises are not all accepted waits, and runs once its premises are accepted.

## The claims that wait for the person

The person's own machine asks the person at the terminal that `praxis work` runs in. Your shell has no terminal, so your run of that machine ends with no sign. List the claims that wait for the person, with the hash of the person's machine from step 2:

```sh
praxis query '(image (converse (minus assignment (union accept reject))) "<the person's machine>")'
```

Tell the person to run `praxis work` in a terminal of their own and to answer each claim with `y` or `n`.

## After the work

Read what changed with `praxis diff <the store's last action before the work>`, or with the skill `praxis-read`. Report the claims proved, the claims not proved with the reason that each trace states, in a sentence of your own, and the claims that wait for the person, each claim by its number and its words. The work still to do is each current claim that is not accepted and has no reject: `praxis query '(minus (minus current accepted) (image (converse reject) (image reject *)))'`.
