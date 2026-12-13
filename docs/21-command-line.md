# The command line

The `praxis` command writes claims, revisions, and assignments to a store's log, runs the machines that you trust, reads the store in a named view, and changes a named view. Three strategy programs, `level`, `propagate-claim`, and `propagate-revise`, are installed beside the machines; each reads with `praxis query` and writes with `praxis claim` or `praxis revise`. `praxis help` prints every command with its options, `praxis help <command>` describes one command, and `man praxis` shows the manual page. `--help` after any command prints the usage and writes nothing. Every command exits 0 when it did what it was asked, and 1, with a line on standard error, when it did not.

```mermaid
flowchart LR
  accTitle: What each command and strategy program writes and reads
  init[/"praxis init"/] -->|makes the store, with no action in its log| log[("the store's log of actions")]
  claim[/"praxis claim"/] -->|writes a claim action| log
  revise[/"praxis revise"/] -->|writes a revise action| log
  assign[/"praxis assign"/] -->|writes an assign action| log
  withdraw[/"praxis withdraw"/] -->|writes a withdraw action| log
  work[/"praxis work"/] -->|runs| machine[["each machine of the named view"]]
  work -->|writes a sign action for each exit 0 or 1| log
  mcp[/"praxis mcp"/] -->|writes claim, revise, and assign actions for a session| log
  strategy[/"level, propagate-claim"/] -->|run praxis claim| log
  propagate[/"propagate-revise"/] -->|runs praxis revise| log
  trust[/"praxis trust, praxis distrust"/] -->|writes| named[/"a named view: a file of ~/.config/praxis/views/"/]
  log -->|read by| read[/"praxis query, praxis diff, praxis tui, praxis wui, praxis mcp"/]
  named -->|read by| read
  named -->|read by| work
```

Each arrow is labeled with what it does. A named view is a file outside the store, so `praxis trust` changes which actions count in your view and writes nothing to the log. The parallelograms are commands, programs, and a named view's file, the cylinder is the store's log, and the box with doubled sides is a machine; the diagram is drawn by hand.

## A store

`praxis init [--store DIR]` makes a store, the folder `.praxis/`, in the directory that the command runs in, or in `DIR`, and prints the store's folder. Each command run in that directory or in a directory below it then opens that store. In a directory that already has a store, `praxis init` changes nothing and says so.

```sh
mkdir ~/trial
cd ~/trial
praxis init
```

## Writing

Each writing command takes `--store DIR` and `--key FILE`, and prints the id of what it wrote.

| Command | Writes |
|---|---|
| `praxis claim "<statement>"` | A claim with that statement |
| `praxis claim < <file>` | A claim whose statement is the bytes of standard input, whatever the bytes are |
| `praxis claim --premise <claim>... --conclusion <claim>` | A claim that its premises give its conclusion |
| `praxis claim --premise <claim>...` | A NOT: a claim that its premises are not all true |
| `praxis revise <claim> --revises <claim>...` | A revision: the first claim, which is in the store, revises the claims named after `--revises` |
| `praxis revise --machine <file> --revises <machine>...` | A revision of a machine, by which the earlier machine's assignments apply to the new machine |
| `praxis assign <claim> <machine file or hash>` | An assignment: the machine is to run on the claim and on each revision of the claim |
| `praxis withdraw <assign action>...` | The end of the assignments that the named `assign` actions made |

Writing a claim already in the store writes nothing and prints that claim's id, since the same statement, premises, and conclusion are the same claim. Put `--` before a statement that begins with `-`, as in `praxis claim -- "-40 is where Celsius meets Fahrenheit"`. `praxis` refuses any other argument that begins with `-` and names no option, with the line `no option` and the argument.

`praxis revise` writes one `revise` action. A revision of claims is a claim already in the store, so write it first with `praxis claim`, which prints its id, and then name it by that id or its number:

```sh
praxis claim "The fleet has 10 nodes"
praxis revise px-5 --revises px-1
```

