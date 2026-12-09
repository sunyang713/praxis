# The command line

The `praxis` command writes claims and assignments, does work, and reads a store. `praxis help` prints every command with its options, `praxis help <command>` describes one command, and `man praxis` shows the manual page, which holds every description. `--help` after any command prints what `praxis help` prints and writes nothing. A statement that begins with `-` follows `--`, as in `praxis claim -- "-40 is where Celsius meets Fahrenheit"`, and any other argument that begins with `-` and is no option is refused.

## Writing

| Command | Writes |
|---|---|
| `praxis claim "<statement>"` | A claim |
| `praxis claim < <file>` | A claim whose statement is the bytes of standard input, which may be any bytes; `praxis revise` with no statement reads them the same way |
| `praxis claim --premise <claim>... --conclusion <claim>` | A claim that its premises give its conclusion |
| `praxis claim --premise <claim>...` | A NOT: a claim that its premises are not all true |
| `praxis revise "<statement>" --revises <claim>...` | A revision of the claims it revises; the premises and conclusion forms of `claim` work here too |
| `praxis revise --machine <file> --revises <machine>...` | A revision of a machine, which takes over the earlier machine's assignments; each of your tags that trusts the earlier machine then trusts the new one too |
| `praxis assign <claim> <machine file or hash>` | An assignment: the machine is to run on the claim |
| `praxis withdraw <assign action>...` | The end of the assignments that the named `assign` actions made |

## Working

| Command | Does |
|---|---|
| `praxis work [QUERY]` | Runs each trusted machine on its ready claims, and signs each exit 0 or 1; a query narrows the claims |
| `praxis trust <machine or key>...` | Adds machines and keys to a tag |
| `praxis distrust <machine or key>...` | Removes machines and keys from a tag |

`trust` and `distrust` name a machine by its file or its hash, and a key by its file or by `key:` and its id.

## Reading

| Command | Shows |
|---|---|
| `praxis tui` | The terminal interface, where `?` lists the keyboard shortcuts |
| `praxis query '<query>'` | The claims and machines a query selects; a query is an s-expression such as `'(accepted *)'`, or a name such as `accepted` |
| `praxis diff <action>` | The claims that the store now reads worse than it did at that action: no longer accepted, or newly in a contradiction |
| `praxis diff <first action> <second action>` | The same, from the store at the first action to the store at the second |
| `praxis diff --with TAG` | The same, from the reading with the command's tag to the reading with that tag's and `TAG`'s machines and keys together |
| `praxis diff --narrow '<query>'` | The same, for the query's claims alone |
| `praxis mcp` | Nothing: it serves the store to a model's session over MCP, the Model Context Protocol |

[The query](../SPEC.md#the-query) in SPEC gives the query's grammar and the query for each reading.

## What a command opens

| A command finds | By | Without it |
|---|---|---|
| Its store | `--store DIR`, which opens `DIR/.praxis/` and creates the directory on first use | The nearest `.praxis/` above the directory it runs in, or `~/.praxis/` when there is none |
| A claim | Its number in the store, such as `px-3`, or its hash | |
| Its tag | `--tag TAG`, which reads with that tag's machines and keys | The tag `default` |
| Its key | `--key FILE`, a private key's file or a public key's file whose private half ssh-agent holds | The first key in `~/.ssh` that [Installing](01-install.md#requirements) lists |

A tag with no file trusts the signing key and the machine that asks the person whose key it is.
