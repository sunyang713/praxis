# Praxis

Praxis is a proof-management calculus over a graph of claims. A claim is a proposition and a task at once. Six events — `claim`, `compose`, `revise`, `prove`, `accept`, `reject` — are the only writes, and an append-only log of them is the sole source of truth; every other table is a projection of the log. A machine is a tactic: a finite automaton whose steps run delegates, programs that turn a claim's context into bytes, and its last output becomes the claim's proof. Truth is a judgment separate from proof. Every read is a query, an s-expression whose value is a set of claims. Three interfaces — a TUI for a person, an MCP server for an LLM session, a CLI for scripts — translate their protocols into the same core functions. One SQLite file under `~/.praxis/`, Rust, local, bytes only.

This file is the design. It overrides the `praxis-*` documents in djs's `artifacts/`, which are history. A decision lands as an edit to this file, in the same commit as any code it changes; the decisions are listed at the end.

```mermaid
flowchart TB
  subgraph interfaces["interfaces: import core only"]
    tuiC["tui: a person"]
    mcpC["mcp: an LLM session"]
    cliC["cli: scripts"]
  end
  coreC["core: runner, bindings, delegates, context, query, store, api"]
  subgraph leaves["leaves: import nothing"]
    graphC["graph: log, projections, lease"]
    machineC["machine: automaton, notation"]
    casC["cas: blobs by hash"]
  end
  db[("one SQLite file")]
  proc["delegate: a subprocess"]
  tuiC --> coreC
  mcpC --> coreC
  cliC --> coreC
  coreC --> graphC
  coreC --> machineC
  coreC --> casC
  graphC --> db
  casC --> db
  coreC -- "stdin: context; stdout: bytes; exit: σ" --> proc
```

| Area | Status | Code |
|---|---|---|
| Graph: log, projections, invariants, lease, snapshot, the log read back and replayed to a prefix | built | [`graph/`](graph/src/lib.rs), [`schema.sql`](graph/src/schema.sql) |
| CAS | built | [`cas/`](cas/src/lib.rs) |
| Machines: the automaton and its notation | built; analyses deferred (PD15) | [`machine/`](machine/src/lib.rs), [`notation.rs`](machine/src/notation.rs) |
| Bindings, delegates, context, runner | built | [`core/`](core/src/lib.rs) |
| Query | built | [`query.rs`](core/src/query.rs) |
| Store: what every interface opens | built | [`store.rs`](core/src/store.rs) |
| API: the read and the write a wire protocol carries | built | [`api.rs`](core/src/api.rs) |
| TUI | built, but for running a machine; keys and glyphs are candidates | [`tui/`](tui/src/lib.rs) |
| MCP | built | [`mcp/`](mcp/src/lib.rs) |
| CLI | unspecified | [`cli/`](cli/src/lib.rs) |

## Principles

| Principle | Rule | Decision |
|---|---|---|
| Bytes only | Praxis stores, hashes, proves, and hands on the bytes a step prints. Files, repositories, and version control belong to the bindings. Praxis is publishable without djs. | PD17 |
| No approval gates | No human gate stands between a proof and its acceptance. | PD2 |
| An LLM is never an oracle | A verdict (`fail`) comes only from an executable's exit code, a decision procedure. | PD13 |
| Each object in its own shape | Proof detail is typed tables; configuration is arguments; a delegate's context is length-prefixed records; a machine is its notation; a query is an s-expression. | PD4, PD14, PD19 |
| Extractable, layered | No path leaves `praxis/`. Leaves import nothing, `core` composes them, interfaces import `core` only. | PD8, PD9 |
| Fix forward | The log only grows. A correction is a new event beside the old one. | — |
| Derived or asked | A choice is derived from a source or a need, or asked. No constant without a derivation; no code without a caller. | — |

## The graph

### Claims

A claim has an id, a request (text), and a creation time. An id is `px-N`, with N one past the number of claims at creation. `revise` replaces the request and keeps the id. Nothing tells a typo from a change of meaning, so every revision is a new proposition: its old proof goes stale, and its truth, with every truth that rested on it, is cleared. Timestamps are UTC, ISO 8601, millisecond precision, from the database's clock.

### Events

