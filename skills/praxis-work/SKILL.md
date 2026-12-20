---
name: praxis-work
description: Set up Praxis for a first session, and run the machines on the claims that the goals need so that each claim is proved or not proved. Use at the start of a session that uses Praxis, after writing claims and goals, when the person asks to check or prove what is in the store, or when a reply says that a named view does not trust a machine.
---

# The loop of work

A machine, a program that proves a claim or does not, runs only when an agent runs it, so a claim stays unproved until you run `praxis work` or `praxis run`. The goals of a named view are the claims that the person wants accepted. They need each goal, every claim that concludes a needed statement, and that claim's premises, and the work left is the needed claims that are neither accepted nor set aside. `praxis work` runs the machines of the named view's machine order on each claim of the work left, in order, until one exits with a code other than 77, and records an exit of 0 or 1 in a `sign` action, signed with the person's key: exit 0 when the machine proved the claim, and exit 1 when it did not. A named view names the person's choices, and a `sign` counts in it when it trusts both the machine that the `sign` names and the key that signed it.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- `praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where you need a machine's reasons. State the reasons in a sentence of your own.

## The first session

Run each command of this section in a shell. The machines that Praxis installs are files in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints. In the commands, `<entails>`, `<git-entails>`, `<solver>`, `<oracle>`, and `<what-if>` stand for the paths of the files of those names in that folder.

1. Check the key: run `praxis query accepted`. If the command fails because none of the key files that Praxis reads is in `~/.ssh`, tell the person to make a key with `ssh-keygen -t ed25519` in a terminal of their own, or with `! ssh-keygen -t ed25519` in Claude Code, and wait until the person has made it. The person makes the key in `~/.ssh`; you name the command.
2. Trust the starter machines in the person's own named view, `default`, and in the named view `what-if`, with the Praxis tool `trust`. The tool asks the person in a dialog, and changes a named view only when the person accepts:
   - `trust {trust: ["<entails>", "<git-entails>", "<solver>", "<oracle>"]}`
   - `trust {view: "what-if", trust: ["<what-if>", "<entails>", "<git-entails>", "<solver>", "<oracle>"]}`

   Each reply says whether the person accepted, and lists the named view's lines. A new named view trusts the person's key and the person's own machine, the machine that asks the person. If the reply says that the client cannot ask the person, show the person the commands that the reply names, to run in a terminal.
3. Set the machine order of both named views, which a session may do on its own:
   ```sh
   praxis view order <git-entails> <entails>
   praxis view order --view what-if <git-entails> <entails>
   ```
   `git-entails` exits 77 on a claim that names no commit, so `entails` is the machine of every other claim with premises.
4. Run the work: `praxis work 2>>/tmp/praxis-traces`, then `praxis work --view what-if 2>>/tmp/praxis-traces`.
5. Tell the person, in a few lines, what the setup did: the key that Praxis signs with, the machines that each named view trusts now, by name, the machine order, and what the work ran.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, a claim with premises and no conclusion that states its premises are not all true, by asking a model about the statements alone |
| `solver` | a claim with premises, or a NOT, by asking a model to translate the statements into SMT-LIB and asking the solver `z3` whether they can all be true |
| `oracle` | any claim, by asking a model whether the claim is true |
| `git-entails` | a claim with premises exactly one of which is a commit, by asking a model that reads that commit's files |
| `what-if` | every claim it runs on; only the named view `what-if` trusts it |

The named view `what-if` trusts the what-if machine, so it reads a what-if, a view in which each claim that the what-if machine ran on is accepted. Keep the what-if machine out of the person's own named view and out of every machine order. A later release of Praxis may install machines with other bytes, and a machine with other bytes is another machine: ask the person to trust it, and set the machine order again.

## Running

Run the work after each batch of writes, so that what you wrote is proved or not proved before you read it.

```sh
praxis work 2>>/tmp/praxis-traces                      # the person's own named view
praxis work --view what-if 2>>/tmp/praxis-traces       # the named view of the what-if
praxis work '(match "deploy")' 2>>/tmp/praxis-traces   # only the claims a query selects
praxis run px-7 <solver> 2>>/tmp/praxis-traces         # one machine on one claim
```

`praxis work` prints a line for each run, proved, not proved, or no sign, on standard output, and the machine's trace on standard error, and reads the store again after each run, so a statement that one run makes derived leaves the work left in the same pass. It skips a claim whose machine already has a `sign` that counts or that the person's key signed, since the store takes one `sign` for each key, machine, and claim. With no goal in the named view, it prints `nothing to work`: set a goal with `praxis view goal px-N` or with `mutate {goals: ["px-N"]}`.

A claim that its machine did not prove needs a change that the work cannot make: a division into premises, or a different claim, which the skill `praxis-write` writes.

## The claims that wait for the person

The person's own machine asks the person at a terminal, and your shell has no terminal. List the statements of the work left that no claim concludes:

```sh
praxis query '(minus work-left (union (image (converse premise) *) (image conclusion *)))'
```

Tell the person to run `praxis run px-N` in a terminal of their own for each claim that only the person can prove, and to answer `y` or `n`.

## After the work

Read what changed with `praxis diff <the store's last action before the work>`, or with the skill `praxis-read`. Report the claims proved, the claims not proved with the reason that each trace states, in a sentence of your own, and the claims that wait for the person, each claim by its number and its words. The work left is `praxis query work-left`.
