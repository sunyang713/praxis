# Working on Praxis

[SPEC.md](SPEC.md) is Praxis's design, and the code follows SPEC. A change starts in SPEC, in SPEC's words, and reaches the code in a later commit. The code holds its rules in names, types, and module privacy, with no comments, and each test runs the real program against a real boundary. A commit message is one imperative sentence under 60 characters.

```mermaid
flowchart LR
  N["The nine statements: changed by the maintainer's ruling"]
  S["SPEC's other sections: derived, in a commit of their own"]
  C["The code: a later commit"]
  T["The tests: the real program at a real boundary"]
  N --> S --> C --> T
```

## Before a change

SPEC's nine statements change only on the maintainer's ruling, and every other section of SPEC derives from the nine statements. A change to SPEC lands in a commit of its own, before the commit that changes the code.

1. Read SPEC.md whole.
2. Describe each thing in SPEC's words, and give a thing with no word in SPEC no noun of its own.
3. Derive a point that SPEC does not state from the nine statements, and name the statement the point derives from in the commit message.
4. Bring a new noun, kind, mode, role, or category to the maintainer, with a case study, in SPEC's words, that the nine statements cannot express.

SPEC holds the design and nothing else: no description of the code, no history, no status, and no decision log.

## Code

The code's structure holds each rule: a name, a type, a module's privacy, or a test of the real program.

| Rule | Form |
|---|---|
| No comments | A name, a type, or a test states what a comment would state |
| Structure, not checks | A module's privacy or a type holds a rule, and no test reads the source's text |
| Derived or asked | Every constant has a derivation or the maintainer's ruling, and all code has a caller |
| Names | A value with one reference stays inline, with no name |
| Cases | A set, a tuple, a map, or a composition carries cases in place of an enum |
| Absence | A total value stands in place of an `Option` |
| Errors | An error propagates with `?` to the one boundary, a command's exit code or the MCP's reply |
| Tests | A test runs the real program against a real boundary: a process, a signal, the clock |
| Machines | A machine reads only the claim's context on stdin, exits 0 to accept, 1 to reject, and above 1 for no verdict, and names every setting, such as its model and its prompt, in its own bytes |

## Build and test

`cargo` and `make` build, test, lint, and install Praxis with the toolchain in [`rust-toolchain.toml`](rust-toolchain.toml).

| Want | Command |
|---|---|
| A build | `cargo build --release --locked --workspace` |
| The tests | `make test`, which runs `cargo nextest run --release --workspace` |
| The lints | `cargo clippy --release --workspace --all-targets` |
| The license check | `make licenses`, which checks every dependency's license with cargo-deny |
| An install | `make install PREFIX=<directory>` |

[`tests/cli.rs`](tests/cli.rs) needs `ssh-keygen`, `ssh-agent`, `sqlite3`, and `expect` on `PATH`. A check against a scratch store passes `--store`, since a command otherwise opens the nearest `.praxis/` or `~/.praxis/`.

## Commits and prose

A commit message is one imperative sentence under 60 characters that ends with a period. Prose in SPEC, in the README, in commit messages, and in replies to the maintainer consists of plain, full sentences with no coined phrases.
