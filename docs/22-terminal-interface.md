# The terminal interface

`praxis tui` shows a store in the terminal as two panes: on the left, a list of claims or of the keys that signed them, and on the right, the claim or the key under the cursor in full. You move through the list with the keyboard, and you change what the list shows along five dimensions: the side (claims or keys), the relation (such as premise or conclusion), the rendering (such as an outline or a matrix), the named view, and the time (any earlier action of the log). From the same keyboard you write claims, sign your own judgement of a claim, run the loop of work, and change three of a named view's choices: its trust, the claims that it sets aside, and its goals. The interface reads the store again every second, and `?` lists every key on the screen. [A first store](03-first-store.md) shows a first use; this page describes the whole interface.

```text
 Tab claims keys  r derivation conclusion premise key  o of  v flat outline …           ← tab bar
┌──────────────────────────────────────┬───────────────────────────────────────────────┐
│ caption: what the rendering draws    │ the member under the cursor, in full:         │
│ the list: one row for each claim     │ its words, id, relations, sign actions,       │
│ or key, with its work word and       │ why it is accepted, and its history           │
│ its truth word                       │                                    store path │
│                                      ├───────────────────────────────────────────────┤
│ query line: the query, e.g. *        │ the trace of the last run                     │
├──────────────────────────────────────┴───────────────────────────────────────────────┤
│ the keys, while ? is on                                                              │
├──────────────────────────────────────────────────────────────────────────────────────┤
│ , . named view default  [ ] live 3f2a…   message                       4 of 12 · ? keys │ ← status line
└──────────────────────────────────────────────────────────────────────────────────────┘
```

The diagram is drawn by hand. The activity area under the right pane appears after the first run that the interface starts, and the panel of keys appears while `?` is on.

## Starting

Run `praxis tui` in a folder of the store, or name the store and the key:

```sh
praxis tui [--store DIR] [--key NAME]
```

- Without `--store`, the interface uses the nearest folder, from the current folder up, that contains `.praxis/praxis.db`. Where no such folder exists, `praxis tui` exits 1 with a line that begins `no store in` and names `praxis init`. DIR is the folder that contains `.praxis`.
- `--key NAME` names the private key that signs the interface's writes, the file `.praxis/keys/NAME` in the store's folder, which `praxis key NAME` makes. Without `--key`, the interface still opens and reads, and each write to the log fails with the key's error.
- The interface starts in the named view `default`. Started with `--key` in a store whose named view `default` has no file, it makes that file with the key of NAME trusted. A named view is a file in `.praxis/views/`, in the store's folder, and `,` and `.` switch to the others.

## The screen

### The tab bar

The tab bar names the dimensions with the key that changes each, and shows the current value of each in bold: `Tab` for the side, `claims` or `keys`; `r` for the relation; `o` for its direction; and `v` for the rendering. On the claims side, the relations are `derivation`, `conclusion`, `premise`, and `key`; on the keys side, the relation is `key`. The relation `key` pairs each claim with each key that has an `accept` or a `reject` on the claim. A relation whose query fails is left out of the bar.

### The list

The list's first line is the rendering's caption, which states what the rendering draws, such as "under each, its premise; ↑ marks a row drawn above". Each row has a label, `px-N` for a claim or the first 8 hex digits of a key, then a short form of the member, then two words:

| Member | Short form | Work word | Truth word |
|---|---|---|---|
| A claim with a statement | The statement's first line | `aside`, `work-left`, `goals`, or `needed` | `contradiction`, `contested`, or `accepted` |
| A claim with premises | `p1 ∧ p2 → conclusion` | As above | As above |
| A NOT | `p1 ∧ p2 → ⊥` | As above | As above |
| A key | `N accepts N rejects` | `yours` or `assigned` | `trusted` when the named view trusts it |