| Event | Detail tables | Effect on the projections | Refused when |
|---|---|---|---|
| `claim` | `log_claim (request)` | a `claim` row with a fresh id | — |
| `compose` | `log_compose_claim (claim, request)`, `log_compose_part`, `log_compose_dep`, `log_compose_supersede` | the new claims, and exactly the edges given; a new claim is a part of nothing unless an edge says so | an edge's existing end names no claim; an edge closes a cycle through `part ∪ dep ∪ supersede`, or breaks a relation's shape |
| `revise` (PD23) | `log_revise (request)` | `claim.request` set to the new request; `truth` removed as `reject` removes it; the proof stays, and is stale | a live lease holds the claim: a run reads the request once, at its start, so its prove would record a request its proof never answered |
| `prove` | `log_prove (form)`; `log_fence (epoch)` when written under a lease | `proof` set to the form and to the claim's request at that moment; `proof_dep` re-recorded as each dependency's current form | under a lease, the epoch is not the claim's live one |
| `accept` | — | a `truth` row | a part or a dependency is not true; a live lease holds the claim |
| `reject` | — | `truth` removed from the claim and from every claim reached from it by steps, in any order, up a part edge (to the claim it is a part of) or back along a dependency edge (to a claim that depends on it); proofs stay | — |

Every event but `claim` names a claim that exists. `compose` names the claim it is written on; its edges join any claims, new ones by index and existing ones by id. `form` is a CAS hash held as text: the graph stores it and never reads the CAS. `prove` has two paths: unfenced, for a person, and `prove_holding`, under a lease. One command writes one event, its detail, and its projection in one transaction.

### The log

`log (seq, claim, type, ts)` with one typed detail table per event type that carries detail, each `log_<type>` (PD37). Every log table refuses UPDATE and DELETE by trigger. The projections — `claim`, `truth`, `part`, `dependency`, `supersede`, `proof`, `proof_dep` — are a function of the log: `rebuild` empties them and replays every event through the same projector. Preconditions on the lease, which is live state, are triggers on the log, so replay re-projects without judging an event against a lease that is gone.

`log` reads the events back in order, each with its typed detail. A claim's history is the events that name it: the claim an event is written on, and a compose's new claims and both ends of its edges. `at (seq)` replays the first events through `seq`, by the same projector, into a store held in memory, and reads its snapshot: the graph as it stood after event `seq`. No lease is live there; a lease is not the log's.

### Relations

Each edge reads `(claim, other)`. The three relations lie over the same set of claims and carry different kinds of structure.

| Relation | Stored | Reads | Shape | Enforced by |
|---|---|---|---|---|
| `part` | `part (claim, of)` | claim is a part of `of` | forest | `claim` PRIMARY KEY; `CHECK (claim != of)` |
| `dep` | `dependency (claim, "on")` | claim depends on `on` | DAG | PRIMARY KEY `(claim, "on")`; `CHECK (claim != "on")` |
| `supersede` | `supersede (claim, of)` | claim replaces `of` | chains | `claim` PRIMARY KEY; `of` UNIQUE; `CHECK (claim != of)` |

Acyclicity holds across the union of all three, checked from the edges each `compose` adds.

### Derived states

| State | Holds when |
|---|---|
| true | the claim has a `truth` row |
| proved | the claim has a `proof` row |
| open | neither |
| stale | proved, and an input changed since the prove: the request differs from the one recorded at prove time (PD23), or some dependency now holds a proof whose form differs from the one recorded at prove time, or none was recorded |
| leased | a `token` row with `expires` ahead of the database's clock |
| superseded | another claim replaces it |

### The lease

A lease is the claim mutex and nothing more: one holder per claim, no roles, no tiers (PD10).

| Operation | Effect | Refused |
|---|---|---|
| `acquire (claim, holder, lease)` | a lease at the next epoch, ending `lease` from now | a live lease holds the claim (`Held`) |
| `renew (token, lease)` | the live lease ends `lease` from now | the token's lease lapsed or was superseded (`Lapsed`) |
| `release (token)` | the live lease ends now | as `renew` |

A `token` row is never deleted and its epoch only grows, both by trigger, so a holder whose lease lapsed can never write as its successor. The database's clock is the one clock every holder shares. An event written under a lease records its epoch, and the log refuses it unless that epoch is the claim's live one.

### Snapshot

`snapshot` reads, in one transaction, the last `seq` (0 before the first event), every claim in creation order, the three relations, `truth`, `proof`, and the derived `stale` and `leased` sets.

## The CAS

