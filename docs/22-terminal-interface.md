# The terminal interface

`praxis tui` shows a store in the terminal as two panes: on the left, a list of claims or of machines, and on the right, the claim or the machine under the cursor in full. You move through the list with keys, and you change what the list shows along five dimensions: the side (claims or machines), the relation (such as premise or conclusion), the rendering (such as an outline or a matrix), the named view, and the time (any earlier action of the log). From the same keyboard you write claims, revisions, and assignments, run `praxis work`, and change what a named view trusts. The interface reads the store again every second, and `?` lists every key on the screen. [A first store](03-first-store.md) shows a first use; this page describes the whole interface.

```text
 Tab claims machines  r derivation conclusion premise assignment  o of  v flat outline …   ← tab bar
┌──────────────────────────────────────┬───────────────────────────────────────────────┐
│ caption: what the rendering draws    │ the member under the cursor, in full:         │
│ the list: one row for each claim     │ its words, id, relations, sign actions,       │
│ or machine, with its work word and   │ why it is accepted, and its history           │
│ its truth word                       │                                    store path │
│                                      ├───────────────────────────────────────────────┤
│ query line: the query, e.g. current  │ praxis work: the trace of the last run        │
├──────────────────────────────────────┴───────────────────────────────────────────────┤
│ the keys, while ? is on                                                              │
├──────────────────────────────────────────────────────────────────────────────────────┤
│ , . named view default  [ ] live 3f2a…   message                       4 of 12 · ? keys │ ← status line
└──────────────────────────────────────────────────────────────────────────────────────┘
```

The diagram is drawn by hand. The activity area under the right pane appears after the first `praxis work` that the interface runs, and the panel of keys appears while `?` is on.

## Starting

Run `praxis tui` in a folder of the store, or name the store and the key:

```sh
praxis tui [--store DIR] [--key FILE]
```

- Without `--store`, the interface uses the nearest folder, from the current folder up, that contains `.praxis/praxis.db`, and otherwise your home folder. DIR is the folder that contains `.praxis`.
- Without `--key`, the interface signs with the first of `~/.ssh/id_mldsa44_ed25519.pub`, `id_ed25519.pub`, `id_ecdsa.pub`, and `id_rsa.pub` that exists. With no key, the interface still opens and reads, and each write fails with the key's error.
- The interface starts in the named view `default`. A named view is a file in `~/.config/praxis/views/`, and `,` and `.` switch to the others.

## The screen

### The tab bar

The tab bar names the five dimensions and marks the current value of each in bold: `Tab` switches between `claims` and `machines`, `r` names the relation, `o` turns it, and `v` names the rendering. On the claims side, the relations are `derivation`, `conclusion`, `premise`, and `assignment`; on the machines side, they are `revision` and `assignment`. A relation whose query fails is left out of the bar.

### The list

The list's first line is the rendering's caption, which states what the rendering draws, such as "under each, its premise; ↑ marks a row drawn above". Each row has a label, `px-N` for a claim or the first 8 hex digits of a machine's hash, then a short form of the member, then two words:

| Member | Short form | Work word | Truth word |
|---|---|---|---|
| A claim with a statement | The statement's first line | `leased`, `ready`, or `unsigned` | `revised`, `contradiction`, `contested`, or `accepted` |
| A claim with premises | `p1 ∧ p2 → conclusion` | As above | As above |
| A NOT | `p1 ∧ p2 → ⊥` | As above | As above |
| A machine | `N claims N accepts N rejects` | `yours`, `bytes`, or `no bytes` | `trusted` when the named view trusts it |

Each claim's label takes the color of its truth word: green for accepted, yellow for contested, red for contradiction, and no color for revised. A claim that is not accepted has no truth word. A focused member, which `Space` marks, is bold with `▌` in the gutter. The list's last line is the query, such as `current`, and the list reads ` nothing` when the query finds no member, or shows the query's error in red.

### The detail pane

The right pane shows the member under the cursor, from top to bottom:

1. Its label and its two words.
2. Its statement, or for a claim with premises, `p1 ∧ p2 → conclusion` in full.
3. Its id.
4. Its relations: `premise`, `premise of`, `conclusion`, `conclusion of`, `revision`, `revision of`, `assignment`, and `assignment of`. An assignment's row ends with `accept`, `reject`, `leased`, or `unsigned`.
5. Each `sign` on it: the key, the machine, `proved` in green or `not proved` in red, and `counts` when the named view trusts both the machine and the key.
6. For an accepted claim, `accepted by`, `longest chain`, `contested`, and `depends on`; for a machine, its accepts and rejects.
7. Its `history`: each action that names it.

`l` or `→` moves the keyboard into the pane, where `j` and `k` move by row, and `h`, `←`, or `Esc` move it back to the list. The pane's left border is thick while the pane has the keyboard.

### The status line

The status line's left part reads `, . named view default  [ ] live <last action>`, which names the keys that change the named view and the time. In an earlier action of the log, it reads `at <action> of <last>, read-only` with that action's change. The middle shows the last message, in red when it is an error. The right part shows the cursor's place, such as `4 of 12`, and `? keys`.

## What the list shows

### Sides, relations, and renderings

`Tab` switches between the claims and the machines, and each side keeps its own place. `r` and `R` step through the side's relations, and `o` turns the relation: `premise` draws each claim's premises, and `premise of` draws the claims that each claim is a premise of. `v` and `V` step through the eight renderings:

