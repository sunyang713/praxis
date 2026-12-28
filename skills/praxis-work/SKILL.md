---
name: praxis-work
description: Set up Praxis for a first session, and run the machines on the claims that the goals need so that each claim is proved or not proved. Use at the start of a session that uses Praxis, after writing claims and goals, when the person asks to check or prove what is in the store, or when a reply says that a named view does not trust a machine's key.
---

# The loop of work

A machine, a program with a key of its own that proves a claim or does not, runs only when an agent runs it, so a claim stays unproved until you run the loop of work. Praxis has two MCP servers: `praxis mcp` has one tool for each command of the top level of `praxis`, and `praxis view mcp` has one tool for each command under `praxis view`, which are `trust`, `aside`, `goal`, `assign`, `machine`, and `name`. A tool has its command's word, arguments, and description, and the tool `work` of `praxis mcp` runs the loop as `praxis work` does. The goals of a named view are the claims that the person wants accepted. They need each goal, every claim that concludes a needed statement, that claim's premises, and every NOT whose premises are all needed, whichever key wrote the NOT. `praxis work` runs each assigned machine of the named view once on each needed claim that the machine's query selects and that the named view does not set aside, and records the exit in a `sign` action, signed with the machine's own key: exit 0 when the machine proved the claim, and exit 1 when it did not. A named view names the person's choices, and a `sign` counts in it when it trusts the key that signed it.

## What the person sees

The person reads your replies and sees each command that you run, so keep both plain and short:

- In a reply, name a claim by its number and its own words, such as px-6, "Deploys to production run only on weekdays", and a machine by its name, such as `entails`. Leave ids and hashes out of every reply.
- In a command, name a claim by its number once you know the number. Where your shell takes a description of a command, describe what the command does in the person's words. Write no script file.
- The tool `work` answers with one line for each run, which names the run's machine by the first eight digits of its key, and each machine's trace under a line `trace of` and the run. Read a trace only where you need a machine's reasons, and state the reasons in a sentence of your own.

## The first session

Call the Praxis tools for each step of this section: `trust`, `machine`, and `assign` are tools of `praxis view mcp`, and every other tool of this section is a tool of `praxis mcp`. The machines that Praxis installs are files in the folder that `praxis help --machines` prints in a shell, the one command of this section that has no tool. In the calls, `<entails>` and `<git-entails>` stand for the absolute paths of the files of those names in that folder.

1. Make the store where none is found: call `query {query: "accepted"}`. If the tool answers with a line that says `no store in` and names `praxis init`, call `init {}`, which makes the store, the folder `.praxis`, in the folder where the session started. The store's folder contains the store's claims and log, its private keys, its named views, and the programs of its machines.
2. Make the person's key where it is absent: call `key {public: true, name: "me"}`, which answers with the key of the private key named `me` as 64 hexadecimal digits. If the tool answers with an error because the store's folder has no file `.praxis/keys/me`, call `key {name: "me"}`, which makes the private key and answers with its key. In the calls, `<me>` stands for those 64 digits. The plugin starts the two MCP servers as `praxis mcp --key me` and `praxis view mcp`, so `me` is the key that signs each write of a session. Praxis has no default key.
3. Trust that key in the person's own named view, `default`, where the named view lacks it. Each MCP server looks for the store at each call of a tool, and `praxis mcp` reads the private key named `me` at each call, so the next call of a tool of `praxis mcp` after steps 1 and 2 finds the store and the key that this session made, and where the store's folder has no file `.praxis/views/default`, that call makes the file with the key of `me` trusted. Where the file exists and has no line `trust <me>`, call `trust {key: ["me"]}`, which takes the key by the name of its private key, asks the person and answers with the named view's lines.
4. Add the starter machines to the person's own named view and to the named view `what-if`:
   - `machine {program: "<entails>"}`
   - `machine {program: "<git-entails>"}`
   - `machine {view: "what-if", program: "<entails>"}`
   - `machine {view: "what-if", program: "<git-entails>"}`

   Each call copies the program into the store's folder, makes the machine's key there when the folder has none, and answers with the named view's lines. A line `machine KEY HASH` gives a machine's key beside the hash of the machine's program, which `shasum -a 256 <file>` prints. The tools `trust` and `assign` take the path of a machine's program in the place of the machine's key, so the calls below name each machine by `<entails>` or `<git-entails>`.
