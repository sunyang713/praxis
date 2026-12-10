# The command line

The `praxis` command writes claims, the statements in a store, and assignments, which ask that a machine run on a claim; it runs the machines, and it reads the store. `praxis help` prints every command with the command's options, `praxis help <command>` describes one command, and `man praxis` shows the manual page, which contains every description. `--help` after any command prints what `praxis help` prints and writes nothing. To write a statement that begins with `-`, put `--` before the statement, as in `praxis claim -- "-40 is where Celsius meets Fahrenheit"`. `praxis` refuses any other argument that begins with `-` and names no option.

```mermaid
flowchart LR
  accTitle: What each command writes and reads
  init[/"praxis init"/] -->|makes the store, with no action in its log| log[("the store's log of actions")]
  claim[/"praxis claim"/] -->|writes a claim action| log
  revise[/"praxis revise"/] -->|writes claim and revise actions| log
  assign[/"praxis assign"/] -->|writes an assign action| log
  withdraw[/"praxis withdraw"/] -->|writes a withdraw action| log
  work[/"praxis work"/] -->|runs| machine[["each machine that the tag trusts"]]
  work -->|writes a sign action for each exit 0 or 1| log
  mcp[/"praxis mcp"/] -->|writes claim, revise, and assign actions for a session| log
  trust[/"praxis trust, praxis distrust"/] -->|writes| tag[/"a tag: a file of ~/.config/praxis/tags/"/]
  log -->|read by| read[/"praxis query, praxis diff, praxis tui, praxis view, praxis mcp"/]
  tag -->|read by| read
  tag -->|read by| work
```

Each arrow is labeled with what it does: `praxis init` makes the store, a command writes to the store's log or to a tag, `praxis work` runs the machines that the tag trusts, and the reading commands read the log with a tag. A tag is a file outside the store, so `praxis trust` changes what a reading counts and writes nothing to the log. The parallelograms are commands and a tag's file, the cylinder is the store's log, and the box with doubled sides is a machine; the diagram is drawn by hand.

## A store

`praxis init` makes a store, the folder `.praxis/`, in the directory that the command runs in, or in `DIR` with `--store DIR`, and prints the store's folder. Each command run in that directory or in a directory below it then opens that store. In a directory that already has a store, `praxis init` changes nothing and says so.

```sh
mkdir ~/trial
cd ~/trial
praxis init
```

## Writing

| Command | Writes |
|---|---|
| `praxis claim "<statement>"` | A claim |
| `praxis claim < <file>` | A claim whose statement is the bytes of standard input, whatever the bytes are |
| `praxis claim --premise <claim>... --conclusion <claim>` | A claim that its premises give its conclusion |
| `praxis claim --premise <claim>...` | A NOT: a claim that its premises are not all true |
| `praxis revise "<statement>" --revises <claim>...` | A revision of the claims named after `--revises` |
| `praxis revise --machine <file> --revises <machine>...` | A revision of a machine, which carries the earlier machine's assignments forward |
| `praxis assign <claim> <machine file or hash>` | An assignment: the machine is to run on the claim |
| `praxis withdraw <assign action>...` | The end of the assignments that the named `assign` actions made |

`praxis revise` with no statement, no premise, and no `--machine` reads its statement from standard input, as `praxis claim` does, and `--premise` and `--conclusion` work for `revise` as they do for `claim`. After a revision of a machine, each of your tags that trusts both the earlier machine and your key also trusts the revision.

## Working

| Command | Does |
|---|---|
| `praxis work [QUERY]` | Runs each machine that the tag trusts on each current claim that is assigned to the machine, has no `sign` from the machine, and has every premise accepted, and signs each exit 0 or 1 with your key; a query narrows the claims |
| `praxis trust <machine or key>...` | Adds machines and keys to a tag, a named set of the machines and the keys you trust |
| `praxis distrust <machine or key>...` | Removes machines and keys from a tag |

`praxis work` prints one line for each run on standard output, and each machine's trace, under a line `trace of` and the run, on standard error. For `trust` and `distrust`, name a machine by the machine's file or hash, and a key by the key's file or by `key:` and then the key's id.

## Reading

| Command | Shows |
|---|---|
| `praxis tui` | The terminal interface, where `?` lists the keyboard shortcuts |
| `praxis view` | Nothing: it serves the store to a web browser on this computer and prints the address |
| `praxis query '<query>'` | The claims and machines a query selects; a query is an s-expression such as `'(accepted *)'`, or a name such as `accepted` |
| `praxis diff <action>` | The claims that read worse now than at that action: claims no longer accepted, and claims newly in a contradiction |
| `praxis diff <first action> <second action>` | The same, from the store at the first action to the store at the second |
| `praxis diff --with TAG` | The same, from the reading with the command's tag to the reading with that tag's and `TAG`'s machines and keys together |
| `praxis diff --narrow '<query>'` | The same, for the query's claims alone |
| `praxis mcp` | Nothing: it serves the store to a model's session over MCP, the Model Context Protocol |

The page that `praxis view` serves counts the claims in each reading, and a claim's page links to the claims that give it, the claims it gives, the NOTs that name it, and its versions. [The query](../SPEC.md#the-query) in SPEC gives the query's grammar and the query for each reading.

## What a command opens

| A command finds | By | Without it |
|---|---|---|
| Its store | `--store DIR`, which opens `DIR/.praxis/` and creates the directory on first use | The nearest `.praxis/` in or above the directory that the command runs in, or `~/.praxis/` when no such folder exists |
| A claim | Its number in the store, such as `px-3`, or its hash | |
| Its tag | `--tag TAG`, which reads with that tag's machines and keys | The tag `default` |
| Its key | `--key FILE`, a private key's file or a public key's file whose private half ssh-agent holds | The first key in `~/.ssh` that [Installing](02-install.md#requirements) lists |

A tag is a file of `~/.config/praxis/tags/`. Until a tag has a file, the tag trusts your key and your own machine, the machine that asks you whether a claim is true.

A command refuses a store whose tables differ from those that its version of Praxis makes, such as a store that an earlier version made. The command stops before it reads or writes the store, and prints the store's folder and the step: move the folder aside, and the next command makes a new store there.
