# The command line

The `praxis` command writes claims to a store's log, runs machines and signs their exits, reads the store in a named view, and changes a named view. The strategy programs `level` and `sudoku` are installed beside the machines. `praxis help` prints every command with its options, `praxis help <command>` describes one command, `praxis help --machines` prints the folder of the installed machines and strategy programs, and `man praxis` shows the manual page. `--help` after any command prints the usage and writes nothing. Every command exits 0 when it did what it was asked, and 1, with a line on standard error, when it did not.

| Command or program | Writes to the store's log | Writes outside the store's log |
|---|---|---|
| `praxis init` | Nothing: it makes the store, with an empty log | Nothing |
| `praxis key` | Nothing | A private key's file in `.praxis/keys/`, in the store's folder |
| `praxis claim` | A `claim` | Nothing |
| `praxis work` | A `sign` for each exit of 0, 1, or 77 of the loop of work | A lock file in `.praxis/lease/`, beside the store's log, for each run, and the bytes of each machine met by its file in `.praxis/machines/`, in the store's folder |
| `praxis sign` | A `sign` for the exit of 0, 1, or 77 that it names on one claim: your own judgement, or an exit of one machine | Nothing |
| `praxis view trust`, `praxis view aside`, `praxis view goal` | Nothing | The named view's file in `.praxis/views/`, in the store's folder |
| `praxis view assign` | Nothing | The named view's file, and the bytes of each machine named by its file in `.praxis/machines/`, in the store's folder |
| `praxis context`, `praxis query`, `praxis diff`, `praxis verify`, `praxis wui` | Nothing | Nothing |
| `praxis tui` | What its keys write | The named view's file |
| `praxis mcp` | `claim` actions for a model's session, and the `sign` actions of its tool `work` | The named view's file: its goals and assigned machines, and its trust and claims set aside when you agree |
| `level` | `claim` actions, through `praxis claim` | Nothing |
| `sudoku` | `claim` actions, through the core's `claim` | Nothing |

The log has two types of action, `claim` and `sign`. Every command reads the log in a named view, a file in the store's folder that names your four choices: the machines and the keys that you trust, the claims that you set aside, your goals, and your assigned machines. A change to a named view writes nothing to the log.

## A store

`praxis init [--store DIR]` makes a store, the folder `.praxis/`, in the directory that the command runs in, or in `DIR`, and prints the store's folder. Each command run in that directory or in a directory below it then opens that store. In a directory that already has a store, `praxis init` changes nothing and says so.

```sh
mkdir ~/trial
cd ~/trial
praxis init
```

## A private key

`praxis key <name>` makes a pair of a key and its private key, writes the private key to the file `.praxis/keys/<name>` in the folder of the nearest store in or above the directory that the command runs in, and prints the key as 64 hexadecimal digits. A key is a public key of SLH-DSA-SHA2-128s, the signature scheme of FIPS 205.

```sh
praxis key me
praxis key --public me
```

The file contains the 64 bytes of the private key and has no passphrase, and only its owner can read it. A name is a lowercase letter, then lowercase letters, digits, and `-`. Under a name whose file exists, `praxis key` makes no key, changes nothing, and exits 1.

`praxis key --public <name>` makes no key and prints the key of the private key of that name, which the private key contains.

`praxis key` takes no `--store`. In a directory with no store in or above it, the command exits 1 with the line `no store in` and the directory: make a store there with `praxis init`. A folder under version control that includes `.praxis/keys/` publishes the private keys.

## Writing a claim

`praxis claim` takes `--store DIR` and `--key FILE`, and prints the id of the claim.

| Command | Writes |
|---|---|
| `praxis claim "<statement>"` | A claim with that statement |
| `praxis claim < <file>` | A claim whose statement is the bytes of standard input, whatever the bytes are |
| `praxis claim --premise <claim>... --conclusion <claim>` | A claim that its premises imply its conclusion |
| `praxis claim --premise <claim>...` | A NOT: a claim that its premises are not all true |

Each premise and each conclusion is a statement, a claim with no premises. `praxis claim` refuses a claim with premises as a premise or a conclusion, with the line `<id> is a claim with premises: each premise and each conclusion is a statement`.

