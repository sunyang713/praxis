---
name: praxis-work
description: Set up Praxis for a first session, and run the machines on the claims that the goals need so that each claim is proved or not proved. Use at the start of a session that uses Praxis, after writing claims and goals, when the person asks to check or prove what is in the store, or when a reply says that a named view does not trust a machine's key.
---

# The loop of work

A machine, a program with a key of its own that proves a claim or does not, runs only when an agent runs it, so a claim stays unproved until you run `praxis work`. The goals of a named view are the claims that the person wants accepted. They need each goal, every claim that concludes a needed statement, and that claim's premises. `praxis work` runs each assigned machine of the named view once on each needed claim that the named view does not set aside, and records the exit in a `sign` action, signed with the machine's own key: exit 0 when the machine proved the claim, exit 1 when it did not, and exit 77, a decline, when the claim is not of a form that the machine checks. A named view names the person's choices, and a `sign` counts in it when it trusts the key that signed it.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- `praxis work` prints one line for each run on standard output, which names the run's machine by the first eight digits of its key, and each machine's trace, under a line `trace of` and the run, on standard error. Append the traces to a file outside the person's folder, as `praxis work 2>>/tmp/praxis-traces`, and read a trace only where you need a machine's reasons. State the reasons in a sentence of your own.

## The first session

Run each command of this section in a shell, in the folder where the person works. The machines that Praxis installs are files in the folder that `praxis help --machines` prints. In the commands, `<entails>` and `<git-entails>` stand for the paths of the files of those names in that folder.

1. Make the store where none is found: run `praxis query accepted`. If the command exits 1 with a line that says `no store in` and names `praxis init`, run `praxis init`, which makes the store, the folder `.praxis`, in the folder that the command runs in. The store's folder contains the store's claims and log, its private keys, its named views, and the programs of its machines.
2. Make the person's key where it is absent: run `praxis key --public me`, which prints the key of the private key named `me` as 64 hexadecimal digits. If the command fails because the store's folder has no file `.praxis/keys/me`, run `praxis key me`, which makes the private key and prints its key. In the commands, `<me>` stands for those 64 digits. The plugin starts the MCP server as `praxis mcp --key me`, so `me` is the key that signs each claim that a session writes. Praxis has no default key.
3. Trust that key in the person's own named view, `default`, where the named view lacks it: if this session made the key, or the store's folder has no file `.praxis/views/default`, run `praxis view trust <me>`, which prints the named view's lines. A server that started before the store existed has exited, and a server that started before the key existed refuses each write. Until the client starts the server again, write a claim in the shell with `praxis claim --key me "<statement>"`, and ask the person to start the server again in the client.
4. Add the starter machines to the person's own named view and to the named view `what-if`:
   ```sh
   praxis view machine <entails>
   praxis view machine <git-entails>
   praxis view machine --view what-if <entails>
   praxis view machine --view what-if <git-entails>
   ```
   Each command copies the program into the store's folder, makes the machine's key there when the folder has none, and prints the named view's lines. A line `machine KEY HASH` gives a machine's key beside the hash of the machine's program, which `shasum -a 256 <file>` prints. In the commands, `<entails key>` and `<git-entails key>` stand for the two keys.
5. Trust the machines' keys in both named views with the Praxis tool `trust`. The tool asks the person in a dialog, and changes a named view only when the person accepts:
   - `trust {trust: ["<entails key>", "<git-entails key>"]}`
   - `trust {view: "what-if", trust: ["<me>", "<entails key>", "<git-entails key>"]}`

   Each reply says whether the person accepted, and lists the named view's lines. If the reply says that the client cannot ask the person, show the person the commands that the reply names, to run in a terminal.
6. Assign the machines in both named views, which a session may do on its own:
   ```sh
   praxis view assign <git-entails key> <entails key>
   praxis view assign --view what-if <git-entails key> <entails key>
   ```
   `praxis work` runs both on every needed claim: `git-entails` declines a claim that names no commit, and `entails` declines a statement. Where both check a claim and one proves it and the other does not, the claim is contested.
7. Run the work: `praxis work 2>>/tmp/praxis-traces`, then `praxis work --view what-if 2>>/tmp/praxis-traces`.
8. Tell the person, in a few lines, what the setup did: the store and the key that it made, the machines whose keys each named view trusts now, by name, the assigned machines, and what the work ran.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, a claim with premises and no conclusion that states its premises are not all true, by asking a model about the statements alone |
| `solver` | a claim with premises, or a NOT, by asking a model to translate the statements into SMT-LIB and asking the solver `z3` whether they can all be true |
| `oracle` | any claim, by asking a model whether the claim is true |
| `git-entails` | a claim with premises exactly one of which is a commit, by asking a model that reads that commit's files |

The named view `what-if` reads a what-if: the skill `praxis-what-if` signs exit 0 on a claim with a key kept for the what-if, which the named view `what-if` alone trusts, so the claim is accepted there and nowhere else. A later release of Praxis may install machines with other bytes, and a machine with other bytes is another machine with another key: add it with `praxis view machine`, ask the person to trust its key, assign it, and remove the earlier machine with `praxis view assign --remove <its key>`. Add `solver` or `oracle` to a named view in the same way.

## Running

Run the work after each batch of writes, so that what you wrote is proved or not proved before you read it.

```sh
praxis work 2>>/tmp/praxis-traces                      # the person's own named view
praxis work --view what-if 2>>/tmp/praxis-traces       # the named view of the what-if
praxis work '(match "deploy")' 2>>/tmp/praxis-traces   # only the claims a query selects
praxis work px-7 2>>/tmp/praxis-traces                 # one claim
```

`praxis work` prints a line for each run, proved, not proved, declined, or no sign, on standard output, and the machine's trace on standard error, and reads the store again after each run. It runs a machine on a claim once: it skips a machine whose key already has a `sign` on the claim, since the store takes one `sign` for each key and claim, so a second `praxis work` directly after a first runs nothing. With no query and no goal in the named view, it prints `nothing to work`: set a goal with `praxis view goal px-N` or with `mutate {goals: ["px-N"]}`. In a named view that assigns no machine, it runs nothing and prints nothing: assign the machines as step 6 of the first session does.

A claim that no assigned machine proved needs a change that the work cannot make: a division into premises, or a different claim, which the skill `praxis-write` writes.

## The claims that wait for the person

A statement that no machine checks waits for the person's own judgement, which is a `sign` under the person's key. List the needed statements that are not accepted and that no claim concludes:

```sh
praxis query '(minus (minus (minus needed accepted) aside) (union (image (converse premise) *) (image conclusion *)))'
```

For each claim that only the person can judge, tell the person the claim's number and its words, and ask for the person's judgement. Your session acts for the person, so sign the judgement that the person states with the person's key: `praxis sign --key me px-N 0` where the person judges the claim true, and `praxis sign --key me px-N 1` where the person judges it not proved. Sign only the judgement that the person stated.

## After the work

Read what changed with `praxis diff <the store's last action before the work>`, or with the skill `praxis-read`. Report the claims proved, the claims not proved with the reason that each trace states, in a sentence of your own, and the claims that wait for the person, each claim by its number and its words. `praxis query work-left` lists the needed claims on which an assigned machine still has to run.