5. Trust the machines' keys in both named views with the Praxis tool `trust` of `praxis view mcp`. The tool asks the person in a dialog, and changes a named view only when the person accepts:
   - `trust {key: ["<entails>", "<git-entails>"]}`
   - `trust {view: "what-if", key: ["me", "<entails>", "<git-entails>"]}`

   Each answer says that the person did not accept, or lists the named view's lines after the change. If the answer says that the client cannot ask the person, show the person the command that the answer names, to run in a terminal.
6. Assign each machine the claims of the form that it checks, in both named views, which a session may do on its own. A call takes one machine and one query:
   - `assign {key: ["<entails>"], query: "(image (converse premise) *)"}`
   - `assign {key: ["<git-entails>"], query: "(image (converse premise) (match \"committer \"))"}`
   - `assign {view: "what-if", key: ["<entails>"], query: "(image (converse premise) *)"}`
   - `assign {view: "what-if", key: ["<git-entails>"], query: "(image (converse premise) (match \"committer \"))"}`

   The first query selects the claims with premises, and the second the claims with a premise that is a commit, whose bytes contain the word `committer` and a space. The tool `work` runs each machine on the needed claims that its query selects. A machine that runs on a claim of another form does not prove the claim and signs exit 1 on it, which contests the claim where another machine proves it. Where both machines check a claim and one proves it and the other does not, the claim is contested.
7. Run the work: `work {}`, then `work {view: "what-if"}`.
8. Tell the person, in a few lines, what the setup did: the store and the key that it made, the machines whose keys each named view trusts now, by name, the assigned machines, and what the work ran.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, a claim with premises and no conclusion that states its premises are not all true, by asking a model about the statements alone |
| `solver` | a claim with premises, or a NOT, by asking a model to translate the statements into SMT-LIB and asking the solver `z3` whether they can all be true |
| `oracle` | any claim, by asking a model whether the claim is true |
| `git-entails` | a claim with premises exactly one of which is a commit, by asking a model that reads that commit's files |

The named view `what-if` reads a what-if: the skill `praxis-what-if` signs exit 0 on a claim with a key kept for the what-if, which the named view `what-if` alone trusts, so the claim is accepted there and nowhere else. A later release of Praxis may install machines with other bytes, and a machine with other bytes is another machine with another key: add it with the tool `machine` of `praxis view mcp`, ask the person to trust its key, assign it the earlier machine's query, and remove the earlier machine with `assign {remove: true, key: ["<its key>"]}`. Add `solver` or `oracle` to a named view in the same way.

## Running

Run the work after each batch of writes, so that what you wrote is proved or not proved before you read it.

| To work | Call |
|---|---|
| The claims that the goals of the person's own named view need | `work {}` |
| The claims that the goals of the named view of the what-if need | `work {view: "what-if"}` |
| Only the claims that a query selects | `work {query: ["(match \"deploy\")"]}` |
| One claim | `work {query: ["px-7"]}` |
| The needed claims, with a time limit of 60 seconds for each run | `work {limit: 60}` |

The tool `work` answers with a line for each run, proved, not proved, or no sign, and the machine's trace under it, and reads the store again after each run. It runs a machine on the claims that the machine's query selects, and on a claim once: it skips a machine whose key already has a `sign` on the claim, since the store takes one `sign` for each key and claim, so a second call directly after a first runs nothing. With no query and no goal in the named view, it answers `nothing to work`: set a goal with the tool `goal` of `praxis view mcp`, `goal {claim: ["px-N"]}`. In a named view that assigns no machine, it runs nothing and answers with nothing: assign the machines as step 6 of the first session does.

A claim that no assigned machine proved needs a change that the work cannot make: a division into premises, or a different claim, which the skill `praxis-write` writes.

## The claims that wait for the person

A statement that no machine checks waits for the person's own judgement, which is a `sign` under the person's key. List the needed statements that are not accepted and that no claim concludes:

```text
query {query: "(minus (minus (minus needed accepted) aside) (union (image (converse premise) *) (image conclusion *)))"}
```

For each claim that only the person can judge, tell the person the claim's number and its words, and ask for the person's judgement. Your session acts for the person, so sign the judgement that the person states with the tool `sign`, which signs with the person's key: `sign {claim: "px-N", exit: "0"}` where the person judges the claim true, and `sign {claim: "px-N", exit: "1"}` where the person judges it not proved. Sign only the judgement that the person stated.

## After the work

Read what changed with `diff {first_action: "<the store's last action before the work>"}`, or with the skill `praxis-read`. Report the claims proved, the claims not proved with the reason that each trace states, in a sentence of your own, and the claims that wait for the person, each claim by its number and its words. `query {query: "work-left"}` lists the needed claims on which an assigned machine still has to run.