A claim's work word is the first of four sets that contains the claim: `aside`, the claims that the named view sets aside; `work-left`, the needed claims on which an assigned machine still has to run; `goals`, the named view's goals; and `needed`, the claims that the goals need. A key's work word is `yours` for the key that `--key` names, and `assigned` for the key of an assigned machine of the named view.

Each claim's label is drawn in the color of its truth word: green for accepted, yellow for contested, and red for contradiction. A claim that is not accepted has no truth word. A member that you focus with `Space` is bold, with `▌` in the gutter. The list's last line is the query, such as `*`. When the query finds no member, the list shows ` nothing`, and when the query fails, the list shows its error in red.

### The detail pane

The right pane shows the member under the cursor, from top to bottom:

1. Its label and its two words.
2. Its statement, or for a claim with premises, `p1 ∧ p2 → conclusion` in full.
3. Its id.
4. Its relations: `premise`, `premise of`, `conclusion`, `conclusion of`, `key`, and `key of`. A row of `key` ends with `accept`, `reject`, or both.
5. Each `sign` on it: the key, `proved` in green or `not proved` in red, and `counts` when the named view trusts the key and the `sign` is within the key's limit, where the named view sets one.
6. For an accepted claim, `accepted by`, `longest chain`, `contested`, and `depends on`; for a key, its accepts and rejects.
7. Its `history`: each action that names it.

Press `l` or `→` to move the cursor into the right pane, `j` and `k` to move it by row, and `h`, `←`, or `Esc` to move it back to the list. The pane's left border is thick while the cursor is in the pane.

### The status line

The status line's left part reads `, . named view default  [ ] live <last action>`, which names the keys that change the named view and the time. At an earlier action of the log, it reads `at <action> of <last>, read-only` with that action's change. The middle shows the last message, in red when it is an error. The right part shows the cursor's place, such as `4 of 12`, and `? keys`.

## What the list shows

### Sides, relations, and renderings

Press `Tab` to switch between the claims and the keys; each side keeps its own cursor and query. Press `r` and `R` to step through the side's relations, and `o` to turn the relation: `premise` draws each claim's premises, and `premise of` draws the claims that each claim is a premise of. Press `v` and `V` to step through the eight renderings:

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

In `outline`, `←` marks a row that concludes the row above it, `→` a row that the row above concludes, and `∧` two premises of one claim. In `matrix`, a cell of a claim and a key shows `accept`, `reject`, or both, and the status line describes the cell under the cursor. In a `matrix`, a `columns`, or a `layered` rendering, `h` and `l` move the cursor across. Press `z` to draw the rendering across the whole width.

### The query