Writing a claim already in the store writes nothing and prints that claim's id, since the same statement, premises, and conclusion are the same claim. Put `--` before a statement that begins with `-`, as in `praxis claim -- "-40 is where Celsius meets Fahrenheit"`. `praxis` refuses any other argument that begins with `-` and names no option, with the line `no option` and the argument.

## Working

| Command | Does |
|---|---|
| `praxis work [--view NAME] [<query>...] [-- <machine>...]` | Runs the loop of work: each machine on each claim worked that the named view does not set aside and on which the machine has no `sign` that counts or that your key signed, and signs each exit of 0, 1, or 77 with your key. The claims worked are the answers of the queries together, or with no query the claims that the goals need; the machines are those named after `--`, each a file or a hash, or with none named the assigned machines |
| `praxis context [--view NAME] <claim>` | Prints the claim's context, the bytes that a machine reads on standard input, and nothing else |
| `praxis sign [--view NAME] <claim> [<machine hash>] <0\|1\|77>` | Signs with your key a `sign` of that exit on the claim, prints the action's id, and runs no machine. With no machine named, the `sign` states your own judgement of the claim and names your key's id in the machine's place; with a machine's hash, it records that exit of the machine |

`praxis work` prints one line for each run on standard output: `proved`, `not proved`, `declined`, or `no sign` with the reason, and `nothing to work` when no run is left; with no machine named, in a named view that assigns no machine, it runs nothing and prints nothing. The line of a run whose `sign` does not count in the named view says so. Each machine's trace goes to standard error, under a line `trace of` and the run, so `praxis work 2>traces` keeps the traces in a file. A machine that asks a person asks at the terminal that the command runs in.

`praxis work` names a machine after `--` by its file or by the 64 digits of its hash; a machine named there need not be assigned or trusted. The first time Praxis meets a machine by its file, it copies the bytes to `.praxis/machines/` in the store's folder, in a read-only file named by the machine's hash, and each run executes that file after checking that its bytes have that hash. A run that fails, by an exit other than 0, 1, and 77, a signal, or the time limit, writes nothing and does not run again in the same command. Each run locks the file `.praxis/lease/<claim>-<machine>` in the store's folder while the machine runs, so a second run of the same machine on the same claim in that store waits for the first. [Doing the work](07-working.md) describes the loop and the lease.

`praxis work <claim> -- <machine>` is the composition of `praxis context`, the machine, and `praxis sign`: the machine reads on standard input the bytes that `praxis context` prints, and `praxis sign` records the machine's exit of 0, 1, or 77. For a machine file `./sum` whose hash is `H`, these two commands write the same `sign` as `praxis work px-1 -- ./sum`:

```sh
praxis context px-1 | ./sum
praxis sign px-1 H $?
```

`praxis work` also holds the lease while the machine runs, and ends the machine at the time limit. `praxis sign` names the machine by the 64 digits of its hash, such as `shasum -a 256` prints for the machine's file, and the store refuses any other exit and a second `sign` of one machine on one claim under your key.

## A named view

Each command of the group `praxis view` takes `--view NAME`, changes that named view's file, and prints the file's lines. `praxis view` alone, or with a word other than these four, prints the usage and exits 1, `praxis view --help` prints the usage and exits 0, and `praxis help view` describes the four.

| Command | Changes |
|---|---|
| `praxis view trust [--name NOUN] [--remove] <machine or key>...` | Adds machines and keys to those that the named view trusts, and with `--name` and one machine or key, names it; with `--remove`, removes them |
| `praxis view aside [--remove] <claim>...` | Sets claims aside, or with `--remove` restores them |
| `praxis view goal [--remove] <claim>...` | Adds claims to the goals, or with `--remove` removes them |
| `praxis view assign [--remove] <machine>...` | Adds machines to the assigned machines, each named by its file or its hash; with `--remove`, removes them |

For `praxis view trust`, name a machine by the machine's file or hash, and a key by the key's file or by `key:` and then the key's id. `praxis view trust --name NOUN` with one machine or one key also gives it a name, a noun phrase on one line, such as `praxis view trust --name 'the z3 solver' smt-decides`. A later `praxis view trust` of the same machine without `--name` keeps the name, and `praxis view trust --remove` removes the line with its name. The `sign` actions of a machine that a named view no longer trusts stay in the store and no longer count in that named view. `praxis view aside` and `praxis view goal` name a claim by its number in the store or by its id, and take `--store DIR` to find the store whose numbers they read.