| Rendering | Caption, for the relation R |
|---|---|
| `flat` | in the query's order |
| `outline` | under each, its R; ↑ marks a row drawn above |
| `layered` | below each, its R |
| `matrix` | a dot where the row's R is the column |
| `columns` | R of · the set · R |
| `sentence` | in words |
| `formula` | each from its R |
| `rails` | each above its R |

In `outline`, `←` marks a row that concludes the row above it, `→` a row that the row above concludes, and `∧` two premises of one claim. In `matrix`, a cell of a claim and a machine shows `accept`, `reject`, `leased`, or `unsigned`, and the status line describes the cell under the cursor. `h` and `l` move across a `matrix`, a `columns`, or a `layered` rendering. `z` draws the rendering across the whole width.

### The query

The list is a query in [SPEC's grammar](../SPEC.md#grammar), and it starts as `current` on the claims side and `machines` on the machines side.

- `:` opens the query, filled in with the current one. Type a query and press `Enter`; a query that fails keeps the prompt open with the error.
- `/` searches the statements, as `(match "text")`, and an empty search removes it.
- `n` narrows the list to a named set, such as `accepted`, `contested`, `contradiction`, `current`, `focus`, `leased`, `ready`, `revised`, or `unsigned`, or to any set that you type. The prompt lists the named sets of the side, and a prefix that matches one set is enough. Narrowing by a set again removes it, and an empty answer removes every narrowing. On the machines side, the named sets are `focus`, `trusted`, and `machines`.
- `Space` adds the member under the cursor to the set `focus`, or removes it.

### In and out

`Enter` makes the list the member under the cursor and every member that it reaches by the relation, again and again: with `premise`, the claim and all the claims under it. `Shift-Enter` does the same in the other direction, with what reaches the member. `Esc` returns to the list before, one step at a time.

### Named views and time

`,` and `.` switch to the previous and the next named view, and the list is read again with that view's machines and keys. [How Praxis reads a store](06-reading.md#two-agents-one-log) explains named views.

`[` reads the store at one action earlier, and `]` at one action later, up to the last action, where the status line reads `live`. At an earlier action, the interface is read-only, and a key that writes replies "time mode is read-only; ] steps toward live".

## Writing from the interface

Each write signs an action with your key, and no key asks for a confirmation.

| Key | What it writes |
|---|---|
| `C` | A claim with the statement that you type, on its own. |
| `E` | A `revise` in which the claim that you name revises the claim under the cursor. Write the revision first with `C`. |
| `M`, then `Enter` | An `assign` of each focused claim, or of the claim under the cursor, to the machine that you choose: `M` moves to the machines, and `Enter` on a machine writes the assignments. `Esc` leaves without writing. |
| `M`, then `P` | The same assignments, to the machine in a file that you name by its path. |
| `A` | An `assign` of your own machine to the claim, if it has none, then a run of `praxis work` on the claim, which asks you. Answer `y` if the claim is true, `n` if it is not, or `Esc` to sign nothing. |
| `W` | Runs `praxis work` on the claims on screen, in the named view, and shows its trace under the right pane. Each run writes its `sign`. |
| `T` | Adds the machine under the cursor to the named view's file in `~/.config/praxis/views/`, or removes it. This changes what you trust and writes nothing to the store. |
| `P` | On the machines side, adds the machine in a file that you name to the named view. |

[Doing the work](07-working.md) explains `praxis work` and your own machine, and [Revisions](08-revisions.md) explains a revision.

## Every key

`?` shows the same keys in the same groups. In a prompt, typing adds to the text, `Backspace` deletes a character, `Ctrl-U` clears the text, `Enter` submits, and `Esc` or `Ctrl-C` cancels. While `praxis work` asks, only `y`, `n`, and `Esc` act.

| Group | Key | What it does |
|---|---|---|
| move | `j` `↓` | next claim, row, or machine |
| move | `k` `↑` | previous claim, row, or machine |
| move | `h` `←` | left in a rendering; out of the detail |
| move | `l` `→` | right there, else into the detail pane |
| move | `g` `Home` | first claim, row, or machine |
| move | `G` `End` | last claim, row, or machine |
| go | `Shift-Enter` | in by the other direction: what reaches it |
| go | `Enter` | in: it and what it reaches; or assign to it |
| go | `Esc` | out: of the pane, the assigning, the last in |
| dimensions | `Tab` | the other side, as it was left |
| dimensions | `r` | next relation |
| dimensions | `R` | previous relation |
| dimensions | `o` | turn the relation: R, or R of |
| dimensions | `v` | next rendering |
| dimensions | `V` | previous rendering |
| dimensions | `n` | narrow to a named set or widen; empty clears |
| dimensions | `,` | previous named view: other machines and keys |
| dimensions | `.` | next named view: other machines and keys |
| dimensions | `[` | time: one action earlier |
| dimensions | `]` | time: one action later, up to live |
| query | `:` | type a query |
| query | `/` | search: (match "text"); empty clears |
| focus | `Space` | focus or unfocus the claim or machine |
| write | `C` | new claim, on its own |
| write | `E` | revise this claim with a claim in the store |
| write | `M` | assign the focused claims, else this one |
| write | `A` | prove the claim yourself |
| write | `W` | work the claims on screen |
| write | `T` | trust the machine in the named view, or distrust it |
| write | `P` | a machine's file by path: assign, else trust |
| screen | `z` | the rendering across the whole width, or beside the detail |
| screen | `?` | the keys, or the screen without them |
| screen | `q` | quit |
| screen | `Ctrl-C` | quit |
