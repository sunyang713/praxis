# Praxis

Praxis is the language of knowledge and work. A claim in Praxis is a proposition and a task at once: it is true or false, such as "the tests pass at commit A" or "Bob approved payment P", and it is to do until a machine assigned to it gives a verdict. A machine is any executable that judges a claim, by computing, by asking a model, by asking a person, or by acting on the world, and it exits 0 for accept, 1 for reject, or any other code for no verdict. Whoever runs a machine signs its verdict with a key, and the store keeps every signed verdict. Whether a claim is accepted is a reading: each reader chooses which machines and keys to believe, and a claim reads as accepted when a trusted machine accepted it under a trusted key, or when it follows from accepted claims. The same graph holds work in code and outside it, such as tests and deploys, approvals, and the tickets of a tracker. People, models' sessions, scripts, and sources such as git reach the graph through interfaces, and the `praxis` command is one of them.

```mermaid
flowchart LR
  author["An author: a person, a model's session, or a script"]
  store[(".praxis/: the log of signed actions")]
  worker["A worker: runs machines and signs their verdicts"]
  machine["A machine: a claim in, exit 0 or 1 out"]
  read["A reading with the machines and keys of a tag"]
  author -- "claims and assignments" --> store
  store -- "unsigned assignments" --> worker
  worker -- "a claim on stdin" --> machine
  machine -- "its verdict" --> worker
  worker -- "the verdict, signed" --> store
  store --> read
```

## Install

`make install` builds Praxis from source:

```sh
make install PREFIX="$HOME/.local"
```

The install puts the `praxis` command, which serves the command line, the terminal interface, and the MCP server, in `$PREFIX/bin` and the machines `command`, `follows`, `git`, `oracle`, and `what-if` in `$PREFIX/libexec/praxis/`.

| Requirement | Needed for |
|---|---|
| Rust 1.100.1, the version in [`rust-toolchain.toml`](rust-toolchain.toml) | Building |
| An SSH key in `~/.ssh`: the first of `id_mldsa44_ed25519`, `id_ed25519`, `id_ecdsa`, and `id_rsa` | Signing every action |
| ssh-agent holding the key, after `ssh-add` | Signing with a key that has a passphrase |
| OpenSSH 10.6 or later first on `PATH` | Signing with an `ssh-mldsa44-ed25519` key |
| Claude Code's `claude` on `PATH` | The machines `follows` and `oracle`, and `git` on a claim with premises, which ask a model |
| `git` and `sh` on `PATH` | The machines `git` and `command` |

A machine is its bytes, and the same source built with the same toolchain gives the same bytes. An install changes no store and no tag. A machine with other bytes is another machine, and `praxis revise --machine <file> --supersedes <the earlier machine's hash>` writes it as a revision of the earlier one. A tag that trusts both then counts the earlier machine's verdicts, and reads the new machine as assigned to each claim the earlier one was assigned, with no verdict yet.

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