`praxis revise` refuses a revision that is not a claim in the store with the line `no claim` and the name, and writes nothing. It writes nothing else: a claim that names a revised claim still names it, and is no longer derived through it, until an agent writes the claim's propagated revision and the `revise` in which the propagated revision revises the claim, by hand or with [`propagate-claim` and `propagate-revise`](#propagate-claim-and-propagate-revise). A machine revises only machines that an assignment, a `sign`, or a revision of the store already names, each named by its hash or by the first digits of the hash that no other such machine shares. After a revision of a machine, each of your named views that has both the earlier machine and your key also has the revision.

`praxis assign` names a machine by its file, whose bytes the command then copies into the store, or by the 64 digits of its hash when it is your own machine or its bytes are in the store. `praxis withdraw` names an action by its id or by the first digits of the id that no other action shares.

## Working

| Command | Does |
|---|---|
| `praxis work [--view NAME] [QUERY]` | Runs each machine of the named view on each current claim that is assigned to the machine, has no `sign` from the machine, and has every premise accepted, and signs each exit 0 or 1 with your key; a query narrows the claims |
| `praxis trust [--view NAME] <machine or key>...` | Adds machines and keys to a named view, and prints the named view's machines and keys |
| `praxis distrust [--view NAME] <machine or key>...` | Removes machines and keys from a named view, and prints the named view's machines and keys |

`praxis work` prints one line for each run on standard output, `proved`, `not proved`, or `no sign`, and `nothing to work` when it ran no machine. Each machine's trace goes to standard error, under a line `trace of` and the run, so `praxis work 2>traces` keeps the traces in a file. A machine that asks a person asks at the terminal that `praxis work` runs in.

For `trust` and `distrust`, name a machine by the machine's file or hash, and a key by the key's file or by `key:` and then the key's id. The `sign` actions of a machine removed from a named view stay in the store and no longer count in that named view.

## Reading

| Command | Shows |
|---|---|
| `praxis tui [--store DIR] [--key FILE]` | The terminal interface, where `?` lists the keys and `q` quits; [The terminal interface](22-terminal-interface.md) describes it |
| `praxis wui [--store DIR]... [--view NAME\|FILE] [--key FILE] [--port PORT] [--page TARGET] [--site DIR]` | The address at which it serves each store to a web browser on this computer; with `--page TARGET`, the page at TARGET of one store; with `--site DIR`, the count of pages it wrote to DIR for each store. [The web interface](23-web-interface.md) describes it |
| `praxis query [--view NAME] '<query>'` | The claims and machines a query selects, one to a line: a claim as its number, its state, and its statement |
| `praxis diff [--view NAME] <action>` | The claims that are worse now than at that action: claims no longer accepted, and claims newly in a contradiction, each with its cause and its provenance |
| `praxis diff [--view NAME] <first action> <second action>` | The same, from the store at the first action to the store at the second |
| `praxis diff [--view NAME] --with NAME` | The same, from the view with the command's named view to the view that also has the machines and the keys of the named view `--with` names |
| `praxis diff [--view NAME] --narrow '<query>'` | The same, for the query's claims alone |
| `praxis mcp` | Nothing: it serves the store to a model's session over MCP, the Model Context Protocol, on standard input and standard output |

