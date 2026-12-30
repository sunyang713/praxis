# The command line

The `praxis` command writes claims to a store's log, runs machines and signs their exits, reads the store in a named view, and changes a named view. The strategy program `level` is installed beside the machines. `praxis help` prints every command with its options, `praxis help <command>` describes one command, `praxis help --machines` prints the folder of the installed machines and strategy programs, and `man praxis` shows the manual page. `--help` after any command prints the usage and writes nothing. Every command exits 0 when it did what it was asked, and 1, with a line on standard error, when it did not.

| Command or program | Writes to the store's log | Writes outside the store's log |
|---|---|---|
| `praxis init` | Nothing: it makes the store, with an empty log | Nothing |
| `praxis key` | Nothing | A private key's file in `.praxis/keys/`, in the store's folder |
| `praxis claim` | A `sign` of exit 0 on the claim, with which the claim enters the store | Nothing |
| `praxis work` | A `sign` of exit 0 or 1 for each run of the loop of work in which the machine exits | A lock file in `.praxis/lease/`, beside the store's log, for each run |
| `praxis sign` | A `sign` of the exit, 0 or 1, that it names on one claim: your own judgement | Nothing |
| `praxis view trust`, `praxis view aside`, `praxis view goal`, `praxis view assign`, `praxis view name` | Nothing | The named view's file in `.praxis/views/`, in the store's folder |
| `praxis view machine` | Nothing | The named view's file, the program's bytes in `.praxis/machines/`, and the machine's private key in `.praxis/keys/`, in the store's folder |
| `praxis context`, `praxis query`, `praxis log`, `praxis diff`, `praxis verify`, `praxis wui` | Nothing | Nothing |
| `praxis tui` | What its keys write | The named view's file |
| `praxis mcp` | A `sign` of exit 0 on each claim that a model's session writes, the `sign` actions of its tools `sign` and `work`, a store that its tool `init` makes, and a private key that its tool `key` makes | The file of the named view `default`, with the session's key trusted, where that named view has no file |
| `praxis view mcp` | Nothing | What the six commands above write: the named view's file, with its goals, assigned machines, and machines, and its trust, its claims set aside, and its names of keys when you agree, and for the tool `machine` the program's bytes and the machine's private key |
| `level` | A `sign` of exit 0 on each claim that it writes, through `praxis claim` | Nothing |
| `examples/sudoku/strategy.py`, `examples/hypotheses/strategy.py`, `examples/spreadsheet/strategy.py`, and `examples/wardrobe/strategy.py` | A `sign` of exit 0 on each claim that it writes, through `praxis claim`, and what `praxis work` writes for the runs that it starts | A lock file for each of those runs |

The log has one type of action, the `sign`. Every command reads the log in a named view, a file in the store's folder that names your four choices: the keys that you trust, the claims that you set aside, your goals, and your assigned machines. A change to a named view writes nothing to the log.

## A store

`praxis init [--store DIR]` makes a store, the folder `.praxis/`, in the directory that the command runs in, or in `DIR`, and prints the store's folder. Each command run in that directory or in a directory below it then opens that store. In a directory that already has a store, `praxis init` changes nothing and says so.

```sh
mkdir ~/trial
cd ~/trial
praxis init
```

## A private key

`praxis key [--store DIR] [--public] <name>` makes a pair of a key and its private key, writes the private key to the file `.praxis/keys/<name>` of the nearest store in or above the directory that the command runs in, or of the store in `DIR` with `--store`, and prints the key as 64 hexadecimal digits. A key is a public key of SLH-DSA-SHA2-128s, the signature scheme of FIPS 205.

```sh
praxis key me
praxis key --public me
```

The file contains the 64 bytes of the private key and has no passphrase, and only its owner can read it. A name is a lowercase letter, then lowercase letters, digits, and `-`. Under a name whose file exists, `praxis key` makes no key, changes nothing, and exits 1.

`praxis key --public <name>` makes no key and prints the key of the private key of that name, which the private key contains. With `--store DIR`, it reads the private key in the file `.praxis/keys/<name>` of the store in `DIR`.

In a directory with no store in or above it, the command exits 1 with a line that begins `no store in`, names the directory, and names `praxis init`: make a store first with `praxis init`. With `--store DIR`, where `DIR` has no store, the command exits 1 with a line that begins `no store in`, names `DIR`, and names `praxis init --store DIR`, and it looks in no directory above `DIR`. A folder under version control that includes `.praxis/keys/` publishes the private keys.