`blobs (hash, content)`: bytes named by their SHA-256, written as 64 lowercase hex digits. Blobs refuse UPDATE and DELETE by trigger. `put` of bytes already stored changes nothing; `get` of an absent hash is an error. The CAS knows no claim and no machine. A blob is bytes: there is no manifest and no tree format.

## Machines

### The automaton

`M = (S, s₀, F, Σ, δ, V)`.

| Part | Meaning |
|---|---|
| S | the states: steps `S ∖ F`, in declaration order, and finals `F` |
| s₀ | the first step; never final |
| F | the finals, non-empty; each has an accept policy, `auto-accept` or hold |
| Σ | `{done, fail}`, fixed |
| δ | `(S ∖ F) × Σ ⇀ S`, partial |
| V | for each step, the steps whose latest outputs it reads |

A machine knows no claim, no prompt, and no graph. Every target it holds is a state (`Machine::new` refuses a dangling one).

### Notation

```text
machine      = "machine" name "{" declaration* transition* "}"
declaration  = name "[" annotation ("," annotation)* "]"
annotation   = "initial" | "final" | see | "auto-accept"
see          = "see" name+
transition   = name "--" event "-->" name
event        = "done" | "fail"
name         = [A-Za-z0-9_] [A-Za-z0-9_-]*
```

A name is declared once and an annotation given once per declaration. `initial` is on the first non-final declaration and nowhere else. A final state has no `initial` and no `see`; `auto-accept` is on finals only. `see` names declared steps, never finals. A transition joins declared states, and none leaves a final. δ has one row per state and event. Keywords are positional, so a state may be named `done`.

### Bindings

β gives each step one binding. `bind` refuses a β whose length is not `|S ∖ F|`, and a prompt bound to a step with a `fail` transition (PD13). It does not refuse an `auto-accept` final reachable without a check (PD16).

| Binding | Type | Runs as | Event |
|---|---|---|---|
| Prompt (bytes) | Context → Artifact | `claude -p`, started in the configured directory; stdin is the prompt's bytes, then the context | `done`; a nonzero exit from claude is `error` |
| Check (path) | Context → Σ × Artifact | the executable, no arguments; stdin is the context | exit 0 `done`, exit 1 `fail` |

## Delegates

### Process

A delegate leads its own process group, reads its whole input on stdin, and prints its output on stdout.

| Outcome | Event |
|---|---|
| exit 0 | `done` |
| exit 1 | `fail` |
| any other exit, or a signal | `error`: no transition fires, and the machine stops |
| the time limit | SIGTERM to the group, then SIGKILL after `GRACE`; `error` |

When the leader exits, whatever it left in its group is killed: a delegate has no side channels. A delegate has no Praxis access and makes no graph write.

### Context

```text
context = record("request", request)
          for each dependency, by id:      record("dependency <id> request", …) record("dependency <id> proof", …)
          for each step in V(s) that ran:  record("from <step index>", output)
record(key, value) = key " " byte-length(value) "\n" value "\n"
```

A length, not a delimiter, ends each value, so the form is total over any bytes. The first header is where a prompt's text ends. The claim id is absent: a delegate has no Praxis access, so the id would be inert.

## The runner

`run (runner, bound machine, claim)`:

1. Read the request and each dependency. Every dependency must be true and proved, or the run is refused (`Blocked`).
2. Acquire a lease of `limit + GRACE`.
3. From s₀, for at most `runner.steps` steps: renew the lease; run the step's binding on the context; on `error`, halt (`Abort`); store the output in the CAS; follow δ. Undefined: halt (`Stuck`). A final: proved. A step: continue, that step's output replacing its previous one.
4. Proved: renew, `prove_holding` with the last output's hash as the proof (PD15), release, then accept if the final has `auto-accept`. Halted: release; nothing is proven.

Prove precedes release and release precedes accept: the fence refuses a prove without the live lease, and a live lease refuses an accept. The trace — each step's index, symbol, and output hash, and how the run ended — is held in memory; a run leaves its events and its blobs, nothing else.

## The query

### Grammar

```text
query    = set | "(" "sort" key set ")"
key      = "created" | "(" "topo" relation ")"
set      = "*" | literal | name
         | "(" "union" set set ")" | "(" "intersect" set* ")"
         | "(" "minus" set set ")" | "(" "image" relation set ")"
         | "(" "match" literal ")"
relation = name | "(" "converse" relation ")" | "(" "closure" relation ")"
literal  = '"' (any character but '"' or '\', or '\' then any character)* '"'
name     = [a-z] [a-z0-9-]*
```