A claim set aside is not accepted in the named view, whatever machine proved it, and neither is a statement whose every derivation depends on it. [Corrections](08-revisions.md) describes its use.

`praxis view assign` copies the bytes of each machine that it names by its file to `.praxis/machines/` in the store's folder, in a read-only file named by the machine's hash. Assigning a machine does not trust it. A named view with no assigned machine has no work left, so `praxis work` with no machine named runs nothing in it. `praxis help --machines` prints the folder of the installed machines: `libexec/praxis/` beside the `bin/` folder of `praxis`, once each symbolic link to `praxis` is followed. In this repository's build tree, `make` links `target/libexec/praxis` to `target/release`, so the built `praxis` finds the built machines by the same rule.

A named view is a file of `.praxis/views/`, in the store's folder, in the grammar of the store's own lines, one line for each member:

```text
machine <hash> [<name>]
key <id> [<name>]
aside <claim id>
goal <claim id>
assign <hash>
```

The `assign` lines are the assigned machines, a set. A named view refers to claims, machines, and keys by hash, so it applies to any store. The name at the end of a `machine` line or a `key` line is optional: a noun phrase on the rest of the line, your name for the machine or the key, such as `machine <hash> the z3 solver`. The web interface shows each machine and each key by its name, and no view reads the name, so a name changes nothing that is accepted. A named view with no file there trusts your key and, as a machine, your key's id, which a `sign` of your own judgement names.

## Reading

| Command | Shows |
|---|---|
| `praxis tui [--store DIR] [--key FILE]` | The terminal interface, where `?` lists the keys and `q` quits; [The terminal interface](22-terminal-interface.md) describes it |
| `praxis wui [--store DIR]... [--view NAME\|FILE]... [--key FILE] [--port PORT] [--site DIR] [--scene ADDRESS [--from ADDRESS] [--probe CHANGE] [--room WIDTHxHEIGHT]] [--measure]` | The address at which it serves each store to a web browser on this computer; with `--site DIR`, the size of the log that it wrote to DIR for each store; with `--scene ADDRESS`, the scene at that address as text, and with `--room WIDTHxHEIGHT` also the camera at which the hood opens on a stage of that size; with `--measure`, the time of the slowest scene of each store. [The web interface](23-web-interface.md) describes it |
| `praxis query [--view NAME] '<query>'` | The claims and machines a query selects, one to a line: a claim as its number, its state, and its statement |
| `praxis diff [--view NAME] <action>` | The claims that are worse now than at that action: claims no longer accepted, and claims newly in a contradiction, each with its cause and its provenance |
| `praxis diff [--view NAME] <first action> <second action>` | The same, from the store at the first action to the store at the second |
| `praxis diff [--view NAME] --with NAME` | The same, from the view of the command's named view to the view that also has the trust and the claims set aside of the named view that `--with` names |
| `praxis diff [--view NAME] --narrow '<query>'` | The same, for the query's claims alone |
| `praxis verify [--store DIR]` | One line that counts the claims and the actions that it checked, when each follows the rules of the store; otherwise the first claim or action that breaks a rule, with the rule |
| `praxis mcp` | Nothing: it serves the store to a model's session over MCP, the Model Context Protocol, on standard input and standard output |

A query is a claim's number or id, such as `px-3`, an s-expression, such as `'(minus * accepted)'`, or a name:

| Name | Value |
|---|---|
| `accepted` | The accepted claims |
| `contested` | The claims with an `accept` and a `reject` |
| `contradiction` | The premises of each accepted NOT whose premises are all accepted |
| `aside` | The claims set aside |
| `goals` | The goals |
| `needed` | The claims that the goals need |
| `work-left` | The needed claims that are not set aside and on which an assigned machine has no `sign` that counts or that your key signed |

