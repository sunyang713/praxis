# The command line

The `praxis` command writes claims and assignments, does work, and reads a store. `praxis` with no command prints every option.

## Commands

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

## What a command opens

| A command finds | By | Without it |
|---|---|---|
| Its store | `--store DIR`, which opens `DIR/.praxis/` and creates the directory on first use | The nearest `.praxis/` above the directory it runs in, or `~/.praxis/` when there is none |
| A claim | Its number in the store, such as `px-3`, or its hash | |
| Its tag | `--tag TAG`, which reads with that tag's machines and keys | The tag `default` |
| Its key | `--key FILE`, a private key's file or a public key's file whose private half ssh-agent holds | The first key in `~/.ssh` |

A tag with no file trusts the signing key and the machine that asks the key's holder.

[The query](../SPEC.md#the-query) in SPEC gives the query's grammar and the query for each reading.