Printing a term and parsing the text give back the term. A parse error names what the grammar expected, what it found, and the character offset.

### Semantics

| Term | Value |
|---|---|
| `*` | every claim |
| `"px-17"` | the claim with that id; ∅ if none has it |
| a name | the set the structure names |
| `(union A B)`, `(minus A B)` | A ∪ B, A ∖ B |
| `(intersect A B …)` | A ∩ B ∩ …, any number of terms (PD29); `*` is its identity, so `(intersect)` is every claim |
| `(image R S)` | everything one step of R reaches from S: `{y : x ∈ S, (x, y) ∈ R}` |
| `(converse R)` | R reversed: `{(y, x) : (x, y) ∈ R}` |
| `(closure R)` | R followed one or more times: the least transitive relation containing R |
| `(match "text")` | the claims whose id, request, or proof contains the text, ignoring case; a proof is read as UTF-8, with invalid bytes replaced |

A query's value is a sequence (PD31). A set's is its claims in creation order. A sort is outermost and takes one set:

| Query | Sequence |
|---|---|
| a set, `(sort created S)` | S in creation order |
| `(sort (topo R) S)` | S with each claim before every claim of S that `(closure R)` reaches from it, so a claim S leaves out still carries the order; ties in creation order; on a cycle, the oldest claim left first |

A structure interprets the names: the claims, and each named set and relation. The graph's are the sets `true`, `proved`, `leased`, `stale` and the relations `part`, `dep`, `supersede`, as stored. An interface or a plugin adds its own names before evaluation; that argument is the plugin seam. A name the structure lacks is an error.

### Derived vocabulary

| Reading | Query |
|---|---|
| children of x | `(image (converse part) "x")` |
| parent of x | `(image part "x")` |
| descendants of x | `(image (closure (converse part)) "x")` |
| what x depends on, transitively | `(image (closure dep) "x")` |
| what depends on x | `(image (converse dep) "x")` |
| versions after x | `(image (closure (converse supersede)) "x")` |
| roots | `(minus * (image (converse part) *))` |
| leaves | `(minus * (image part *))` |
| open leaves whose dependencies are all true | `(minus (minus (minus * true) (image part *)) (image (converse dep) (minus * true)))` |

Aliases come after the primitives, as ergonomics.

## Interfaces

Each interface translates its protocol into `core` functions and reaches nothing past `core`. Every write is one of the six events, so the store's invariants hold for every interface.

Every interface opens the same store: `~/.praxis/praxis.db`, the graph and the CAS in one file, through `core::store`. It carries the graph's events and reads and adds the person's prove: the proof's bytes into the CAS, their hash into the graph. The TUI's focus set is `~/.praxis/focus`, one claim id per line. Each binary reads `HOME` once, at its boundary, creates `~/.praxis/` if it is absent, and hands the paths down; every function below the boundary takes its paths as arguments (PD4, PD25). No one names a path. The TUI and the MCP serve a person who is present and driving: they take no lease, and `prove` goes through its unfenced path.

### TUI