## Writing a claim

`praxis claim` takes `--store DIR` and `--key NAME`, writes a claim by signing exit 0 on it with the private key `NAME`, and prints the id of the claim. Without `--key` it writes nothing and exits 1.

| Command | Writes |
|---|---|
| `praxis claim --key NAME "<statement>"` | A claim with that statement |
| `praxis claim --key NAME < <file>` | A claim whose statement is the bytes of standard input, whatever the bytes are |
| `praxis claim --key NAME --premise <claim>... --conclusion <claim>` | A claim that its premises imply its conclusion |
| `praxis claim --key NAME --premise <claim>...` | A NOT: a claim that its premises are not all true |

Each premise and each conclusion is a statement, a claim with no premises. `praxis claim` refuses a claim with premises as a premise or a conclusion, with the line `<id> is a claim with premises: each premise and each conclusion is a statement`.

Writing a claim that the same key has written adds no action and prints that claim's id, since the same statement, premises, and conclusion are the same claim. Put `--` before a statement that begins with `-`, as in `praxis claim --key me -- "-40 is where Celsius meets Fahrenheit"`. `praxis` refuses any other argument that begins with `-` and names no option, with the line `no option` and the argument.

## Working

| Command | Does |
|---|---|
| `praxis work [--view NAME] [--limit SECONDS] [<query>... \| -]` | Runs the loop of work: each assigned machine of the named view on each claim worked that the machine's query selects, that the named view does not set aside, and on which the machine's key has no `sign`, and signs exit 0 for the exit code 0 and exit 1 for any other code with the machine's key. `--limit` sets the time limit of each run in seconds, which is 90 minutes without it. The claims worked are the answers of the queries together, or with no query the claims that the goals need; `-` stands for a statement that the command reads from standard input |
| `praxis context [--view NAME] <claim>` | Prints the claim's context, the bytes that a machine reads on standard input, and nothing else |
| `praxis sign --key NAME [--view NAME] <claim> <0\|1>` | Signs with the private key `NAME` a `sign` of that exit on the claim, prints the action's id, and runs no machine. The `sign` states your own judgement of the claim; without `--key` the command writes nothing and exits 1 |

`praxis work` prints one line for each run on standard output: `proved`, `not proved`, or `no sign` with the reason, and `nothing to work` when no run is left; in a named view that assigns no machine, it runs nothing and prints nothing. The line of a run whose `sign` does not count in the named view says so. Each machine's trace goes to standard error, under a line `trace of` and the run, so `praxis work 2>traces` keeps the traces in a file. A machine that asks a person asks at the terminal that the command runs in.

Each run executes the machine's program in `.praxis/machines/` in the store's folder, a read-only file named by the program's hash, after checking that its bytes have the hash that the machine's line gives, and signs with the private key in `.praxis/keys/` under that hash. `praxis work` refuses to run when the store's folder lacks an assigned machine's program or private key, and names what is missing. A run that fails, by a signal or by the time limit, writes nothing and does not run again in the same command. Each run locks the file `.praxis/lease/<claim>-<machine's key>` in the store's folder while the machine runs, so a second run of the same machine on the same claim in that store waits for the first. [Doing the work](07-working.md) describes the loop and the lease.

A run of `praxis work` gives the machine's program on standard input the bytes that `praxis context` prints. For a program `./sum`, this command runs the program by hand on the context of px-1, and signs nothing:

```sh
praxis context px-1 | ./sum
```

`praxis work` also holds the lease while the machine runs, ends the machine at the time limit, and signs the exit with the machine's key. The store refuses an exit other than 0 and 1, and a second `sign` of one key on one claim.

## A named view

Each of six commands of the group `praxis view` takes `--view NAME`, changes that named view's file, and prints the file's lines. A seventh command of the group, `praxis view mcp`, serves the six to a model's session as tools. `praxis view` alone, or with a word other than these seven, prints the usage and exits 1, `praxis view --help` prints the usage and exits 0, and `praxis help view` describes the seven.