The first command's `--store .` creates `.praxis/` in the directory, and every later command finds that store the way git finds `.git`. The machine reads the statement from the second line of its context, exits 2 for a statement that is no sum, and otherwise exits with the code of `test`. `praxis trust sum` adds the machine to the tag `default`, which already trusts the key in `~/.ssh`. During `praxis work`, the machine accepts px-1, rejects px-2, and gives no verdict on px-3, and the command signs the two verdicts with the key in `~/.ssh`. `praxis query accepted` prints `px-1 [accepted] 2 + 2 = 4` alone, and the assignment of px-3 stays unsigned. A machine that runs a test suite, one that asks a model, and one that asks a person keep the same exit codes, and [SPEC's section on machines](SPEC.md#machines) states the whole contract.

## How it works

An author writes claims and assignments to a store, a worker runs each assigned machine and signs its verdicts, and a reader reads the store with the machines and keys of a tag.

| Word | Meaning |
|---|---|
| Claim | A statement that is true or false, named by the SHA-256 of its entry |
| Premises and a conclusion | A claim with premises states that its premises give its conclusion; with no conclusion, it states that its premises are not all true |
| Machine | An executable, named by the hash of its bytes, so an edit makes another machine |
| Assignment | A standing order that a machine judge a claim |
| Signed verdict | A machine's accept or reject on a claim, signed by the key of whoever ran the machine |
| Tag | The machines and keys that one reading trusts, kept in `~/.config/praxis/tags/` |
| Revision | A new claim that supersedes an earlier one, since no entry in a store changes |
| Store | A `.praxis/` directory, found the way git finds `.git` |

A claim about code names the commit it was judged at. The claim "the tests of praxis pass" is the conclusion of a claim with premises whose one premise is "master of praxis has reached commit A". A test machine runs the tests at commit A and accepts the claim with premises, git's machine accepts the premise, and the conclusion follows. When master moves to commit B, git's hook writes "master of praxis has reached commit B" as a revision of the premise, and the revision builds the claim with premises again with commit B in the premise's place. Once git's machine accepts the new premise, the conclusion no longer follows until the test machine accepts the new claim with premises. The verdict on commit A stays on record.

Each notion of a ticket tracker has a counterpart in the same graph:

| A ticket tracker | Praxis |
|---|---|
| A ticket | A claim |
| Blocked by | A premise |
| An assignee | A machine assigned to the claim, such as one that asks a person |
| To do, in progress, done | Read from the verdicts and never set: unsigned, leased, accepted |
| A board | A query |

## Principles

[SPEC.md](SPEC.md), the design, derives Praxis from nine statements and states its principles. Seven of the principles decide what a person meets first:

| Principle | In Praxis |
|---|---|
| The promise | Praxis represents the verdicts its keys signed for its machines, never the world itself, and every signed verdict is kept forever |
| Signed testimony | Every action carries its key's signature, so a record is what its key's holder says and answers for |
| The reader's machines and keys | Which machines and keys to believe is the reader's choice, so accepted has no absolute form |
| No approval gates | No human gate stands between a machine's verdict and the record of it; an approval is a claim, and a person judges it through the person's own machine |
| Work outside the log | Praxis runs no machine and starts no worker; whoever does the work runs the machine and signs the verdict |
| Fix forward | The log only grows, and a correction is a new action beside the old one |
| No names | Every reference is a hash or a store's own `px-N`, so two stores merge by the union of their actions |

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

Each interface translates its own protocol into the same core functions and reaches nothing past them, so a claim written through one interface reads the same through every other. Today's interfaces are the command line, the terminal interface, the MCP server for a model's session, and git's hook.

### The command line

Each command opens the nearest `.praxis/` above the directory it runs in, or `~/.praxis/` when there is none. `--store DIR` opens `DIR/.praxis/` and creates the directory on first use. Commands name a claim by its number in the store, such as `px-3`, or by its hash. `--tag TAG` reads with a tag's machines and keys, and a command that names no tag reads with the tag `default`. A tag with no file trusts the signing key in `~/.ssh` and the machine that asks the key's holder.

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

1. Copy `git/reference-transaction` into the repository's `hooks/` folder.
2. Run `git config praxis.store <store>`.
3. Run `git config praxis.machine $PREFIX/libexec/praxis/git`.

A command machine is a copy of `$PREFIX/libexec/praxis/command` whose last line is `command: <command>`. It judges a claim whose one premise is a repository's commit claim: it runs the command in the files of that commit and accepts when the command exits 0.

### Claude Code and Codex

`praxis mcp` serves a store to Claude Code and to Codex:

```sh
claude mcp add praxis -- praxis mcp
codex mcp add praxis -- praxis mcp
```

The server has two tools: `query` reads the store, and `mutate` writes actions to the store. The folder [`plugin/`](plugin) is a Claude Code plugin that starts the server. The plugin's skill `praxis:author` has a session write claims by the author's loop in SPEC, and `claude --plugin-dir plugin` loads the plugin.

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
| [vectors/](vectors) | Claims and signed actions, each in a file named by its id, the SHA-256 of the file's bytes; the folder's `key.pub` is the key that signed the actions |

## Related work

Praxis restates known structures, and SPEC names each one where the design uses it:

| Work | What Praxis takes from it |
|---|---|
| [Truth maintenance systems](https://cis.temple.edu/~giorgio/cis587/readings/tms.html) | A justification with premises in and one conclusion out, which Praxis calls a claim with premises |
| [Git's objects](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) | An entry's form, a kind, a length, and the bytes, named by their hash |
| [W3C PROV's `wasRevisionOf`](https://www.w3.org/TR/prov-o/#wasRevisionOf) | A revision that names what it supersedes |
| [Hellerstein and Alvaro, "Keeping CALM"](https://arxiv.org/abs/1901.01930) | Readings in monotonic logic, which no order of arrival changes |
| [Gray and Cheriton, "Leases"](https://doi.org/10.1145/74850.74870) and [Kleppmann, "How to do distributed locking"](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) | A worker's lease and its fencing token |
| `test(1)` | A machine's exit codes: 0 for true, 1 for false, and above 1 for an error |

## Contributing

An outside contribution is merged after its author signs the Contributor License Agreement that [CONTRIBUTING.md](CONTRIBUTING.md) links. [AGENTS.md](AGENTS.md) holds the instructions for a coding agent that works on Praxis.

## License

Praxis's license is AGPL-3.0-only, and [LICENSE](LICENSE) holds the license's text.
