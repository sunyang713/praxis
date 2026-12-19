# The web interface

`praxis wui` shows a store in a web browser. It is one application: the core's functions, compiled to WebAssembly, compute every view in the browser from the store's log and the view's file, so the static site, a store served on this computer, and a store that a server hosts run the same files. [SPEC's interfaces](../SPEC.md#interfaces) state the rule that it follows: "Every interface uses the functions of the core". This page states what a deployment supplies, the state that an address holds, the controls, the scene that the application draws, and the contract by which a store's own view is written.

## What a deployment supplies

A deployment supplies the application's files and, for each store, the log and the view's file. `praxis wui` serves them, and `praxis wui --site DIR` writes the same files to DIR, all at its top level, and nothing else.

| File | Content |
|---|---|
| `index.html`, `praxis_islands.js`, `praxis_islands_bg.wasm` | The application: one page with its sheets, and the WebAssembly module with its loader |
| `stores` | The name of each store, one to a line. A store's name is its folder's name |
| `NAME.log` | The store's claims and actions, as one stream of bytes |
| `NAME.view` | The view's file: the lines `machine <hash> [<name>]`, `key <id> [<name>]`, `aside <id>`, `goal <id>`, and `order <hash>`, where a name is the reader's noun phrase for a machine or a key, as [SPEC's named views](../SPEC.md#named-views) states |
| `events?store=NAME&after=N` | Served, and in no site: the bytes that the log's stream gains after its first N bytes, as server-sent events |

The application verifies no signature. The store that served the log checked each signature when it took the action in, as [SPEC's keys and signatures](../SPEC.md#keys-and-signatures) require, and the application reads the log as that store's.

### The log's stream

The stream is a sequence of records, in the form of the records of [SPEC's context](../SPEC.md#input):

```text
stream = { record }
record = head " " length "\n" bytes
head   = "claim" | "action"
```

`length` is the count of the bytes, in decimal. A `claim` record holds a claim's encoding and an `action` record holds an action's encoding, both as [SPEC](../SPEC.md#encoding) defines them, so a reader computes each id as the SHA-256 of a record's bytes. The claims are in the order of their numbers, so the n-th `claim` record is px-n. The actions are in the order in which the store took them in, and a claim's record precedes the action that adds it. The stream only grows at its end, so a count of bytes names a place in it: an event of the served stream is the line `data: <offset> <hex>`, the bytes that begin at that offset, in hexadecimal.

## The address

The whole state of the page is the query of its address, and no path names a state. A copied address draws the same page.

| Part | Value | Without it |
|---|---|---|
| `store` | A store's name | The first store |
| `view` | The name of a view of the store's own | The first view that applies to the store |
| `at` | A position: the count of the actions read | The end of the log, which the page follows as the log grows |
| `order` | `derivation`: the actions in the order of `(sort (topo (union (converse premise) conclusion)) *)`, each premise before the claims that rest on it | The log's order |
| `add`, `drop` | Machines and keys to trust and to stop trusting, as `machine:<hash>` and `key:<id>` | The trust of the view's file |
| `aside`, `restore` | Claims to set aside and to restore | The claims that the view's file sets aside |
| `goal`, `ungoal` | Goals to add and to remove | The goals of the view's file |
| `focus` | The claim in focus | No claim in focus |
| `q` | A query, or text to match | No query |
| `hood` | `1`: the hood is lifted | The store's own view, where one applies |

A change of the trust, of the claims set aside, or of the goals in the address is a what-if: it writes no file and changes no named view. Dragging along the timeline, play, and the arrow keys replace the address, and every other change adds an entry to the browser's history.

## The controls

Every control is in every scene, for every store and every view, and each changes one part of the address.

- **The store** is a dropdown, the page's one.
- **The search box** takes a query of [SPEC's grammar](../SPEC.md#grammar), the name of a set, or text, which it reads as `(match "text")`. The answer is listed under the box, and the timeline marks each position at which the answer is not empty. A query names the core's relations, the sets `goals`, `accepted`, `contested`, `contradiction`, `needed`, `work-left`, and `aside`, and the relations of [the logic kit](36-logic-kit.md).
- **The trust** is a row of toggles, one for each machine and each key that the log or the view's file names. Each toggle names its machine or key by the name that the view's file gives it, and by what it did in this store, such as "the z3 solver, 48 claims" or "the player, 214 actions": the count of the claims that a machine proved, as "12 of 16 claims" where it did not prove each claim that it ran on, or the count of the actions that a key signed. A machine or a key that the view's file does not name is "an unnamed machine" or "an unnamed key". The toggle's text holds no part of a hash, and under the hood its title holds the whole hash. Whether a toggle's member is a machine or a key is typed data of the log and the view's file: a `sign` names a machine, every action names a key, and each line of the view's file names one or the other.
- **The claims set aside** and **the goals** are two rows, each claim by its text, as the pane words it, and the toggle that restores or removes it; under the hood, each claim by its number and its reading. With a claim in focus, each row offers to add that claim.
- **The focus** is a click on anything that shows a claim. The pane at the right says, in the store's words, why the claim in focus is accepted or is not. It shows, in order: the claim's text, and for a claim with premises, each premise and the conclusion; its state in one sentence; if it is accepted, why: each machine that proved it with the key that signed, as "proved by the z3 solver, signed by the player", or the premises that it follows from, each with its text and its state, and the machine and the key of the step; if it is not accepted, why not: the premises that are not accepted, that no trusted machine has proved it, or the claims that it cannot be true together with; what rests on it, the count and the first five of the claims that would stop being accepted if it were set aside, which the probe computes; the action at which it became accepted, which moves the position there when pressed; and the claims that follow from it, one level up. Each claim in the pane moves the focus to it when pressed, so the pane traces a proof one level at a time, down by the premises and back up by what follows. The pane is computed from the core's view, provenance, and probe alone. It shows no hash and no number of a claim, and names no part of the core such as provenance or an exit code; under the hood it also shows the claim's number, its id, its encoding, and each `sign` on it with its machine's hash, its key's id, and its exit. The pane is the shell's, and a view that draws no focus of its own has it.
- **The timeline** is across the bottom, with one tick for each action: a square for a `claim`, a disc for a `sign` of exit 0, and a cross for a `sign` of exit 1. Pressing on it and moving the pointer redraws the page at each position, before the pointer is released. Beside it are a step back, play, a step forward, and the choice of the order, and the keys ← and → step. The line above the ticks states the action at the position in the store's words, such as "the z3 solver proved, signed by the player: …" or "the player wrote: …", and each tick's title states its action the same way; under the hood, each begins with the number of the action's claim.
- **The hood** is a toggle beside the store.

A toggle of the trust, of a claim set aside, or of a goal shows what it would do before it is pressed: with the pointer over it, the page states, on a line of its own under the rows, the count of the claims that the change would stop accepting, put in a contradiction, or accept.

The rows of the trust, of the claims set aside, and of the goals, and the line of a probe under them, are one line each, and each keeps its place whether it is empty or full. A row whose toggles are wider than the window shrinks them and then scrolls along its line. No control that appears, no toggle whose state changes, and no line of a probe that appears or clears changes the box of the surface under the rows.

## The scene

The application is a pure function and a renderer. The function, `scene` of `scene/src/shell.rs`, takes the state, the log, and the view's file and returns a scene, and `acted` returns the state that an event leads to. The renderer, `islands/src/lib.rs`, draws a scene and reports events, and holds no view's logic: the hood's opening camera is `opening` of `scene/src/hood.rs`, a function of the scene and the size of the stage. `praxis wui --scene ADDRESS` prints the scene that the function returns, and with `--room WIDTHxHEIGHT` also the camera at which the hood opens on a stage of that many CSS pixels, so every test of the interface reads the built program and none needs a browser.

A scene is data: its address, its title, its marks, and a tree of items.

| Field of an item | Meaning |
|---|---|
| `tag` | The element: `div`, `button`, `select`, `input`, `svg`, `line`, and the like |
| `key` | What the item shows: a claim's id, a machine's hash, a key's id, an action's id, or a name of the item's own |
| `class` | Its classes, which a sheet styles |
| `text`, `title` | Its text, where it has no children, and its tooltip |
| `to` | The address that the state becomes when the item is pressed |
| `probe` | The change that the item would make, which the renderer shows before the item is pressed |
| `place` | A box in points in its parent: x, y, width, and height. For a `line`, its two ends |
| `children` | Its items |

The renderer keeps an element for each item by its tag and its key, so an item that stays between two scenes keeps its element, and a change of its class or its place is a transition of that element.

### The marks of a change

On every change of state, of the position, the trust, the claims set aside, or the log itself, the function computes the view before and the view after and takes the core's `diff` in both directions. Each key gets at most one mark, and the renderer sets it on every element that shows the key, whichever view drew it, so no view writes a transition of its own.

| Mark | The key |
|---|---|
| `entered-contradiction` | Is a premise of a contradiction after, and of none before |
| `stopped-accepted` | Was accepted before, and is not after |
| `became-accepted` | Is accepted after, and was not before |
| `left-contradiction` | Was a premise of a contradiction before, and is of none after |
| `became-contested` | Is contested after, and was not before |
| `entered`, `left` | Is in the log at one of the two positions and not at the other |

Where two marks hold of one key, the key has the one higher in the table. The marks are data in the scene, with a clock of 300 milliseconds, so a view that paints its own drawing reads them as it reads its items. The sheet draws each mark as a ring that appears once outside each element that shows the key and fades out, and under `prefers-reduced-motion` the ring still fades, moving nothing, while every other change is instant; [Colour and motion](37-colour-and-motion.md#the-applications-palette) states each ring and each duration.

### The probe

`probe` returns the marks that a change would cause and leaves the state as it is. A change is the text of an event, such as `trust <hash>`, of a machine's hash or a key's id, `aside px-3`, or `goal px-3`. The function keeps the marks of each pair of views that it has compared, so a view may probe many candidates. `praxis wui --scene ADDRESS --probe CHANGE` prints a probe's marks.

## The contract of a view

A view is one module of the crate `scene`: one source file in `scene/src/views/`, one sheet beside it, and one line in the list `LIST` of `scene/src/views.rs`. It shares no drawing code with another view, and it is free in what it draws: elements, SVG, placed boxes, and motion by the marks.

```rust
pub struct Surface {
    pub name: &'static str,
    pub sheet: &'static str,
    pub applies: fn(&Relations) -> Applies,
    pub draw: fn(&Context<'_>) -> Result<Item, String>,
}

pub struct Context<'a> {
    pub state: &'a State,
    pub read: &'a Read,
    pub end: &'a Read,
    pub whole: &'a View,
    pub depths: &'a BTreeMap<String, usize>,
    pub marks: &'a Marks,
    pub query: &'a dyn Fn(&str) -> Result<Vec<String>, String>,
    pub probe: &'a dyn Fn(&str) -> Result<Rc<Marks>, String>,
    pub to: &'a dyn Fn(&str) -> String,
    pub id: &'a dyn Fn(&str) -> String,
    pub label: &'a dyn Fn(&str) -> String,
    pub reading: &'a dyn Fn(&str) -> String,
    pub named: &'a dyn Fn(Kind, &str) -> String,
}
```

| Part | Meaning |
|---|---|
| `name` | The view's name, which `view` names in the address |
| `sheet` | The view's sheet. It arranges the classes of the view's own items and draws each colour with a token of `src/wui/tokens.css`: the neutrals for the normal states, `--no` for a contradiction alone, `--mixed` and `--tint` for a contested claim, and `--focus` for the focus, as [Colour and motion](37-colour-and-motion.md#the-applications-palette) assigns them |
| `applies` | A predicate over the store's named relations at the end of its log, so the view is offered only where the store has what it draws |
| `draw` | The view's part of the scene, as one item |
| `state` | The state of the address |
| `read` | The view at the position: the core's view with its sets and the kit's relations, and the accepted claims. `read.states(id)` names a claim's states |
| `end` | The view at the end of the log, for what must not move as the position changes |
| `whole` | Every claim and every action of the log, with nothing trusted |
| `depths` | Each claim's depth in the Horn graph |
| `marks` | The marks of the change that led to this scene |
| `query`, `probe` | The query function at the position, and the probe |
| `to` | The address after an event, for an item's `to`. The events are `focus px-3`, `aside px-3`, `goal px-3`, `trust <hash>`, of a machine's hash or a key's id, whose kind the log and the view's file give, `at 24`, `step -1`, `order`, `hood`, `view NAME`, `store NAME`, and `q TEXT` |
| `id`, `label`, `reading` | A claim's id from its number, its number from its id, and its line of English |
| `named` | The name that the view's file gives a machine, `Kind::Machine`, or a key, `Kind::Key`, or "an unnamed machine" or "an unnamed key" |

A view obeys five rules.

- It states a claim's state by the shape of a mark, and never by colour alone.
- It shows no number of a claim and no hash without the claim's reading beside it, at the least as the item's title.
- It keeps its rows and its places in an order that the whole log sets, so nothing jumps as the position changes.
- It gives every item that shows a claim the claim's id as its key and the event `focus` as its `to`.
- It uses no emoji, no radio button, and no bar of links, and it is usable in a window 1,000 points wide.

A view's colour and motion follow [Colour and motion for claim-store interfaces](37-colour-and-motion.md). The program `colour` computes the figures of each token that a view's sheet draws with and fails when one misses its rule, and that page's last section lists where the application differs from the rules today.

## The hood

Every store has the hood, and a store with no view of its own opens on it. The hood is the Horn graph in SPEC's words. Each claim has a place that its depth and the log's order set: a statement is a box, a claim with a conclusion is a rounded box, and a NOT is a box with a double line, with a line from each premise to its claim and a dashed line from a claim to its conclusion. A claim's mark and its outline state whether it is accepted, derived, not accepted, contested, set aside, or in a contradiction. Each `sign` on a claim is under the claim's reading, with its machine's name and the first 8 digits of its hash, its key's name and the first 8 digits of its id, and a mark of its exit, and a `sign` that does not count is struck through. With a claim in focus, a ring in `--focus` surrounds its box; the claims and the lines of its provenance, and its precedents and dependents one level away, keep their colours, and the rest are dimmed to `--faint`, so each click traces one level. The stage pans by dragging and zooms by the wheel with the control key.

The hood opens at a camera that draws no text of a claim's box under 11 CSS pixels. The sheet of the crate `scene` sets every text of a box at 14 CSS pixels, from the constant that the camera reads, so the hood opens at a scale of 11/14 or more. A graph that fits its stage at that scale or larger, with a margin of 40 CSS pixels, is fitted to the stage and centred, up to scale 1. A graph that does not fit opens at scale 11/14, centred on the claim in focus, or, with no claim in focus, on the claim of the action at the current position, which a bar under its box marks. The person pans and zooms from there, and a double-click on the stage returns to the opening camera. The camera holds the point of the graph at the stage's top-left corner, so a pane that opens at the stage's right, or a window that changes size, moves nothing that the stage draws.

Lifting the hood changes `hood` alone: the position, the focus, the trust, and the claims set aside are the same on both surfaces.

## The grid

[The Sudoku](28-sudoku.md) has the one view of a store's own, `grid`, which applies where the logic kit's relations `cell`, `cell-1`, and `cell-2` have members. It is small and plain, the proof of the contract. Later changes replace it and give each other example store a view, and until then those stores open on the hood.

Each digit is drawn with tokens whose figures [Colour and motion](37-colour-and-motion.md#the-applications-palette) records. A digit that is not accepted is an outline in `--ink`; a digit set aside is struck through, its outline and strike in `--muted`; a contested digit is half filled with `--tint` inside a dashed box in `--mixed`; and a digit in a contradiction is in `--no` inside a solid box in `--no`.

## A served store

`praxis wui` watches each store that it serves. When the store gains an action, the application reads the new records from the stream of events and draws the change by its marks. At the end of the log the position follows the log. At an earlier position the view stays, and the timeline gains the new ticks.

`praxis wui` answers a request to 127.0.0.1 or localhost alone, and a connection that is its standard input, as `tcpserver` gives a server.

## Speed

`praxis wui --measure` draws each store's scene at every position, in the log's order, in the order of derivation, and on the hood with a claim in focus, and prints the longest time. The function keeps each view that it has computed, by its position, its trust, and its claims set aside, and it computes the order of derivation once for a log. Measured on the build of this page's change, the WebAssembly module was 667 kB. Measured with `praxis wui --measure --store sudoku --view sudoku/view` on the Sudoku that the strategy solves, of 214 actions, the store's world took 2.7 milliseconds to build, the order of derivation took 11 milliseconds once, and the 642 scenes took 1.2 milliseconds on the mean. The longest scene, 43 milliseconds, was the hood at the end of the log with px-131 in focus: the claim that concludes the goal from the 81 cells, whose provenance holds every claim of the solve.

## The tests

The tests of `machines-tests/tests/wui.rs` read the built program through `praxis wui --scene` and the served files, and run the program `colour` on the sheets.

| Test | Asserts |
|---|---|
| `the_scene_of_each_example_store_draws_at_three_positions_in_both_orders` | The scene of each example store at the first, a middle, and the last position, in both orders, with every control |
| `a_view_is_offered_only_where_it_applies_and_the_hood_is_under_every_store` | The grid for the Sudoku alone, the hood under it with the same position and focus, and a query's answer with its marks on the timeline |
| `the_marks_of_a_change_of_position_are_the_diff_of_the_core` | The marks between two positions, against the lines of `praxis diff` |
| `a_probe_is_the_marks_of_the_change_made` | Each probe, against the marks of the scene that its control leads to |
| `an_address_round_trips_through_the_scene` | An address, whatever the order of its parts |
| `the_site_folder_holds_the_application_and_one_log_and_one_view_file_for_each_store` | The files of a written site, and the records of a log |
| `an_action_appended_to_a_served_store_reaches_the_stream` | The served files, and the event of an action added |
| `the_logic_kit_relates_each_smt_lib_statement_by_the_rules_of_its_page` | The relations of the logic kit, through queries |
| `the_hood_opens_at_a_scale_that_draws_a_node_s_text_at_11_pixels_or_more` | The size of a box's text in the served sheet, and the opening camera on a stage of 1,000 by 580: the drone's graph fitted and centred, and the Sudoku's at scale 11/14, centred on the claim in focus, or on the claim of the action at the position |
| `the_rows_above_the_surface_hold_one_line_each_and_keep_a_place_for_the_readout` | The four rows in each scene, the line of a probe empty for the renderer, and the rules of the served sheet that give each row one line of a fixed height |
| `each_toggle_of_the_trust_names_its_machine_or_key_and_what_it_did_and_no_hash` | Each toggle of the drone's trust, against the names of the drone's text, the sign actions of its hood, and the count of its actions, with no hash in a toggle's text and, under the hood, the whole hash in its title |
| `a_view_file_with_names_reads_as_the_same_view_as_without_them` | For each example store, the view file names each machine and each key, and `praxis query` and the hood's states read the same with the names cut from the file |
| `the_focus_pane_of_a_derived_claim_says_why_by_the_text_of_its_premises` | The pane of a deduced cell of the Sudoku lists the premises of its step by their text, with the machine and the key of the step by name, and the pane of a printed cell names the machine that proved it and the key that signed |
| `no_text_of_a_scene_outside_the_hood_shows_a_hash` | Each example store at its end, at its first action, with a claim in focus, and with a claim in focus under the hood: no text outside the hood shows 8 or 64 hexadecimal digits; a scene outside the hood shows no number of a claim in any text or title, and no hash in any title; under the hood each claim of the rows set aside and of the goals keeps its number; and the pane outside the hood shows no number of a claim and no exit |
| `the_sheets_meet_the_figures_of_their_rules_and_docs_37_records_them` | The program `colour` on `src/wui/tokens.css` and every sheet of the application, and the tables of [Colour and motion](37-colour-and-motion.md#the-applications-palette) against its output |
| `an_entrance_is_eased_out_and_longer_than_an_exit_and_reduced_motion_stops_each_transition` | The durations and easings of the served sheet's entrance and exit, and its rule for `prefers-reduced-motion` |

No test draws a page in a browser. A person reads the layout, the size of the stage that a window gives, the motion, the dragging of the timeline, the panning of the hood, and the arrival of an action in an open page.
