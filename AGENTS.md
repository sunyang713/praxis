# Working on Praxis

[SPEC.md](SPEC.md) is Praxis's design, and the code follows it. A change starts in SPEC: its nine statements change only on the maintainer's ruling, every other section of SPEC is derived from the nine statements, and a change to SPEC is committed on its own before the code that follows it.

```mermaid
flowchart LR
  N["The nine statements: changed by the maintainer's ruling"]
  S["SPEC's other sections: derived, in a commit of their own"]
  C["The code: a later commit"]
  T["The tests: the real program at a real boundary"]
  N --> S --> C --> T
```

## Before a change

1. Read SPEC.md whole.
2. Use SPEC's words. A thing with no word in SPEC is described in SPEC's words and takes no noun of its own.
3. Derive a point that SPEC does not state from the nine statements, and name the statement it follows from in the commit message.
4. Bring a new noun, kind, mode, role, or category to the maintainer, with SPEC's words and one of SPEC's case studies that show the nine statements cannot express it.

SPEC holds the design alone: no description of the code, no history, no status, and no decision log.

## Code

| Rule | Form |
|---|---|
| No comments | A name, a type, or a test states what a comment would |
| Structure, not checks | A module's privacy or a type holds a rule, and no test reads the source's text |
| Derived or asked | No constant without a derivation, and no code without a caller |
| Names | A name with one reference is inlined; a set, a tuple, a map, or a composition carries cases in place of an enum; a total value stands in place of an `Option` |
| Errors | An error propagates with `?` to the one boundary, a command's exit code or the MCP's reply |
| Tests | A test runs the real program against a real boundary: a process, a signal, the clock |
| Machines | A machine reads the claim's context on stdin and nothing else, exits 0 to accept, 1 to reject, and above 1 for no verdict, and names every setting, such as its model and its prompt, in its own bytes |

## Build and test

| Want | Command |
|---|---|
| A build | `cargo build --release --locked --workspace` |
| The tests | `make test`, which runs `cargo nextest run --release --workspace` |
| The lints | `cargo clippy --release --workspace --all-targets` |
| The license check | `make licenses`, which runs cargo-deny |
| An install | `make install PREFIX=<directory>` |

`tests/cli.rs` needs `ssh-keygen`, `sqlite3`, and `expect` on `PATH`. A check against a scratch store passes `--store`, since a command otherwise opens the nearest `.praxis/` or `~/.praxis/`.

## Commits and prose

A commit message is one imperative sentence under 60 characters that ends with a period. Prose in SPEC, in commit messages, and in replies to the maintainer is plain full sentences, with no coined phrases.