| Element | Design |
|---|---|
| Files | `~/.praxis/praxis.db` and `~/.praxis/focus`, resolved at startup; no arguments. The binary is `praxis-tui` |
| Model | a Mealy machine. `update: (State, Input) → (State, [Effect])` is pure; an input is a key, the tick, a read of the store, a write's new claim, or a failure. Drawing a `State` is pure. The state holds the last read (snapshot, proofs, log, focus), the query, the bases Esc returns to, the active relation, the cursor's claim, folds, the help pane, the time, an open prompt, and the last message. The shell (`tui/src/shell.rs`) runs the effects: a read, one of the six writes, the focus file |
| Views | every view is a query; the screen is its value drawn in the active relation |
| Query | a base term, the terms that narrow it, and a sort; its set is one intersection of the base and the narrowing, reduced: each term once, `*` dropped, a lone term bare (PD29). The sort is outermost (PD31): it comes with a typed query and stays through Enter, Esc, the toggles, and search |
| Query bar | prints the current term after every key; `:` takes a typed term as the base, with no narrowing, and keeps the prompt open on a parse error or an unknown name |
| Relations | Tab cycles the active relation through `part`, `dep`, `supersede`, then any an interface adds; Shift-Tab reverses |
| Shift | reverses every navigation: it is `converse`; on a letter, it makes the key a write (Keys) |
| In, back | Enter sets the base to the cursor's claim and everything below it in the active relation, `(union "x" (image (closure D) "x"))`, where D runs down the screen: `(converse part)`, `dep`, `supersede`. Esc is Enter's inverse only: it returns to the base before the last Enter and keeps the narrowing (PD29). No key undoes |
| Modifiers | a toggle takes its term off when the printed term holds it, from the narrowing or a typed base, and else narrows by it: `leased` in flight, `true` accepted, `focus` |
| Drawing | in the query's sequence: `part` as a tree with folds, its roots and each claim's parts in that order; `dep` and `supersede` in layers (PD33, `tui/src/layer.rs`), every claim above the claims below it: levels by longest path, a dummy per level a long edge skips, barycenter sweeps kept while they remove crossings, blocks on the median upper neighbor compacted left (one of Brandes-Köpf's four passes), each weakly connected component apart, packed into shelves as wide as a square of their area on screen. A box is the claim's truth glyph and id; the request is in the detail pane. Lines leave and enter a box at its middle; under each level, each claim whose lines bend takes a track row unless the runs leave a column between them. A join takes `├ ┤ ┬ ┴ ┼`; where lines that share no claim cross, the vertical passes through, `─│─`. The pane is a window on the layers with the cursor's box at its middle. Motion: `j`/`k` a level down or up to the nearest claim in the component, `h`/`l` the next slot in the level, else the nearest claim that way |
| Panes | the list; the detail pane on the cursor's claim, inbox style (state, request, age, edges in each relation in creation order, history, then the proof, whole); under both, the help pane, toggled by `?`, listing every key |
| Tick | one, 1 s (PD20): re-reads the store, which other processes write; advances the spinner; ages |
| Time mode | the store as of event N (`at`), read-only, stepped one event at a time: `[` earlier, to the empty store at 0; `]` later; the last event is live. The query bar prints event N and what it changed; history shows the events through N. What an event changed: a request's first line, a compose's new claims and its edges, a proof's hash |
| Search | `/` opens on the term's search, and its text replaces it: the query narrows by `(match "text")`, or with no text loses its search |
| Focus | a set of claim ids in its own file, outside the database (PD21), named `focus` in the structure |
| Home | `*` in `part` |
| Writes | create on the cursor's claim by the active relation (below), or a claim on its own; revise; prove with typed text; accept; reject; all refused in time mode. Running a machine is unbuilt (Open) |
| Keys | one table in `tui/src/lib.rs` (`KEYS`): `update` dispatches on it, and `?` lists it. A key that writes to the log is a capital, so Shift is the command mode and a lowercase key never writes (PD30): `C` a claim on its own, `N` create, `U` the converse create, `E` revise, `P` prove, `A` accept, `R` reject. `m` writes the focus file, not the log, and stays lowercase; `G` is a capital that moves. Beyond these, Tab, Shift-Tab, `?`, `:`, `/`, Enter, Esc, its keys are candidates judged on screen |

Create, on the cursor's claim x. Each is one `compose`. With no claim on screen, create makes a claim on its own (`claim`).

| Active relation | Create (`N`) | Converse create (`U`) |
|---|---|---|
| `part` | a new part of x | a new parent of x, if x has none |
| `dep` | a new claim x depends on | a new claim that depends on x |
| `supersede` | a new version of x | — |

Glyphs, one per dimension; candidates until judged on screen:

| Dimension | Values | Candidate |
|---|---|---|
| truth | open, proved, true | `○` `◉` `●` |
| lease | none, live | blank, `◐ ◓ ◑ ◒` one frame per tick |
| stale | no, yes | blank, `↻` |
| superseded | no, yes | blank, `⊘` |
| focus | no, yes | blank, `◆` |
| fold (`part`) | leaf, open, folded | blank, `▾`, `▸` and the count it hides |

Only the runner takes a lease, so a live lease is a running delegate.

### API

`core::api` holds the two objects an interface over a wire protocol carries, and their meaning (PD27). `Query` is a read; `Mutation` is a write of exactly one event, picked by the fields it carries, so no interface names `revise`: an edit of a claim's request is one. An interface hands them to `core` as they arrive; the MCP is one transport, and a published API would be another.

| Object | Fields | Effect | Reply |
|---|---|---|---|
| `Query` | `q` | the query's value | its claims in its sequence, each with the snapshot |
| `Query` | `id` | — | the claim, the snapshot, the events that name it, its proof |
| `Mutation` | `request` | `claim` | every claim the event touched, in creation order |
| `Mutation` | `id`, `request` | `revise` | as above |
| `Mutation` | `id`, `proof` | `prove`, the person's path | as above |
| `Mutation` | `id`, `action` (`accept`, `reject`) | `accept` or `reject` | as above |
| `Mutation` | `id`, any of `parts`, `part_of`, `depends_on`, `supersedes` | one `compose` on `id` | as above |

Any other set of fields is refused, as is a read with both or neither of `q` and `id`, or a field neither object has. `parts` are new claims, each a part of the claim it is nested in, at any depth; each carries a `request` and may carry a `key`, its own `parts`, `depends_on`, and `supersedes`. `part_of`, `depends_on`, and `supersedes` are edges the claim starts. A reference is the `key` of a new claim in the same mutation, or else the id of a claim that exists; a key given twice is refused.

### MCP

JSON-RPC 2.0 over stdio, one message per line; the binary is `praxis-mcp`. It answers `initialize` (protocol `2025-03-26`, server `praxis`), `ping`, `tools/list`, and `tools/call`, and nothing to a notification. Two tools, after `on-llm-tool-ergonomics.md:13` ("The structural pattern is two tools per domain: `query` for all reads, `mutate` for all writes."): `query` takes a `Query` and `mutate` a `Mutation`, as they arrive. A reply is text for an LLM to read:

| Reply | Text |
|---|---|
| A list | one line per claim: id, `[states]` (open, proved, or true, then any of stale, leased, superseded), the request's first line, and the edges it starts; `no claims` for ∅ |
| One claim | its states, creation time, both ends of each relation, the request, its history (`#seq ts on claim: event`), and its proof |
| A refusal | `isError`, and the refusal's text |

The MCP may `accept` (PD27); who accepts is open (PD6).

### CLI

Imports `core` only. Its commands are unspecified.

## Constants

| Constant | Value | Derivation |
|---|---|---|
| `GRACE` | 2 s | the SIGTERM grace of the original design |
| A run's lease | `limit + GRACE` | a delegate returns within `limit + GRACE`; the fence, not the length, keeps a run correct |
| Tick | 1 s | the user's choice (PD20) |
| Claim id | `px-N` | the user's choice |
| The store | `~/.praxis/praxis.db`, `~/.praxis/focus` | the user's choice (PD25): a dotfolder in the home directory, so no one names a path |

## Deployment in djs

These are djs's rules for its deployment of Praxis, not rules of Praxis (PD17). Praxis receives them as the `Claude` value: a program and a directory.

| Rule | Decision |
|---|---|
| Every prompt runs through djs's one `claude` wrapper | PD5 |
| `claude` runs from `~/workspace` | PD11 |
| A delegate's session is a copy of the main session's environment | D33 |
| `praxis-tui` installs as `~/workspace/bin/djs-praxis-tui` (`RUST_BINS`), and the zsh alias `pxt` runs it | PD26 |
| `praxis-mcp` installs as `~/workspace/bin/djs-praxis-mcp` (`RUST_BINS`); `claude/mcp.json` names the server `praxis`, so its tools are `mcp__praxis__query` and `mcp__praxis__mutate` | PD28 |

## Not in Praxis

| Absent | Decision |
|---|---|
| Human approval gates | PD2 |
| Counterparts to linters, typesetting, toolchains: Praxis calls them as functions | PD3 |
| s-expressions outside the query | PD4, PD19 |
| Context files, folders, a workspace lifecycle, `publish` | PD12, PD17 |
| Git or any version control inside Praxis | PD17 |
| CAS manifests and file trees | PD17 |
| Capability tokens and roles | PD10 |
| The March benchmarks as evidence | PD7 |

## Open

| Question | State |
|---|---|
| Relation union is not a primitive, so the reject cascade (the closure of `part ∪ (converse dep)`) has no query | open, no caller |
| Who accepts beyond `auto-accept` | deferred (PD6); the TUI and the MCP accept for now (PD27), and an LLM session that proves can accept its own proof |
| The receipt cursor | deferred with PD6 |
| Persisted runs and named machines (`run` and `machine` tables): running a machine from the TUI, observing a run | unbuilt |
| An edge between two claims that exist, from the TUI: its creates join the cursor's claim only to a new one | no caller in the TUI; the MCP's `mutate` writes one (PD27) |
| Static analyses, machine algebra, a machine's canonical form and hash | deferred (PD15) |
| The adversarial machine | after the interfaces (PD18) |
| Keys and glyphs | candidates on screen; the user judges them |

## Decisions

| Id | Ruling | Date |
|---|---|---|
| PD1 | `prove` is a graph primitive; a tactic ends by calling it. | 2026-11-05 |
| PD2 | No human approval gates. | 2026-11-05 |
| PD3 | Linters, `djs-vis`, typesetting, and toolchains have no Praxis counterpart; Praxis calls them as functions. | 2026-11-05 |
| PD4 | No s-expressions; each object takes the form it already has: proof detail as typed tables, configuration as arguments. Revisit for a tree of terms (done by PD19). | 2026-11-06 |
| PD5 | Praxis owns the LLM call: a function is a prompt run through one `claude` wrapper, or an executable. A rule of djs's deployment since PD17. | 2026-11-06 |
| PD6 | Who accepts stays open; `auto-accept` on a final is the only accept path until a machine needs an acceptor. | deferred |
| PD7 | The March benchmarks are not evidence. | 2026-11-06 |
| PD8 | Praxis lives in djs as `praxis/`, extractable: no path leaves it. | 2026-11-06 |
| PD9 | Leaves `cas`, `graph`, `machine` import nothing; `core` composes them; `cli`, `mcp`, `tui` import `core` only. | 2026-11-06 |
| PD10 | Tokens are the claim mutex and nothing more: one universal role, not a crate. | 2026-11-06 |
| PD11 | `claude` runs from `~/workspace`. A rule of djs's deployment since PD17. | 2026-11-06 |
| PD12 | A delegate's context is on its stdin; its result is its stdout. No files, no folder. | 2026-11-06 |
| PD13 | An LLM is never an oracle: a prompt's event is always `done`; `fail` comes only from a check's exit code. | 2026-11-06 |
| PD14 | The context is records of a header line `<key…> <byte length>`, the bytes, `\n`. Revisit if ASN.1 with COER is adopted. | 2026-11-06 |
| PD15 | The proof is the last step's output. Static analyses, algebra, and canonical form are deferred; implement-verify is a test fixture; red/blue adversarial stays a bet. | 2026-11-08 |
| PD16 | `bind` does not refuse an `auto-accept` final reachable without a check. | 2026-11-08 |
| PD17 | Praxis is bytes only and publishable without djs; files, repositories, and version control belong to the bindings. | 2026-11-08 |
| PD18 | Interfaces before more machines: the TUI first, then the MCP. | 2026-11-08 |
| PD19 | The query is an s-expression over eight primitives: `*`, a claim id, a named set; a named relation; union, intersection, difference; converse; closure (one or more steps); image. | 2026-11-09 |
| PD20 | The TUI has one tick for everything periodic: 1 s. | 2026-11-09 |
| PD21 | `focus` is a set of claim ids in its own file, outside the database, named by argument. | 2026-11-09 |
| PD22 | This file is the design. It overrides the `praxis-*` documents; a decision lands as an edit to it. | 2026-11-09 |
| PD23 | Editing a claim is a sixth event, `revise`: a new request on the same id; truth clears as `reject` clears it; the proof stays and is stale. | 2026-11-10 |
| PD24 | The query gains a ninth form, `(match "text")`: the claims whose id, request, or proof contains the text, ignoring case. | 2026-11-10 |
| PD25 | The store lives in `~/.praxis/`: `praxis.db` and `focus`. Each binary resolves the paths once, at its boundary; amends PD21's "named by argument". | 2026-11-10 |
| PD26 | djs installs the TUI as `djs-praxis-tui`, run by the alias `pxt`. A rule of djs's deployment. | 2026-11-10 |
| PD27 | The MCP is two tools, `query` and `mutate`, over `core::api`'s `Query` and `Mutation`, which a published API would share. A mutation is exactly one event, picked by its fields, so `revise` is no verb of its own. The MCP may `accept`, for now; edges join claims that exist. | 2026-11-11 |
| PD28 | djs installs the MCP as `djs-praxis-mcp`, the server `praxis` in `claude/mcp.json`. A rule of djs's deployment. | 2026-11-11 |
| PD37 | A claim's proof replaces its material: the projection `proof`, `proof_dep`, the set `proved`. The log, once the `proof` table, is `log`, its detail `log_<type>`; "event" keeps its senses. The proof's fields (its machine, context, trace, output, verdict) come next. | 2026-11-11 |