The list is a query in [SPEC's grammar](../SPEC.md#grammar), and it starts as `*` on the claims side and `keys` on the keys side.

- Press `:` to edit the query, which the prompt shows filled in. Type a query and press `Enter`. If the query fails, the prompt stays open with the error.
- Press `/` to search the statements, as `(match "text")`. An empty search removes the search.
- Press `n` to narrow the list to a named set, such as `accepted`, `aside`, `contested`, `contradiction`, `focus`, `goals`, `needed`, or `work-left`, or to any set that you type. The prompt lists the named sets of the side, and a prefix that matches one set is enough. Narrowing by a set again removes it, and an empty answer removes every narrowing. On the keys side, the named sets are `focus`, `trusted`, and `keys`.
- Press `Space` to add the member under the cursor to the set `focus`, or to remove it.

### In and out

Press `Enter` to list the member under the cursor and every member that it reaches by the relation, again and again: with `premise`, the claim and all the claims under it. Press `Shift-Enter` to list the member and every member that reaches it. Press `Esc` to return to the list before, one step at a time.

### Named views and time

Press `,` or `.` to switch to the previous or the next named view, and the interface reads the list again with that view's trust, claims set aside, and goals. [How Praxis reads a store](06-reading.md#two-agents-one-log) explains named views.

Press `[` to read the store as it was one action earlier, and `]` to read it one action later, up to the last action, where the status line shows `live`. At an earlier action, the interface writes nothing, and a key that would write shows "time mode is read-only; ] steps toward live".

## Writing from the interface

The interface signs each claim that it writes and each `sign` of your judgement with the private key that `--key` names, and asks for no confirmation. The keys `X`, `U`, `I`, `O`, `T`, and `P` change the named view's file in `.praxis/views/`, in the store's folder, and write nothing to the store's log. The keys `X`, `U`, `I`, and `O` act on the focused claims, or on the claim under the cursor when no claim is focused.

| Key | What the interface writes or does |
|---|---|
| `C` | Writes a claim with the statement that you type, on its own. |
| `X` | Sets the claims aside in the named view. |
| `U` | Restores the claims that the named view sets aside. |
| `I` | Adds the claims to the named view's goals. |
| `O` | Removes the claims from the named view's goals. |
| `A` | Runs `praxis sign <claim> 0` on the claim under the cursor, with the key that `--key` names: it signs exit 0 on the claim with your key, your own judgement that the claim is true. |
| `W` | Runs `praxis work` on the claims on screen, in the named view: each assigned machine runs on each of those claims that its query selects and on which its key has no `sign`, and each exit is signed with the machine's key. The trace appears under the right pane. |
| `T` | On the keys side, adds the key under the cursor to the named view's trust, or removes it. |
| `P` | Adds a key that you type, as its 64 hexadecimal digits, to the named view's trust. |

[Doing the work](07-working.md) explains `praxis work`, the goals, and the assigned machines, and [Corrections](08-revisions.md) explains a correction: a new claim, and the old claim set aside.

## Every key

Press `?` to show the same keys in the same groups on the screen. In a prompt, type to add to the text, press `Backspace` to delete a character, `Ctrl-U` to clear the text, `Enter` to submit, and `Esc` or `Ctrl-C` to cancel. While a machine asks you, the interface takes only `y`, `n`, and `Esc`.

| Group | Key | What it does |
|---|---|---|
| move | `j` `↓` | next claim, row, or key |
| move | `k` `↑` | previous claim, row, or key |
| move | `h` `←` | left in a rendering; out of the detail |
| move | `l` `→` | right there, else into the detail pane |
| move | `g` `Home` | first claim, row, or key |
| move | `G` `End` | last claim, row, or key |
| go | `Shift-Enter` | in by the other direction: what reaches it |
| go | `Enter` | in: it and what it reaches |
| go | `Esc` | out: of the pane, the last in |
| dimensions | `Tab` | the other side, as it was left |
| dimensions | `r` | next relation |
| dimensions | `R` | previous relation |
| dimensions | `o` | turn the relation: R, or R of |
| dimensions | `v` | next rendering |
| dimensions | `V` | previous rendering |
| dimensions | `n` | narrow to a named set or widen; empty clears |
| dimensions | `,` | previous named view: other trusted keys |
| dimensions | `.` | next named view: other trusted keys |
| dimensions | `[` | time: one action earlier |
| dimensions | `]` | time: one action later, up to live |
| query | `:` | type a query |
| query | `/` | search: (match "text"); empty clears |
| focus | `Space` | focus or unfocus the claim or key |
| write | `C` | new claim, on its own |
| write | `X` | set the focused claims, else this one, aside |
| write | `U` | restore the focused claims, else this one |
| write | `I` | add the focused claims, else this one, to the goals |
| write | `O` | remove the focused claims, else this one, from the goals |
| write | `A` | sign exit 0 on the claim yourself: praxis sign <claim> 0 |
| write | `W` | work: run the assigned machines on the claims on screen |
| write | `T` | trust the key in the named view, or distrust it |
| write | `P` | trust a key, by its 64 hexadecimal digits |
| screen | `z` | the rendering across the whole width, or beside the detail |
| screen | `?` | the keys, or the screen without them |
| screen | `q` | quit |
| screen | `Ctrl-C` | quit |