| Command | Changes |
|---|---|
| `praxis view trust [--to ACTION]... [--remove] <key>...` | Adds keys to those that the named view trusts; with `--to`, limits each key to the actions named; with `--remove`, removes them with their limits |
| `praxis view aside [--remove] <claim>...` | Sets claims aside, or with `--remove` restores them |
| `praxis view goal [--remove] <claim>...` | Adds claims to the goals, or with `--remove` removes them |
| `praxis view assign (<key> <query> \| --remove <key>...)` | Assigns the machine of that key, the key that its `machine` line gives, the claims that the query selects, in place of the key's earlier query; with `--remove`, takes keys and no query, and removes those machines from the assigned machines |
| `praxis view machine <program>` | Adds a machine of your own: the line `machine KEY HASH`, with the hash of the program's bytes and the key that signs the exits of the program's runs |
| `praxis view name <key> <name>` | Gives the key a name, the line `name KEY NAME`, in place of the key's earlier name, whether the named view trusts the key or not |

For `praxis view trust`, `praxis view assign`, and `praxis view name`, name a key in one of three forms: its 64 hexadecimal digits, as `praxis key` and `praxis key --public` print them; the name of a key that `praxis key` made in the store's folder, such as `me`; or the path of a machine's program, such as `./sum`, for which the command takes the machine's key as `praxis view machine` makes it. The command writes the 64 digits to the named view's file. It refuses a word that is none of the three forms, and a word that is both the name of a key and the path of a file. `praxis view name <key> <name>` gives a key a name, a noun phrase on one line, such as `praxis view name <key> 'the forecaster'`. A second naming of a key replaces the first, and a key keeps its name when `praxis view trust --remove` removes its trust. The `sign` actions of a key that a named view no longer trusts stay in the store and no longer count in that named view. `praxis view aside` and `praxis view goal` name a claim by its number in the store or by its id, and take `--store DIR` to find the store whose numbers they read.

