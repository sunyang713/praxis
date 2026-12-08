# Praxis

Praxis is the language of knowledge and work. A claim in Praxis is a proposition and a task at once: "Alice meets the client in New York on Tuesday" and "Bob approved payment P" are each true or false, and each is to do until a machine assigned to it gives a verdict. Meetings, approvals, releases, and the tickets of a tracker are all claims of this kind. A person, a model's session, a script, or a source such as git writes and reads claims through an interface: the command line, the terminal interface, the MCP server, or git's hook.

```mermaid
flowchart BT
  NY["Alice is in New York on Tuesday"]
  LDN["Alice is in London on Tuesday"]
  R4["Room 4 in New York is booked for Tuesday"]
  R5["Room 5 in New York is booked for Tuesday"]
  ROOM["A room in New York is booked for Tuesday"]
  MEET["Alice meets the client in New York on Tuesday"]
  g1(["⇒"])
  g2(["⇒"])
  g3(["⇒"])
  n1(["NOT"])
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

Each box is a claim, and each ⇒ is a claim that its premises give its conclusion. Two premises into one ⇒ are an AND: Alice meets the client when she is in New York and a room there is booked. Two ⇒ with one conclusion are an OR: a booking of room 4 or of room 5 is a booked room. A NOT states that its premises are not all true: Alice is not in both New York and London on Tuesday. Each claim is also a task, so until a machine accepts that a room is booked, booking one is work to do. A machine judges every claim, each ⇒ and NOT included, such as a calendar, a booking system, or a program that asks Alice, and Praxis computes what follows. Planning already uses this logic, mostly unwritten, and Praxis writes it down.

## Install

[Homebrew](https://brew.sh) builds Praxis from the formula in this repository, [`Formula/praxis.rb`](Formula/praxis.rb):

```sh
brew tap sunyang713/praxis https://github.com/sunyang713/praxis
brew trust sunyang713/praxis
brew install sunyang713/praxis/praxis
```

`make install` builds Praxis from a clone of this repository:

```sh
make install PREFIX="$HOME/.local"
```

With Homebrew, `$PREFIX` is the directory that `brew --prefix praxis` prints. The install puts the `praxis` command, which serves the command line, the terminal interface, and the MCP server, in `$PREFIX/bin` and the machines `command`, `follows`, `git`, `oracle`, and `what-if` in `$PREFIX/libexec/praxis/`. An install changes no store and no tag.

| Requirement | Needed for |
|---|---|
| Rust 1.100.1, the version in [`rust-toolchain.toml`](rust-toolchain.toml) | Building |
| An SSH key in `~/.ssh`: the first of `id_mldsa44_ed25519`, `id_ed25519`, `id_ecdsa`, and `id_rsa` | Signing every action |
| ssh-agent holding the key, after `ssh-add` | Signing with a key that has a passphrase |
| OpenSSH 10.6 or later first on `PATH` | Signing with an `ssh-mldsa44-ed25519` key |
| Claude Code's `claude` on `PATH` | The machines `follows` and `oracle`, and `git` on a claim with premises, which ask a model |
| `git` and `sh` on `PATH` | The machines `git` and `command` |

## A first store at the command line

A shell script of one line that checks sums is a complete machine. Run in an empty directory, a session writes the machine, three claims, and an assignment of each claim to the machine, then does the work and reads the result:

```sh
cat > sum <<'EOF'
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 2; test "$(expr "$a" + "$b")" -eq "$c"; }
EOF
chmod +x sum
praxis claim --store . "2 + 2 = 4"
praxis claim "2 + 2 = 5"
praxis claim "The sky is green"
praxis assign px-1 sum
praxis assign px-2 sum
praxis assign px-3 sum
praxis trust sum
praxis work
praxis query accepted
```

`praxis work` prints a line for each assignment it worked, with the first eight digits of the machine's hash:

```text
px-1 7778955c: accepted
px-2 7778955c: rejected
px-3 7778955c: no verdict, exit 2
```

Each command writes actions to the log, changes the reader's tag, or reads:

| Command | Writes | Result |
|---|---|---|
| `praxis claim --store . "2 + 2 = 4"` | A `claim` action | `.praxis/` in the directory, and the claim px-1; every later command finds this store the way git finds `.git` |
| `praxis claim`, twice more | Two `claim` actions | px-2 and px-3 |
| `praxis assign`, three times | Three `assign` actions | `sum` is to judge each claim |
| `praxis trust sum` | The tag `default`, outside the store | The tag trusts `sum` and the key in `~/.ssh` |
| `praxis work` | Two `sign` actions | `sum` accepts px-1 and rejects px-2, and gives no verdict on px-3, so nothing is signed for px-3 |
| `praxis query accepted` | Nothing | `px-1 [accepted] 2 + 2 = 4` |

The machine reads the statement from the second line of its context and exits 2 for a statement that is no sum, which leaves the assignment of px-3 unsigned. [SPEC's section on machines](SPEC.md#machines) states the whole contract.

## Fundamentals

Praxis has three fundamentals, and one equation relates them:

```text
accepted = reconcile(actions, machines, keys)
                     │        │         │
                     │        │         └── the keys this reader trusts
                     │        └──────────── the machines this reader trusts
                     └───────────────────── every claim, assignment, and signed verdict, from every writer