A query is an s-expression, such as `'(minus current accepted)'`, or a name: `revised`, `current`, `accepted`, `contested`, `contradiction`, `unsigned`, `ready`, or `leased`. [The query](../SPEC.md#the-query) in SPEC gives the grammar.

`praxis diff` exits 1 when it prints a claim that is worse, and prints `nothing made worse` and exits 0 when no claim is.

The MCP server's tools take the same named views: the tools `query` and `trust` each take a parameter `view`, the name of a named view, and a session reads in the named view `default` until a call names another. [Claude Code and Codex](11-agents.md) describes the tools.

## The strategy programs

`make install` puts `level`, `propagate-claim`, and `propagate-revise` in `$PREFIX/libexec/praxis/`, beside the machines, so run each by its path. `level` and `propagate-claim` are strategies for claiming, and `propagate-revise` is a strategy for revising. None is part of the core: each runs `praxis query` to read and `praxis claim` or `praxis revise` to write, finds `praxis` on `PATH`, and passes its `--store`, `--key`, and `--view` to each command it runs. Each prints the id of each claim or revision it writes, and exits 2, with a line on standard error, when it writes nothing because of an error.

### level

```text
$PREFIX/libexec/praxis/level [--store DIR] [--key FILE] [--view NAME] [--check] K...
```

`level` reads the current claims with no premises in the named view, with the query `(minus current (image (converse premise) *))`. For each level K given, and each set of exactly K of those claims, it writes the set's K + 1 claims that the store lacks: for each member, the claim whose premises are the other members and whose conclusion is that member, and the NOT of all K. Level 1 writes the NOT of each claim alone.

With `--check`, `level` writes nothing. It prints one line for each set that lacks a claim, the level and then the set's claims, and exits 1 when it prints a line and 0 when it prints none. A level that is not a whole number of 1 or more exits 2. For a store of three statements with no claim with premises:

```text
$ level --check 1 2 3
1 px-1
1 px-2
1 px-3
2 px-1 px-2
2 px-1 px-3
2 px-2 px-3
3 px-1 px-2 px-3
```

The number of lines that begin with `2 ` is the count of pairs that lack a claim. [Levels and strategies](17-levels-and-strategies.md) gives what is true of a level.

### propagate-claim and propagate-revise

```text
$PREFIX/libexec/praxis/propagate-claim [--store DIR] [--key FILE] [--view NAME]
$PREFIX/libexec/praxis/propagate-revise [--store DIR] [--key FILE] [--view NAME]
```

The two programs run propagation, one program for each loop. Neither calls the other, and the two have only the store in common. Each reads the `revise` actions in the named view's relation `revises`, which has one pair for each counted `revise` action, from the claim it names to each claim it revises, whether or not the revision is accepted.

`propagate-claim` reads the claims that name a claim with a revision, as a premise or as a conclusion, and that no claim revises: the query `(minus (union (image (converse premise) (image revises *)) (image (converse conclusion) (image revises *))) (image revises *))`. For each such claim, it writes the propagated revision: the claim with the revision in the revised claim's place, every such name replaced together. Where a chain of revisions leads from the revised claim, the revision in that place is the last of the chain, a claim of `(minus (image (converse (closure revises)) "<the revised claim>") (image revises *))`. Writing a claim that the store already contains adds nothing. A NOT that names the revised claim among its premises is put in no place, and a claim with premises is put in no conclusion's place, so neither propagates there.

`propagate-revise` writes, for each propagated revision that is in the store, a `revise` in which it revises the claim that names the revised claim, and skips each `revise` already written.

Run `propagate-claim`, then `propagate-revise`. A propagated revision is a revision, so a claim that names a claim that a propagated revision revises gets its own on the next run of the two. Run the two again until `propagate-claim` prints nothing. The fleet sample's `change` target runs them so:

```sh
praxis claim --store /tmp/fleet "The fleet has 10 nodes"
praxis revise --store /tmp/fleet px-10 --revises px-1
$PREFIX/libexec/praxis/propagate-claim --store /tmp/fleet --view fleet
$PREFIX/libexec/praxis/propagate-revise --store /tmp/fleet --view fleet
```

## What a command opens

| A command finds | By | Without it |
|---|---|---|
| Its store | `--store DIR`, which opens `DIR/.praxis/` and creates the directory on first use | The nearest `.praxis/` in or above the directory that the command runs in, or `~/.praxis/` when no such folder exists |
| A claim | Its number in the store, such as `px-3`, or its id | |
| Its named view | `--view NAME`, which reads with the machines and keys of the named view `NAME`; a value with a `/`, such as `--view ./view`, names the view's file itself | The named view `default` |
| Its key | `--key FILE`, a private key's file or a public key's file whose private half ssh-agent holds | The first of `id_mldsa44_ed25519.pub`, `id_ed25519.pub`, `id_ecdsa.pub`, and `id_rsa.pub` in `~/.ssh` |

A named view is a file of `~/.config/praxis/views/`, with a line `machine <hash>` for each machine and `key <id>` for each key. `praxis trust` and `praxis distrust` write that file. A named view with no file there trusts your key and your own machine, the machine that asks you whether a claim is true.

A command refuses a store whose tables differ from those that its version of Praxis makes, such as a store that an earlier version made. The command stops before it reads or writes the store, and prints the store's folder and the step: move the folder aside, and the next command makes a new store there.