`praxis view trust --to ACTION`, with `--to` given once for each action, limits each key named to a past state of the log. The command writes the key's `trust` line and one line `to <key> <action id>` for each action, in place of the limit that the file had for the key. Name an action by its id, which `praxis sign` prints, or by the first digits of its id that no other action of the store begins with, such as `praxis view trust --to 4a8b30a4 <key>`. A `sign` of a limited key counts only when it is one of the named actions or when a named action lists it in its `from` field, directly or through other actions, so the `sign` actions of the key within the limit count as before and its later ones do not. Limit a key that is no longer good, such as a key whose private key was copied. Without `--to`, `praxis view trust` trusts each key with no limit and removes the limit that the file had for the key, so every `sign` of the key counts, and `praxis view trust --remove` removes a key's limit with its trust. The command refuses `--to` beside `--remove`. [Counting](../SPEC.md#counting) in SPEC states the rule.

A claim set aside is not accepted in the named view, whatever key signed exit 0 on it, and neither is a statement whose every derivation depends on it. [Corrections](08-revisions.md) describes its use.

`praxis view machine` copies the program's bytes to `.praxis/machines/` in the store's folder, in a read-only file named by the SHA-256 of the bytes, the program's hash. When `.praxis/keys/` has no private key under that hash, the command makes a pair of a key and its private key there, and it writes the `machine` line with the pair's key. The command takes no key: the private key is random, and a program with a changed byte has another hash, so it is another machine with another key. `praxis view assign` refuses a key with no `machine` line in the named view. Assigning a machine does not trust its key. A named view with no assigned machine has no work left, so `praxis work` runs nothing in it. `praxis help --machines` prints the folder of the installed machines: `libexec/praxis/` beside the `bin/` folder of `praxis`, once each symbolic link to `praxis` is followed. In this repository's build tree, `make` links `target/libexec/praxis` to `target/release`, so the built `praxis` finds the built machines by the same rule.

A named view is a file of `.praxis/views/`, in the store's folder, with one line for each member:

```text
trust <key>
to <key> <action id>
aside <claim id>
goal <claim id>
assign <key> <query>
machine <key> <hash>
name <key> <name>
```

Each `assign` line assigns the machine of its key the claims that its query selects, a command refuses a file whose `assign` line states no query, and each `machine` line gives the key that a machine signs with and the hash of the machine's program. A `to` line names one action of the limit on a key, and a key has as many `to` lines as its limit has actions. A named action that the store lacks puts no `sign` within the limit, and a key with no `to` line counts in every `sign`. A command refuses a file in which a `to` line names a key with no `trust` line. A named view refers to claims and actions by id, to keys, and to programs by hash, so a copy of it applies to any store. A `name` line gives a key a name: a noun phrase after the key and one space, your name for the key, such as `name <key> the forecaster`. You name a key whether the named view trusts the key or not, and a key has at most one `name` line. A `trust` line is a key and nothing more, and a command refuses a file whose `trust` line has more. An interface shows the name in place of the key, and no view reads the name, so a name changes nothing that is accepted. A named view with no file there trusts no key.

## Reading

| Command | Shows |
|---|---|
| `praxis tui [--store DIR] [--key NAME]` | The terminal interface, where `?` lists the keys and `q` quits; [The terminal interface](22-terminal-interface.md) describes it |
| `praxis wui [--store DIR]... [--view NAME]... [--port PORT] [--site DIR] [--scene ADDRESS [--from ADDRESS] [--probe CHANGE] [--room WIDTHxHEIGHT]] [--measure]` | The address at which it serves each store to a web browser on this computer; with `--site DIR`, the size of the log that it wrote to DIR for each store; with `--scene ADDRESS`, the scene at that address as text, and with `--room WIDTHxHEIGHT` also the camera at which the stage of that scene opens at that size; with `--measure`, the time of the slowest scene of each store. [The web interface](23-web-interface.md) describes it |
| `praxis query [--view NAME] '<query>'` | The claims and keys a query selects, one to a line: a claim as its number, its state, and its statement |
| `praxis log [--full]` | The store itself, read in no named view: each claim as its number and its statement, and then each action of the log in order as its id, its key, its exit, its claim, and the ids of its `from`; with `--full`, every id and key whole, and each claim by its id |
| `praxis diff [--view NAME] <action>` | The claims that are worse now than at that action: claims no longer accepted, and claims newly in a contradiction, each with its cause and its provenance |
| `praxis diff [--view NAME] <first action> <second action>` | The same, from the store at the first action to the store at the second |
| `praxis diff [--view NAME] --with NAME` | The same, from the view of the command's named view to the view that also has the trust and the claims set aside of the named view that `--with` names |
| `praxis diff [--view NAME] --narrow '<query>'` | The same, for the query's claims alone |
| `praxis verify [--store DIR]` | One line that counts the claims and the actions that it checked, when each follows the rules of the store; otherwise the first claim or action that breaks a rule, with the rule |
| `praxis mcp [--store DIR] [--key NAME]` | Nothing: it serves the store to a model's session over MCP, the Model Context Protocol, on standard input and standard output, with one tool for each command of the top level |
| `praxis view mcp [--store DIR]` | Nothing: it serves the store's named views to a model's session over MCP, on standard input and standard output, with one tool for each command under `praxis view`; it signs nothing and refuses `--key` |

`praxis diff --with NAME` reads the view that joins the command's named view with the named view that `--with` names. The joined view trusts each key that either named view trusts. A key that either named view trusts with no limit has no limit in the joined view, so every `sign` of the key counts there. A key that both named views limit has in the joined view the actions of both limits, and so has a key that one named view limits and the other does not trust; a `sign` of such a key counts in the joined view when it is within either limit.

A query is a claim's number or id, such as `px-3`, an s-expression, such as `'(minus * accepted)'`, or a name:

| Name | Value |
|---|---|
| `accepted` | The accepted claims |
| `contested` | The claims with an `accept` and a `reject` |
| `contradiction` | The premises of each accepted NOT whose premises are all accepted |
| `aside` | The claims set aside |
| `goals` | The goals |
| `needed` | The claims that the goals need |
| `work-left` | The needed claims that are not set aside and on which the key of an assigned machine whose query selects the claim has no `sign` |

The relations are `premise`, `conclusion`, `accept`, and `reject`, and the named relations of the kits, such as `declares`, `uses`, `reading`, and `cell-1` of [the logic kit](36-logic-kit.md), which the command line computes from the view's statements as the web interface computes them. A member of a named relation that is no claim, such as a symbol, prints on a line as a key prints. [Queries](../SPEC.md#queries) in SPEC states the grammar.

`praxis diff` exits 1 when it prints a claim that is worse, and prints `nothing made worse` and exits 0 when no claim is.

`praxis log` prints the store itself, read in no named view. It prints the word `claims` on a line, each claim on a line of its own in the order of the claims' numbers, the word `log` on a line, and each action on a line of its own in the order of the log. A claim's line is the claim's number and its statement as `praxis query` prints the two, without the state that a named view gives the claim: a claim with premises is its premises, the arrow `⇒`, and its conclusion, and a NOT is its premises and the words `no conclusion`. An action's line is the action's id, its key, its exit, the number of the claim that it is on, and the id of each action that its `from` names, and the command prints no signature. For a store in which one key wrote two statements and the claim that the first implies the second, and a second key signed exit 1 on the second statement, the command prints lines of this form, with the digits of that store's ids and keys:

```text
$ praxis log
claims
px-1 It rains
px-2 The street is wet
px-3 {px-1} ⇒ px-2
log
1c9e02d4 7b3a90e1 0 px-1
88f1a6b0 7b3a90e1 0 px-2 1c9e02d4
e05d7c33 7b3a90e1 0 px-3 88f1a6b0
42aa19f6 d60e5b28 1 px-2 e05d7c33
```

`praxis log` prints an id or a key as its first eight hexadecimal digits, or as more digits where eight do not tell it apart from every other id and key of the store. `praxis log --full` prints every id and every key whole, as 64 hexadecimal digits, and names each claim by its id in place of its number, in the list of claims and on each action's line. The output is a function of the store alone, so two runs on one store print the same bytes. `praxis log` takes `--store DIR`, refuses `--view` and `--key`, and writes nothing.

`praxis verify` checks the whole store by the rules by which the store takes in an action, from the log's first action to its last. Of each claim, it checks that the id is the SHA-256 of the claim's encoding, and that each premise and the conclusion are statements that the store had when the claim entered. Of each action, it checks that the id is the SHA-256 of the action's encoding, that the store had the claim that the action names and the log had each action that its `from` lists, and that the signature verifies under the key. The rule of one `sign` for each key and claim governs a write to one store, and `praxis verify` does not apply it: [a merged store](../SPEC.md#merging) keeps two signs of one key on one claim, so a store that contains two follows the rules. When every claim and action follows the rules, the command prints one line, such as `checked 3 claims and 4 actions: each claim's id, and each action's id, signature, and from`, and exits 0. Otherwise it exits 1 and prints on standard error the first claim or action that breaks a rule, by its id, with the rule. `praxis verify` takes no `--key`, signs nothing, and writes nothing to the store. Praxis checks a signature when an action enters a store, and a command that reads the store checks no signature, so `praxis verify` is the command to run on a store that another program may have changed.

`praxis mcp` has one tool for each of the commands `init`, `key`, `claim`, `sign`, `query`, `log`, `context`, `diff`, `work`, and `verify`, under the command's name, arguments, and description, and no other tool. `praxis view mcp` has one tool for each of the commands `praxis view trust`, `praxis view aside`, `praxis view goal`, `praxis view assign`, `praxis view machine`, and `praxis view name`, under the word that follows `view`, with the command's arguments and description, and no other tool. The tools take the same named views: each tool of a command that takes `--view NAME` takes an argument `view`, the name of a named view, and a call that names none reads in the named view `default`. [Claude Code and Codex](10-agents.md) describes the tools.

## The strategy program

`make install` puts `level` in `$PREFIX/libexec/praxis/`, beside the machines, so run it by its path. `level` is a strategy for claiming and no part of the core. It runs `praxis query` to read and `praxis claim` to write, finds `praxis` on `PATH`, and passes its `--store` and `--view` to each command it runs, and its `--key`, the name of the private key that signs each claim, to `praxis claim`. It prints the id of each claim it writes, and exits 2, with a line on standard error, when it writes nothing because of an error.

```text
$PREFIX/libexec/praxis/level [--store DIR] [--key NAME] [--view NAME] [--check] K...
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

The strategy of [the Sudoku](28-sudoku.md) is a Python script of the examples, which an install does not contain. It solves the puzzle in turns:

```text
examples/sudoku/strategy.py [--store DIR] [--key NAME] [--view NAME]
```

It runs `praxis`, which it finds on `PATH`, for every read and every write, and links no crate of Praxis and no z3. Each turn runs `praxis query accepted` and `praxis query goals` in the named view, writes the claims of one deduction with `praxis claim` under the private key that `--key` names, runs `praxis work` on the claims with premises that it wrote, and prints the line of each run. It passes its `--store` and `--view` to each command that it runs. Where its two rules give no cell, it supposes that an empty cell holds a digit and writes the refutation of the first supposition that reaches a dead end, as [the Sudoku](28-sudoku.md#the-strategy) describes; when no cell is empty, it writes the claim that the 81 cells imply the goal. It exits 0 when every goal of the named view is accepted, exits 1 when it is stuck, and exits 2, with that command's line on standard error, when a `praxis` command fails. A line on standard error states each turn.

The strategy of [the competing hypotheses](40-hypotheses.md) is a second Python script of the examples, with the same three options:

```text
examples/hypotheses/strategy.py [--store DIR] [--key NAME] [--view NAME]
```

It runs `praxis` for every read and every write, as the Sudoku's script does, and it brings z3, as [a strategy brings its own solver](20-writing-a-strategy.md#a-strategy-brings-its-own-solver): its first line runs it through `uv` with one exact version of z3's package for Python, which `uv` installs for the run. A run lists the hypotheses, the denials, the rules, the facts, and the items with `praxis query`, by the logic kit's relations `cause` and `uses`, and runs `praxis context` on each. It asks z3 for the unsat core of each refutation, each elimination, and each NOT, writes each with `praxis claim`, runs `praxis work` on the claims, and prints the line of each run. It exits 0 when it has done so, and exits 2, with that command's line on standard error, when a `praxis` command fails, as `praxis query` fails where no statement asserts that a hypothesis is the cause.

The strategy of [the spreadsheet](39-spreadsheet.md) is a third Python script of the examples, with those three options and a fourth, `--render FILE`:

```text
examples/spreadsheet/strategy.py [--store DIR] [--key NAME] [--view NAME] [--render FILE]
```

It runs `praxis` for every read and every write, as the other two scripts do, and it links no z3, as the Sudoku's script links none: it is plain Python with the standard library alone. Each turn runs `praxis query` in the named view for every claim, for the accepted claims, for the claims that have an `accept`, and for the claims set aside, and it knows each statement by its sentence. With `--render FILE`, it adds to FILE, the store's [`render` file](23-web-interface.md#the-render-file), four lines for each cell that it reads and that the file lacks: the cell's kind, its line, its month, and its amount, each after a word that ends in the number of the cell's statement. It writes with `praxis claim` each cell that a formula computes from the accepted cells, with the claim that the cell's formula and the cells that the formula reads imply the cell, or, when it computes no cell, the claims of the checks, as [the spreadsheet](39-spreadsheet.md#the-strategy) describes, runs `praxis work` on the claims with premises that it wrote, and prints the line of each run. It exits 0 when a turn finds no cell to compute and no new claim of a check, exits 1 when it is stuck, and exits 2, with a line on standard error, when a `praxis` command fails.

The strategy of [the wardrobe](41-wardrobe.md) is a fourth Python script of the examples, with the three options of the second script:

```text
examples/wardrobe/strategy.py [--store DIR] [--key NAME] [--view NAME]
```

It runs `praxis` for every read and every write, as the other three scripts do, and it brings z3 as the second script does. [The wardrobe](41-wardrobe.md#the-strategy) describes what it asks z3 and what it writes.

## What a command opens

| A command finds | By | Without it |
|---|---|---|
| Its store | `--store DIR`, which opens `DIR/.praxis/`, the store that `praxis init --store DIR` makes | The nearest `.praxis/` in or above the directory that the command runs in; where no such folder exists, every command other than `praxis init`, `praxis mcp`, and `praxis view mcp` exits 1 with a line that begins `no store in` and names `praxis init`, and `praxis mcp` and `praxis view mcp` keep running and answer each call of a tool but `init` with that line |
| A claim | Its number in the store, such as `px-3`, or its id | |
| Its named view | `--view NAME`, which reads with the choices of the named view `NAME`; `NAME` is a name, the name of a file in `.praxis/views/` in the store's folder, and the command refuses a path, such as `--view ./view` | The named view `default` |
| Its key | `--key NAME`, the private key in the file `.praxis/keys/NAME` of the store's folder, which `praxis key NAME` makes | No key: `praxis claim` and `praxis sign` write nothing and exit 1, and `praxis tui` and `praxis mcp` take the option for the writes of their sessions; every other command signs no action, refuses the option, and exits 1 |

A command refuses a store whose tables differ from those that its version of Praxis makes, such as a store that an earlier version made: move that store's folder aside, and `praxis init` makes a new store there.