The relations are `premise`, `conclusion`, `accept`, `reject`, and `decline`. [Queries](../SPEC.md#queries) in SPEC states the grammar.

`praxis diff` exits 1 when it prints a claim that is worse, and prints `nothing made worse` and exits 0 when no claim is.

`praxis verify` checks the whole store by the rules by which the store takes in an action, from the log's first action to its last. Of each claim, it checks that the id is the SHA-256 of the claim's encoding, and that each premise and the conclusion are statements that the store had when the claim entered. Of each action, it checks that the id is the SHA-256 of the action's encoding, that the store had the claim that the action names and the log had each action that its `from` lists, that the action's key had signed no exit on the claim, and that the signature verifies under the key. When every claim and action follows the rules, the command prints one line, such as `checked 3 claims and 4 actions: each claim's id, and each action's id, signature, and from`, and exits 0. Otherwise it exits 1 and prints on standard error the first claim or action that breaks a rule, by its id, with the rule. `praxis verify` takes no `--key`, signs nothing, and writes nothing to the store. Praxis checks a signature when an action enters a store, and a command that reads the store checks no signature, so `praxis verify` is the command to run on a store that another program may have changed.

The MCP server's tools take the same named views: the tools `query`, `work`, and `trust` each take a parameter `view`, the name of a named view, and a session reads in the named view `default` until a call names another. [Claude Code and Codex](10-agents.md) describes the tools.

## The strategy program

`make install` puts `level` and `sudoku` in `$PREFIX/libexec/praxis/`, beside the machines, so run each by its path. Each is a strategy for claiming and no part of the core. `level` runs `praxis query` to read and `praxis claim` to write, finds `praxis` on `PATH`, and passes its `--store`, `--key`, and `--view` to each command it runs. It prints the id of each claim it writes, and exits 2, with a line on standard error, when it writes nothing because of an error.

```text
$PREFIX/libexec/praxis/level [--store DIR] [--key FILE] [--view NAME] [--check] K...
```

`level` reads the claims with no premises in the named view. For each level K named, and each set of exactly K of those claims, it writes the set's K + 1 claims that the store lacks: for each member, the claim whose premises are the other members and whose conclusion is that member, and the NOT of all K. Level 1 writes the NOT of each claim alone.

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

The number of lines that begin with `2 ` is the count of pairs that lack a claim.

`sudoku` takes one turn of [the Sudoku](28-sudoku.md)'s solve each time it runs:

```text
$PREFIX/libexec/praxis/sudoku [--store DIR] [--key FILE] [--view NAME]
```

It reads the store in the named view through the core's functions, since z3 needs the whole text of each statement and `praxis query` prints a statement's first line, and it writes with the core's `claim`. It asks z3 which empty cell of the grid of the function `cell` the accepted statements force to one digit, writes that cell and the claim that z3's unsat core implies it, and prints the claim's id, for a machine to prove; when no cell is empty, it writes the claim that the 81 cells imply the goal. It prints nothing and exits 0 when every goal of the named view is accepted, exits 1 when z3 forces no empty cell, and exits 2, with a line on standard error, on an error. A line on standard error states each turn: the cell and its digit, the count of premises, and z3's time.

## What a command opens

| A command finds | By | Without it |
|---|---|---|
| Its store | `--store DIR`, which opens `DIR/.praxis/`, the store that `praxis init --store DIR` makes | The nearest `.praxis/` in or above the directory that the command runs in; where no such folder exists, every command other than `praxis init` exits 1 with a line that begins `no store in` and names `praxis init` |
| A claim | Its number in the store, such as `px-3`, or its id | |
| Its named view | `--view NAME`, which reads with the choices of the named view `NAME`; `NAME` is a name, the name of a file in `.praxis/views/` in the store's folder, and the command refuses a path, such as `--view ./view` | The named view `default` |
| Its key | `--key FILE`, a private key's file or a public key's file whose private half ssh-agent holds | The first of `id_mldsa44_ed25519.pub`, `id_ed25519.pub`, `id_ecdsa.pub`, and `id_rsa.pub` in `~/.ssh` |

A command refuses a store whose tables differ from those that its version of Praxis makes, such as a store that an earlier version made. The command stops before it reads or writes the store, and prints the store's folder and the step: move the folder aside, and the next command makes a new store there.