```

The actions are the store's log, and every reader reads the same log. The machines and keys are each reader's own choice, kept in a tag outside the store. Two readers who trust different machines or keys get different readings of one log, and neither reading changes the log.

### The log

A store is a log of signed actions, and the log is the store's only state. Every action carries the signature of the SSH key that wrote it, and the log checks the signature before it adds the action. An action is added once and never edited, and a correction is a new action. The log has five kinds of action:

| Action | Records |
|---|---|
| `claim` | A new claim |
| `revise` | A revision of a claim or a machine, with what it supersedes |
| `assign` | A standing order that a machine judge a claim |
| `withdraw` | The end of one or more assignments |
| `sign` | A machine's verdict on a claim, signed by whoever ran the machine |

A query, a diff, and the terminal interface each compute what they show from the set of actions.

### Machines

A machine is any executable. It reads a claim's context on stdin and gives its verdict as an exit code: 0 accepts, 1 rejects, and any other code gives no verdict. Praxis names a machine by the SHA-256 of its bytes, so an edited script is a different machine, and `praxis revise --machine <file> --supersedes <hash>` records the edit as a revision that takes over the earlier machine's assignments. The context of the claim "2 + 2 = 4" is two lines:

```text
statement 9
2 + 2 = 4
```

### Reconcile

`reconcile` computes which claims are accepted from three inputs: the set of actions, the machines the reader trusts, and the keys the reader trusts. A signed verdict counts only when the reader trusts both its machine and its key. A claim is accepted when a verdict that counts accepts it, or when it is the conclusion of an accepted claim whose premises are all accepted. A claim with an accept and a reject that both count is contested. A ticket tracker's states are readings of this kind, computed and never set: a ticket is a claim, a blocker a premise, and an assignee a machine assigned to the claim, and a ticket is to do while its assignment has no verdict and done once its claim is accepted.

One part of the meeting's graph reads two ways. A reader who trusts the calendar and the booking system reads Alice's trip as accepted and the room as work to do. A reader who trusts the what-if machine, which accepts every claim, reads the whole plan as supposed:

```mermaid
flowchart BT
  subgraph known["Read with the calendar and the booking system"]
    k1["Alice is in New York on Tuesday<br/>accepted"]:::accepted
    k2["A room in New York is booked for Tuesday<br/>to do"]:::todo
    k3["Alice meets the client in New York on Tuesday<br/>not accepted"]:::todo
    k1 --> k3
    k2 --> k3
  end
  subgraph supposed["Read with the what-if machine"]
    s1["Alice is in New York on Tuesday<br/>supposed"]:::supposed
    s2["A room in New York is booked for Tuesday<br/>supposed"]:::supposed
    s3["Alice meets the client in New York on Tuesday<br/>supposed"]:::supposed
    s1 --> s3
    s2 --> s3
  end
  classDef accepted fill:#d4edda
  classDef todo fill:#ffffff
  classDef supposed fill:#fff3cd
```

Green is accepted, white is not accepted, and yellow is supposed by the what-if machine. A tag lists what one reader trusts:

```text
machine 7778955c3d647eb393effc2678fe9f52e6148cce8b45b18d2f74f70744f7e72
key <the SHA-256 of a public key>
```

## Truth over time

A claim about code names the commit it was judged at, so a new commit starts the judgment again. The claim "the tests of praxis pass" is the conclusion of a claim with premises whose one premise is "master of praxis has reached commit A". Git's machine judges the premise, and a test machine judges the claim with premises.

| Event | Actions written | Does "the tests of praxis pass" follow? |
|---|---|---|
| Git's machine accepts the premise, and the test machine accepts the claim with premises | Two `sign` actions | Yes |
| Master moves to commit B, and git's hook revises the premise to "master of praxis has reached commit B" | `revise` actions for the premise and for the claim with premises, which is built again with the new premise | Yes, from commit A, until the new premise is accepted |
| Git's machine accepts the new premise | A `sign` action | No: the premise at commit A is replaced, and the new claim with premises has no verdict |
| The test machine accepts the new claim with premises | A `sign` action | Yes |

The verdicts on commit A stay in the log.

## Prior art

Each part of Praxis's design takes a result from logic, from provenance, or from the theory of distributed systems, and [SPEC](SPEC.md) cites each result where the design uses it. The graph has the shape of the rules of logic programming; a reading needs no coordination, because the logic it is built of is monotonic; a change to a claim is a new claim; a machine's exit code is that of `test`; and the lease follows the theory of failure detectors.

### Logic programming and truth maintenance

A claim with premises has the shape of a Horn clause, the rule of Prolog and Datalog. The premises of one claim are an AND, the claims with one conclusion are an OR, and a claim with premises and no conclusion is a constraint, as `:- a, b.` is in Datalog, which Praxis calls a NOT. Praxis departs from Prolog in what a rule needs before it counts: a claim with premises gives its conclusion only once a machine accepts it, since a claim with premises can be untrue, and one accepted by no machine would let any writer make any conclusion follow.

Truth maintenance systems keep the same structure. [Doyle's truth maintenance system](https://dspace.mit.edu/handle/1721.1/5733) serves reasoning programs that must "revise their beliefs when discoveries contradict these assumptions", and it does so "by recording and maintaining the reasons for program beliefs". [Lecture notes on the field](https://cis.temple.edu/~giorgio/cis587/readings/tms.html) say "A justification node has inputs from sentence nodes, its premises or justifiers, and has output to a sentence node, its conclusion or justificand." A claim with premises stands where that field says "justification", and the beliefs at the base are machines' signed verdicts.

### Monotonic logic

A reading of a store needs no coordination among the store's writers. `accepted` is built of AND and OR alone, and adding an accept never removes one, so no reading depends on the order in which machines ran or in which actions arrived. The CALM theorem, in [Hellerstein and Alvaro's statement](https://arxiv.org/abs/1901.01930), gives the general form: "the programs that have consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic". The order of the signed verdicts changes when a reading arrives and what work is spent, and never what the reading is.

### Content addressing and provenance

A claim is named by its content, so a change to a claim is a new claim. Every entry, a claim or an action, takes the form of a git object, whose header [Pro Git](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) describes as the object's type, "a space followed by the size in bytes of the content", and "a final null byte"; an entry's id is the SHA-256 of that form. A `revise` action names a revision and each claim it supersedes, after `wasRevisionOf` in [W3C's PROV data model](https://www.w3.org/TR/prov-dm/#concept-revision), where "A revision is a derivation for which the resulting entity is a revised version of some original." The earlier claim keeps its verdicts, so an accept of a claim about commit A stays true of commit A.

### Exit codes, signatures, and termination

A machine's contract and an action's signature come from existing standards. A machine's exit codes are those of `test`, for which [POSIX](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/test.html) states "The following exit values shall be returned": 0, "expression evaluated to true"; 1, "expression evaluated to false or expression was missing"; and more than 1, "An error occurred". Praxis reads more than 1 as no verdict. Whether a machine ever ends cannot be decided in general, a consequence of [Turing's "On Computable Numbers"](https://doi.org/10.1112/plms/s2-42.1.230), so whoever runs a machine sets its time limit. Every action carries an SSH signature in the namespace `praxis`, made as [`ssh-keygen -Y sign`](https://man.openbsd.org/ssh-keygen.1) makes one, which the manual describes as "Cryptographically sign a file or some data using an SSH key".

### Leases and failure detection

A worker takes a lease on a claim and a machine before it works, so that two workers do not do the same work twice, and the lease's design follows the theory of distributed systems. [Alpern and Schneider](https://doi.org/10.1016/0020-0190(85)90056-0) showed that every property of a system is the intersection of a safety property, that nothing bad happens, and a liveness property, that something good eventually happens. The lease's safety, one worker at a time on one claim for one machine, needs no clock: each taking of a lease carries a fencing token, which [Kleppmann](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) describes as "simply a number that increases (e.g. incremented by the lock service)", and the resource the worker acts on checks the token.

The lease's liveness, taking up the work of a worker that died, needs a failure detector, in the sense of [Chandra and Toueg](https://doi.org/10.1145/226643.226647). On one host the kernel sees a process end, so the detector is exact. Between hosts no detector is exact: with no bound on how long a step or a message takes, [Fischer, Lynch, and Paterson](https://doi.org/10.1145/3149.214121) showed that every protocol for agreement can fail to end, even with one faulty process. Under the partial synchrony of [Dwork, Lynch, and Stockmeyer](https://doi.org/10.1145/42282.42283), a period with no word from the holder stands for the holder's death, so SPEC's lease between hosts, which is not yet built, is a lock granted for a period, as in [Gray and Cheriton](https://doi.org/10.1145/74850.74870) and in [NFSv4](https://www.rfc-editor.org/rfc/rfc7530#section-9.5): "The purpose of a lease is to allow a server to remove stale locks that are held by a client that has crashed or is otherwise unreachable".

## Not in Praxis

Praxis has no scheduler, no resolver of disagreements, no retry, no version control, and no roles:

| Absent | In its place |
|---|---|
| A scheduler or a queue | A worker reads the unsigned assignments each time it runs, and Praxis starts no worker |
| A rule that resolves a disagreement | Two signed verdicts that differ leave a claim contested, and nothing resolves it; a reader who trusts one of the two keys reads that key's verdict alone |
| A retry | One key signs one verdict of one machine on one claim, and a machine that judges wrongly is revised |
| Version control | Praxis stores bytes and hashes, and files and repositories belong to the workers |
| Roles and permissions | Any key can sign an action, and a reader's tag decides which keys count |

## Status

Praxis is at version 0.0.0, and its author is its one maintainer. It builds from source. The formats that programs outside Praxis depend on, the encodings of a claim and an action, a machine's context, and the query's grammar, belong to the design in SPEC.md and change only through a change to SPEC.

## Interfaces

Each interface translates its own protocol into calls to the same core functions, so a claim written through one interface reads the same through every other. Praxis has four interfaces today: the command line, the terminal interface, the MCP server for a model's session, and git's hook.

### The command line

Each command opens the nearest `.praxis/` above the directory it runs in, or `~/.praxis/` when there is none. `--store DIR` opens `DIR/.praxis/` and creates the directory on first use. Commands name a claim by its number in the store, such as `px-3`, or by its hash. `--tag TAG` reads with a tag's machines and keys, and a command that names no tag reads with the tag `default`. `--key FILE` names the key that signs, by a private key's file or by a public key's file whose private half ssh-agent holds, and a command that names no key signs with the first key in `~/.ssh`. A tag with no file trusts the signing key and the machine that asks the key's holder.

| Command | Does |
|---|---|
| `praxis tui` | Opens the terminal interface, where `?` lists the keyboard shortcuts |
| `praxis claim "<statement>"` | Writes a claim |
| `praxis claim --premise <claim>... --conclusion <claim>` | Writes a claim that its premises give its conclusion |
| `praxis claim --premise <claim>...` | Writes a claim that its premises are not all true |
| `praxis revise ... --supersedes <claim>...` | Writes a revision of a claim or a machine |
| `praxis assign <claim> <machine>` | Assigns a machine to judge a claim |
| `praxis withdraw <assign action>...` | Ends the assignments that the named `assign` actions made |
| `praxis work [QUERY]` | Runs each trusted machine on its ready claims, and signs each verdict with the key in `~/.ssh` |
| `praxis query '<query>'` | Reads the store with a query, an s-expression such as `'(accepted *)'` |
| `praxis diff` | Lists the claims that one reading reads worse than another: no longer accepted, or newly in a contradiction |
| `praxis trust` and `praxis distrust` | Add machines and keys to a tag, or remove them |
| `praxis mcp` | Serves the store to a model's session over MCP, the Model Context Protocol |

`praxis` with no command prints every option.

### Git's hook and a command machine

Git's hook keeps a repository's commit claim current in a store, and a command machine judges claims about that commit by running a command in its files. A repository enters a store as one claim, "<branch> of <repository> has reached commit <hash>", and git's machine judges that claim. The repository in the statement is the path that `git rev-parse --path-format=absolute --git-common-dir` prints. Git's hook, the file [`git/reference-transaction`](git/reference-transaction), revises the claim through `praxis query` and `praxis revise` each time the branch moves. Three steps install the hook in a repository:

1. Copy `machines/git/reference-transaction` into the repository's `hooks/` folder.
2. Run `git config praxis.store <store>`.
3. Run `git config praxis.machine $PREFIX/libexec/praxis/git`.

A command machine is a copy of `$PREFIX/libexec/praxis/command` whose last line is `command: <command>`. It judges a claim whose one premise is a repository's commit claim: it runs the command in the files of that commit and accepts when the command exits 0.

### Claude Code and Codex

`praxis mcp` serves a store to Claude Code and to Codex:

```sh
claude mcp add praxis -- praxis mcp
codex mcp add praxis -- praxis mcp
```

The server has two tools: `query` reads the store, and `mutate` writes actions to the store. The folder [`plugin/`](plugin) is a plugin for Claude Code and for Codex that starts the server. The plugin's skill `praxis:author` has a session write claims by the author's loop in SPEC. The plugin needs the `praxis` command on `PATH`, and two commands install the plugin from this repository in Claude Code:

```sh
claude plugin marketplace add sunyang713/praxis
claude plugin install praxis@praxis
```

Two commands install the same plugin in Codex:

```sh
codex plugin marketplace add sunyang713/praxis
codex plugin add praxis@praxis
```

In a clone of this repository, `claude --plugin-dir plugin` loads the plugin without an install.

## The fleet sample

[`sample/Makefile`](sample/Makefile) writes SPEC's example fleet into an empty store: seven statements about the fleet's nodes, capacity, and peak load, and two claims with premises. The Makefile assigns the what-if machine to the seven statements and `follows` to the two claims with premises, and makes a tag that trusts both machines. `follows` asks a model whether a claim's premises give its conclusion. The what-if machine reads nothing and accepts, so the claims the tag reads as accepted are supposed rather than known.

```sh
make -C sample store STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis query --store /tmp/fleet --tag fleet accepted
make -C sample change STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis diff --store /tmp/fleet --tag fleet <revise action>
```

The `change` target revises "The fleet has 100 nodes" to "The fleet has 10 nodes". The revision builds the claim with premises about the fleet's capacity again, and `follows` rejects the new claim. The diff lists "The fleet's capacity is 100,000 requests a second" and "The fleet serves its peak load" as no longer following, and it names the revision as the cause. The `<revise action>` argument is the id of that revision's `revise` action, which the history of px-10 shows in `praxis tui --store /tmp/fleet`.

## Learn more

| Read | For |
|---|---|
| [SPEC.md](SPEC.md) | The design, derived from nine statements |
| [The words](SPEC.md#the-words) | Each term of Praxis, with its one meaning |
| [Case studies](SPEC.md#case-studies) | The graph in law, medicine, accounting, deploys, and a tracker |
| [Machines](SPEC.md#machines) | A machine's context, exit codes, and trace |
| [The query](SPEC.md#the-query) | The query's grammar and its derived vocabulary |
| [core/vectors/](core/vectors) | Claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes; the folder's `key.pub` is the key that signed the actions |

## Contributing

An outside contribution is merged after its author signs the Contributor License Agreement that [CONTRIBUTING.md](CONTRIBUTING.md) links. [AGENTS.md](AGENTS.md) holds the instructions for a coding agent that works on Praxis.

## License

Praxis's license is AGPL-3.0-only, and [LICENSE](LICENSE) holds the license's text.
