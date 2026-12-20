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
- **The trust** is a row of toggles, one for each machine and each key that the log or the view's file names. Each toggle names its machine or key by the whole name that the view's file gives it, and after the name, in `--muted`, by what it did in this store, such as "the z3 solver 48 claims" or "the player 214 actions": the count of the claims that a machine proved, as "12 of 16 claims" where it did not prove each claim that it ran on, or the count of the actions that a key signed. A machine or a key that the view's file does not name is "an unnamed machine" or "an unnamed key". The machines come first and then the keys, and a machine's toggle has square corners where a key's has round ends. The toggle's text holds no part of a hash; its title holds the name, the count, and what the member did, and under the hood the whole hash. Whether a toggle's member is a machine or a key is typed data of the log and the view's file: a `sign` names a machine, every action names a key, and each line of the view's file names one or the other.
- **The claims set aside** and **the goals** are two rows, each claim by its text, as the pane words it, and the toggle that restores or removes it; under the hood, each claim by its number and its reading. With a claim in focus, each row offers to add that claim.
- **The focus** is a click on anything that shows a claim. The pane at the right says, in the store's words, why the claim in focus is accepted or is not. It shows, in order: the claim's text, and for a claim with premises, each premise and the conclusion; its state in one sentence; if it is accepted, why: each machine that proved it with the key that signed, as "proved by the z3 solver, signed by the player", or the premises that it follows from, each with its text and its state, and the machine and the key of the step; if it is not accepted, why not: the premises that are not accepted, that no trusted machine has proved it, or the claims that it cannot be true together with; what rests on it, the count and the first five of the claims that would stop being accepted if it were set aside, which the probe computes; the action at which it became accepted, which moves the position there when pressed; and the claims that follow from it, one level up. Each claim in the pane moves the focus to it when pressed, so the pane traces a proof one level at a time, down by the premises and back up by what follows. The pane is computed from the core's view, provenance, and probe alone. It shows no hash and no number of a claim, and names no part of the core such as provenance or an exit code; under the hood it also shows the claim's number, its id, its encoding, and each `sign` on it with its machine's hash, its key's id, and its exit. The pane is the shell's, and a view that draws no focus of its own has it.
- **The timeline** is across the bottom, with one tick for each action: a square for a `claim`, a disc for a `sign` of exit 0, and a cross for a `sign` of exit 1. Pressing on it and moving the pointer redraws the page at each position, before the pointer is released. Beside it are a step back, play, a step forward, and the choice of the order, and the keys ← and → step. The line above the ticks states the action at the position in the store's words, such as "the z3 solver proved, signed by the player: …" or "the player wrote: …", and each tick's title states its action the same way; under the hood, each begins with the number of the action's claim.
- **The hood** is a toggle beside the store.

A toggle of the trust, of a claim set aside, or of a goal shows what it would do before it is pressed: with the pointer over it, the page states, on a line of its own under the rows, the count of the claims that the change would stop accepting, put in a contradiction, or accept.

The rows of the trust, of the claims set aside, and of the goals wrap onto as many lines as their toggles need, and the surface starts under the rows, whatever their height. Each toggle is as wide as its text. A toggle of the trust that is wider than its row first drops its count, which its title keeps, and then cuts its name, never short of 28 characters; a toggle of a claim set aside or of a goal wraps the claim's text onto more lines. The line of a probe under the rows is one line, which keeps its place whether it is empty or full. A toggle of the trust that is pressed changes its glyph and keeps its width, so the rows keep their height; a toggle that enters or leaves the row of the claims set aside or of the goals, such as the offer of the claim in focus, can add or remove a line of that row and moves the surface by that line.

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

## The views

The list `LIST` of `scene/src/views.rs` holds each view of a store's own.

| View | Offered where | What it draws |
|---|---|---|
| `deduction` | The logic kit's relations `cell`, `cell-1`, and `cell-2` have members, as in [the Sudoku and its second puzzle](28-sudoku.md) | The puzzle's board, on which the cell in focus, or the cell of the action at the position, opens on the premises that force it |
| `approach` | The logic kit's relation `done-1` has members, as in [the tracker and its second project](30-four-stores.md#the-tracker) | Where the work stands: each piece of work in one place, its state, under the goal that needs it, by its distance from done, with what waits for a person at the top |
| `dispatch` | The logic kit's relations `east-1`, `north-1`, `at-2`, and `range-2` have members, as in [the fleet and the second fleet](38-dispatch.md) | A map of the area from the store's own coordinates, on which each vehicle moves with the log, each range is a ring, each assignment a route, each conflict a red ring where it happens, and the claim in focus rings the premises of its derivation |
| `river` | The logic kit's relations `earned`, `earned-1`, `earned-2`, `spent`, `spent-1`, `spent-2`, `cash`, and `cash-1` have members, as in [the spreadsheet and its second budget](39-spreadsheet.md) | The budget as cash that flows through its months, each cell a box as tall as its amount, on which the cell in focus shows the cells that its value rests on and their shares |
| `elimination` | The logic kit's relations `cause`, `cause-1`, `entails-1`, `entails-2`, and `observed-1` have members, as in [the two investigations of competing hypotheses](40-hypotheses.md) | A clock face on whose rim the evidence arrives, from which each refutation cuts the hypothesis that it refutes, and at whose centre the one hypothesis that alone stands is concluded |
| `terrain` | The logic kit's relation `declares` relates a statement to the sort `Case` and a statement to `actual`, as in [the schools and its second text](32-schools.md) | The debate as a map of its schools: each statement placed by the schools whose ground holds it, that ground lit as each school is trusted, a fault line where a machine proved that two accepted positions cannot both be true, and the argument of the claim in focus drawn from its premises, broken where a premise is not accepted |
| `airframe` | The logic kit's relations `frame`, `arms`, `arm-length`, `diameter`, `full-thrust`, and `all-up-mass` have members, as in [the drone and the second drone](34-drone.md) | The drone from above, to scale from the parts chosen, with each part where it sits in its state, an hour's dial of its flight times against the brief, four columns of lift, current, voltage, and price against their limits, a red line through the parts that cannot all be true, and the claim in focus explained from its step |

Every other example store opens on the hood until a view of its own is written.

### The deduction

The deduction, `scene/src/views/deduction.rs` with its sheet `deduction.css`, draws a store whose statements name cells as the board of a puzzle that is solved by logic. It recognises the store by the logic kit's relations alone, reads the text of no claim, and holds no state: each mark is a function of the core's view at the position and at the end of the log, the core's provenance and probe, the order of the log, and the depths of the Horn graph. It solves nothing: every digit that it draws in a cell is a statement of the store.

- **The board.** A square for each pair of a row and a column that `cell-1` and `cell-2` name in the whole log, in the order of their values, so no cell moves as the position changes. Where the board has n by n cells and n is the square of a whole number k, the cells fall in boxes of k by k.
- **The digits.** Each statement of a cell is a button with the digit that `cell` gives it, keyed by its claim. A digit accepted on a `sign` is bold, a derived digit is of regular weight, a digit not yet accepted is hollow, a digit set aside is hollow and struck, a contested digit is half filled with `--tint` inside a dashed box in `--mixed`, and a digit in a contradiction is in `--no` inside a box in `--no`. A statement that the log does not hold at the position keeps its place hidden, so a deduced cell appears hollow at its own `claim`.
- **Depth.** A derived digit has a bar at its cell's left, as tall as the digit's depth in the Horn graph over the depth of the deepest cell, so the board reads as a map of how far each cell lies from the cells that a machine proved.
- **What a cell still allows.** A cell with no statement in the log at the position shows a dot, in a keypad's place, for each digit that no accepted cell of its row, column, and box holds. The dots are the board's geometry read at the position, and they decide no cell.
- **The subject.** The claim in focus is the subject; with no claim in focus, the claim of the action at the position is, and a claim with premises stands for its conclusion. Where the subject is a cell and a claim with premises that concludes it is in the log at the position, that step opens the cell: its digit moves to its place in a keypad of the cell's digits, and each other digit is drawn small and struck, solid where a premise in the cell's row, column, or box holds that digit, and dotted where none does, so that the rule rules the digit out through the premises beyond them. Each premise is ringed, with a dashed ring beyond the cell's row, column, and box, and a line runs from each premise in them to the digit that it rules out: `--faint` and 1 px while the step does not support its conclusion, and `--ink` and 1.5 px when it does. Of several such steps, the one that the core's provenance names comes first. A line under the board says the same in words, such as "Row 1, column 3 holds 4. The rule and 7 cells force it: …".
- **The rule and the goal.** The statement with no cell that the steps of cells take as a premise is the rule, and its button is the box lines; the statement with no cell that a step concludes, or a goal of the view, is the goal, and its button is the frame around the board. Each draws the codes of its state in its lines, and each puts the focus on its claim when pressed.
- **The focus.** The cell in focus has a 2 px ring in `--focus` inside its edge; the rule in focus draws its lines in `--focus`, and the goal in focus has the ring outside its frame. With an accepted claim in focus, the probe of setting it aside gives a notched corner to each cell that would stop being accepted, and the line under the board counts them, so a printed cell in focus shows the region of the board that rests on it. A 2 px bar in `--ink` marks the cell of the action at the position.
- **Motion.** Each change of state is a transition of `--enter`, eased out, or an exit of `--leave`, eased in: a line is drawn from its premise to its digit when it enters, a digit moves into or out of its keypad, dots fade as the cells around them are accepted, and the marks of a change ring the digits that it accepts or stops accepting. Under `prefers-reduced-motion` the lines appear whole and every transition is instant.
- **Size.** The board is 52 points to a cell inside a frame of 10 points, 488 points across for nine cells, and in a window narrower than 720 pixels it is drawn at 0.8 of that size. Every digit, the rule, and the goal are buttons, so the keyboard reaches each of them.

### The approach

The approach, `scene/src/views/approach.rs` with its sheet `approach.css`, draws a store of work as where each piece of work stands and what can be done next. It recognises the store by the logic kit's relation `done-1` alone: a statement that asserts `(= (done "domain") true)` is a piece of work whose short name is `domain`, and a statement that asserts `(= (approved "privacy note") true)` is an approval, which a person gives. It reads the text of no claim, holds no state, and decides no acceptance: each mark is a function of the core's view at the position and at the end of the log, the query below, the core's provenance and probe, the log's order, and the two relations `done-1` and `approved-1`.

- **One place for each claim.** Each statement in the log at the position has one place, which is its state, in one field, and its strip or square moves to its new place when the position moves. The field holds, from the top, what waits for a person; a band for each goal, in the log's order, with the statements that the goal needs, and a band for the statements that no goal needs; and the shelf of the statements set aside. A statement belongs to the band of the first goal that needs it at the end of the log, so no statement changes band as the position changes. In a band, a statement left of the ready column waits on other work, a statement in the ready column can be worked now, and a statement past the line is done, the newest first.
- **Ready.** A statement is ready when this query answers it at the position:

  ```text
  (minus (union (minus * (union (image (converse premise) *) (image conclusion (minus * aside))))
                (image conclusion (minus (image (converse premise) *)
                  (union (image (converse premise) (minus * accepted))
                         (union aside (image (converse reject) (image reject *)))))))
         (union accepted (union aside (image (converse reject) (image reject *)))))
  ```

  It is neither accepted, set aside, nor refused by a trusted machine, and either no claim that is not set aside concludes it, or a claim that concludes it, neither set aside nor refused, has all its premises accepted. The view asks the core this query, so what it draws as ready is the query's answer.
- **What waits for a person.** At the top, in this order: each accepted NOT whose premises are all accepted, drawn as ⊥ with its premises beside it, which a person resolves by setting one aside; each contested statement, on which a person decides whom to trust; each statement that a trusted machine did not prove, or whose step it did not prove, and that is not accepted, which a person revises; and each ready approval. A strip names the act, resolve, decide on, revise, or approve, and what it acts on.
- **Distance.** A statement's distance from done is 0 when it is accepted, and 1 when no claim in the log at the position, and not set aside, concludes it. Otherwise it is the least, over those claims, of 1 for the claim when it is not accepted, plus the largest distance among its premises. A statement that waits on other work is a square in its band, the farther left the larger its distance, so the squares of a band step toward the ready column as work lands.
- **The critical path.** From each goal that is not done, a line runs to the premise with the largest distance of the step that is nearest done, and on down to a statement 1 from done, within the goal's band or into what waits for a person. Each segment is wider the more open statements lie under its upper end.
- **The distance across the log.** Beside each goal are its distance and the count of its open statements, and a bar for each of up to 36 positions spread across the log, as tall as the goal's distance there: the claims in the log at that position give the plan, and the probe of `at N` gives what is accepted there. A bar where the distance changed is a button that moves the position there, and a line marks the position.
- **What just landed.** The probes of the 24 positions before the position give the action at which each accepted statement became accepted, and the strips past the line are in that order, the newest first, each with how many actions ago it landed.
- **The three answers.** With no claim in focus, the line above the field says what is ready now, what waits for a person, and what landed lately, each by its short name.
- **The focus.** With a claim in focus, the line says why it is done, by the machine that proved it and the key that signed, or by the premises that it follows from and the machine that proved the step; or it says what stands between it and done, each open statement under it, the nearest first, with its place. The claim in focus has a ring in `--focus`, each open statement under it a dashed ring, and each claim of its provenance a solid ring, and a dashed line runs to it from each open premise of its nearest step. A step in focus explains its conclusion, and a NOT in focus says whether it is a contradiction.
- **Shape and colour.** Each place has a shape, which [Colour and motion](37-colour-and-motion.md#the-applications-palette) states. Only a contradiction is in `--no`, only a contested claim in `--mixed` and `--tint`, and only the focus in `--focus`, and every other mark is grey.
- **Motion.** A strip or a square that changes place moves there over `--enter`, eased out, a strip becomes a square and a square a strip in the same motion, and an entering one fades in. Under `prefers-reduced-motion` each change is instant.
- **Size.** The field is 560 points wide, so it fits beside the pane in a window 1,000 points wide. Every strip, every square, every goal, and every bar that moves the position is a button, so the keyboard reaches each of them.

### The dispatch

The dispatch, `scene/src/views/dispatch.rs` with its sheet `dispatch.css`, draws a store whose statements place vehicles and deliveries on a map as one operation of a fleet. It recognises the store by the logic kit's relations alone, reads the text of no claim, and holds no state: each mark is a function of the core's view at the position and at the end of the log, the core's provenance and probe, the order of the log, and the kit's relations, whose names [the fleet](38-dispatch.md#the-vocabulary) states. It computes no geometry that decides anything: whether a vehicle can reach a place, whether a delivery is covered, and whether the plan is feasible are claims that a machine proved, and the view draws them.

- **The map.** A field of at most 560 by 360 points inside a frame of 10, whose scale the places of the whole log set, so nothing moves as the position changes. Each place is a cross of two strokes at the point that its coordinates state, one stroke for each coordinate's statement, with the place's name beside it and, where it takes a delivery, the delivery's load and window as two tokens. A bar gives the scale in kilometres, and a clock above the map gives the time of the latest report at the position and the times of all the reports.
- **The vehicles.** Each vehicle is a disc at the place of its latest position report at the position, offset by a slot that its order in the whole log fixes, with a card of its name, its state, the load aboard over its capacity, its range, and the time its maintenance falls due, each a token of its own claim. When a later report enters, the disc slides to its new place over `--enter`. Its earlier reports are small dots joined in order of time by hairlines. Two reports of one vehicle at one time are two ghosts joined by a dashed line, and each ghost has a chip for each source that signed it, which states what the source did and toggles the trust of that source.
- **The ranges.** Each vehicle's latest range is a ring round the place where the vehicle was at that range's time, its radius the range, clipped by the map. A later range moves and resizes the ring over `--enter`.
- **The routes.** Each assignment is a line from the place of its vehicle at the assignment's time to the delivery's place, with a diamond at its middle that a press focuses. A derivation of a reach is a thin line from the place of its position report, faint while no trusted machine proved it, and the reach is a dot on that line near the delivery.
- **The deliveries and the plan.** A delivery's coverage is a square round its place, and the plan is the frame round the map. A NOT is a ring marked ⊥ round the place of its first premise that names one, concentric with the other NOTs of that place, and in `--no` when all its claims are accepted.
- **The rules.** The statements that assert no ground equation are the key under the map, each a word that the symbols it uses select: reach, range, capacity, window, one vehicle a job, maintenance, cover, plan, or fleet for a statement of vehicles alone.
- **The subject.** The claim in focus is the subject; with no claim in focus, the claim of the action at the position is, and a claim with premises stands for its conclusion. A line under the map says in the operation's words why the subject holds or does not: the sources that proved a report and those that did not, the other sources' reports of the same vehicle at the same time, the facts that a derivation rests on, or the claims that a NOT holds cannot all be true. Each item of a premise of the subject's derivation, the one that the core's provenance names where there are several, has a ring or an underline in `--ink`, and a premise that the map does not draw at the position, such as an earlier range, is drawn for the subject: a ring at its own place, or a token at the top of the map. With an accepted claim in focus, the probe of setting it aside gives a notched corner to each item that would stop being accepted, and the line names the deliveries that would stop being covered.
- **States.** An accepted claim's mark is filled or solid in `--ink`; a derived square or frame has a left side 4 px wide; a claim not yet accepted is dashed in `--faint` and hollow; a claim set aside is dotted in `--faint`; a contested claim is dashed in `--mixed` with its left half in `--tint`; a claim in a contradiction is in `--no`; the focus is a 2 px ring in `--focus`; and the claim of the action at the position has a 2 px bar in `--ink`. [Colour and motion](37-colour-and-motion.md#the-applications-palette) states each code.
- **Motion.** A disc that moves slides over `--enter`, eased out; a ring moves and resizes over `--enter`; a route is drawn from its vehicle to its delivery over `--enter` when it enters and when it becomes accepted; and the marks of a change ring the claims that it accepts or stops accepting. Under `prefers-reduced-motion` every transition is instant and a route appears whole.
- **Size.** The map with its frame is at most 580 points across, so it fits a window 1,000 points wide with the pane open, and in a window narrower than 720 pixels it is drawn at 0.8 of that size. Every mark of a claim is a button, so the keyboard reaches each of them.

### The river

The river, `scene/src/views/river.rs` with its sheet `river.css`, draws a budget whose statements give amounts by month as the money that flows through the budget's months. It recognises the store by the logic kit's relations alone: a statement that asserts `(= (earned sales 3) 10000)` relates to `sales` by `earned-1`, to `3` by `earned-2`, and to `10000` by `earned`, and `spent`, `cash`, `rate` and `total` give the other cells by the same rule. It reads the text of no claim, holds no state, decides no acceptance, and computes no value: every amount that it draws or states is the value that a relation gives a statement of the store, and each mark is a function of the core's view at the position and at the end of the log, the core's provenance and probe, the log's order, and the depths of the Horn graph.

- **The months.** A column 30 points wide for each month that the relations name in the whole log, from left to right, and one for the year at the right, so no box moves as the position changes. Every height is at one scale, which the tallest month of the whole log sets at 280 points.
- **Cash.** The cash at the end of each month is a box on the floor that runs from the month's right half under the next month's left half, so the boxes of cash join into a river, and the cash at the start of the first month runs in from the left. Cash below zero hangs under the floor.
- **Earned and spent.** What the budget earns in a month is a box with rounded upper corners on the month's left half, over the cash carried into the month; what it spends is a square box on the right half, stacked over the cash left at the month's end. Each box is as tall as its amount, so the two halves of a month meet at one height, and income and expense differ by shape and by side. The names of the lines are at the edges: cash and the lines earned at the left, the lines spent at the right. A line that a formula computes has its name as a button marked ƒ, which puts the focus on the formula.
- **The rate and the year.** A rate is a bar under the floor, 1.5 points to the percent. The year's column stacks the totals at the scale of an average month: the cash at the start and the totals earned on the left, the totals spent and the cash at the end on the right.
- **States.** A box's edge states its claim's state, as [Colour and motion](37-colour-and-motion.md#the-applications-palette) states. A statement that the log does not hold at the position keeps its place hidden.
- **One choice of values.** Where a cell has several values, as March's sales under the owner's and the bookkeeper's figures, the river is drawn on one choice of values, each of which rests on the same figures as the others. The choice prefers the figures under the claim in focus, then accepted values, then the earliest in the log. Each other value of a cell is an outline inside the chosen box, so a contested figure forks the river, and a click on an outline puts the focus on it and redraws the river on its figures.
- **Checks.** A check over cash alone is the floor, a line along zero under every month; a check over rates alone is a line over the rates; and a check that reads a total is the lid over the year's stacks. A NOT is the glyph ⊥ under the floor at the cell that it names, bold and in `--no` when it is a contradiction.
- **The subject.** The claim in focus is the subject; with no claim in focus, the claim of the action at the position is, and a claim with premises stands for its conclusion. Where a step in the log at the position concludes the subject, a ring marks each premise of the step, the name of its formula is bold, and a line runs from each premise cell to the subject: `--faint` and 1 px while the step does not support its conclusion, and `--ink` and 1.5 px when it does. Of several such steps, the one whose premises are in the drawn choice comes first, then the one that supports its conclusion, then the earliest.
- **Shares.** Under the river, the amounts of the step's premises are laid out as lengths at one scale. For a month's cash, the row "in" holds the cash carried in and what was earned, the row "out" holds what was spent, and the row "left" holds the cash; for another cell, the row "from" holds its inputs and the row "is" its value. A rate is a percentage and has no length.
- **Why.** A line under the river says why the subject has its value: for a figure, the machine that proved it and the key that signed; for a computed cell, its inputs by their values, the formula, and the machine that proved and the key that signed the step; for a check, how many cells it follows from, or the cells that it cannot hold with. It adds the contested figure that the subject rests on, the claims that it cannot hold together with, and, with an accepted claim in focus, how many cells would stop being accepted if the claim were set aside. The probe of setting the claim aside fills each of those cells with grey.
- **Motion.** When a change of the focus changes the choice of values, each box moves and resizes to its new place over `--enter`, eased out, and a line is drawn from its premise to the subject over `--enter` when it enters. Under `prefers-reduced-motion` each change is instant.
- **Size.** The field is 56 points of names, 30 points for each month and for the year, 14 points between the months and the year, and 88 points of names at the right: 548 points for twelve months, so it fits beside the pane in a window 1,000 points wide. Every box, every check, every ⊥, and every name of a formula is a button, so the keyboard reaches each of them.

### The elimination

The elimination, `scene/src/views/elimination.rs` with its sheet `elimination.css`, draws a store of competing hypotheses, as [Competing hypotheses](40-hypotheses.md#the-view) states. It recognises the store by the logic kit's relations alone, reads the text of no claim to decide anything, holds no state, and scores nothing: each mark is a function of the core's view at the position and at the end of the log, the core's provenance and probe, and the order of the log.

- **The bodies.** A body for each hypothesis K, a statement `(= (cause K) true)` with its denial `(= (cause K) false)`, at equal angles in the order of K. Its shape has a side for each statement `(= (entails K N) F)`, in the order of N, with a button at the side's middle; a disc at its centre is the denial, and its text is the hypothesis. A body stands on an inner dotted circle while its denial is not accepted, falls to an outer one when its denial is accepted, and moves to the centre when it alone stands and the claim that concludes it is accepted.
- **The rim.** A mark for each statement `(= (observed "Q") V)`, at its place in the order of the whole log, from 20 to 340 degrees clockwise from the top, so no mark moves as the position changes. A mark is 10, 16, 22, or 28 points across as the claims of the store refute 0, 1, 2, or 3 or more hypotheses with it. The statements that use `cause` and assert none of these forms are the rules, squares at the top. A hand outside the rim points at the item of the action at the position.
- **The cuts.** A line from an item to the side of each claim that concludes a denial from the item and a fact: `--ink` and 1.5 px, with the side broken and slashed, when the claim and its premises are accepted, and otherwise dashed in `--faint`. An arc outside the rim joins the items of a NOT over items, in `--no` while the NOT and its premises are accepted. The hub at the centre is the NOT over the denials and counts the hypotheses that stand.
- **The focus.** The claim in focus, or with none the claim of the action at the position, is the subject, and the lines under the dial say why it stands, falls, or cuts, by the text of its premises and the names of the machines and the keys, with what the probe of not trusting a source or setting an item aside would restore. With a claim in focus, each premise of the subject has a ring in `--ink`, and every line and text off its path is drawn in `--faint`.
- **Motion.** A body moves between its circles over `--enter`, eased out, and a cut is drawn from its item to its body over `--enter` when it becomes live; under `prefers-reduced-motion` both are instant.
- **Size.** The dial is 540 points across, and 0.9 of that in a window narrower than 1,180 pixels, so it fits beside the pane in a window 1,000 pixels wide. Every claim that it draws is a button, so the keyboard reaches each of them.

### The terrain

The terrain, `scene/src/views/terrain.rs` with its sheet `terrain.css`, draws a store that states a debate in SMT-LIB over possible cases as a map of the debate's schools. It recognises the store by the logic kit's relation `declares` alone, where some statement declares the sort `Case` and some statement declares `actual`, as [the schools and its second text](32-schools.md) do. It reads the text of no claim and holds no state. A school is a key that signs a `sign` on a statement, and a school's ground is the set of statements that the core's `accepted` gives under that key alone, with every machine of the log and the log's other keys trusted, at the end of the log. Every state that the terrain draws is the core's view at the position, and it decides no claim.

- **The map.** Each school stands at a corner of a regular polygon, in the order of its first `sign`, by the name that the view's file gives its key. Each statement lies in the direction of the sum of the corners of the schools whose ground holds it, on the ring of their count: a statement that every school's ground holds lies at the centre, one that a single school's ground holds lies by that school's corner, and one that no school's ground holds lies below the map. Statements of one ring and direction spread across it, and every mark is pushed to 20 points from the others, all from the whole log, so nothing moves as the position or the trust changes. The rings are circles in `--rule`, and a spoke to each corner is dashed in `--rule` while the view does not trust the school and solid in `--faint` while it does.
- **The ground.** A tick on each statement points toward each school whose ground holds it, 2 px in `--ink` while the view trusts that school and 1 px in `--faint` while it does not, so trusting a school lights the ground that it stands on. Each school's name is a button that trusts the school or stops trusting it, with the probe of that change; its title counts the statements that the school holds and denies and the statements of its ground.
- **The statements.** Each statement is a button of 14 points: a disc filled in `--ink` when a trusted school holds it, a 2 px ring in `--ink` with a dot when it follows by a valid argument, a 1 px dashed ring in `--faint` when it is not accepted, a dotted ring with a bar in `--muted` when it is set aside, a 2 px dashed ring in `--mixed` with its left half in `--tint` when it is contested, and a diamond in `--no` when it is in a contradiction. A statement that the log does not hold at the position keeps its place hidden. Its title gives its reading, its state, and the schools that hold it and deny it.
- **The fault lines.** Each NOT is a zigzag between its premises: hidden while no trusted machine has proved it, dotted in `--faint` while its premises are not all accepted, and solid in `--no` and 2 px wide when they are, so the line between two schools turns red where the view trusts both. Pressing a zigzag puts its NOT in focus.
- **The subject.** The claim in focus is the subject, or else the claim of the action at the position. A statement as subject draws each argument that concludes it, and an argument draws itself: a line from each premise to the conclusion, solid in `--ink` where the premise is accepted and the argument is proved, and broken in the middle and dashed where the premise is not accepted. A ring marks each premise, a double ring the conclusion, and a 2 px bar in `--ink` the statement of the action at the position. Under the map, the subject's text and a paragraph in the debate's words say why it is accepted or which premise it lacks: the trusted schools that hold it, the premises that it follows from with the schools that hold each, the school that denies a missing premise and the schools that hold it untrusted, and the positions that it cannot be true together with. With an accepted statement in focus, the paragraph counts the statements that would stop being accepted if it were set aside, which the probe computes, and a notched corner marks each of them. A button for each argument that concludes the statement and for each NOT that it is in moves the focus there.
- **The goals.** A dashed ring marks each goal, and a button for each goal under the map answers it: accepted here; denied here, where the other premise of a NOT of two premises with the goal is accepted; open; or in a contradiction, where both are.
- **Motion.** A change of a mark's state is a transition of `--enter`, eased out; a fault line that turns live and a line of an argument that becomes whole are drawn over `--enter`; under `prefers-reduced-motion` both are drawn whole and every change is instant.
- **Size.** The map is 560 by 440 points, so it fits a window 1,000 points wide beside the pane. Every statement, every school's name, every goal, and every argument and NOT that the paragraph offers is a button, so the keyboard reaches each of them.

### The airframe

The airframe, `scene/src/views/airframe.rs` with its sheet `airframe.css`, draws a configurator of a drone, whose statements give parts their figures, choose a part for each slot, and state what follows, as the drone itself. It recognises the store by the logic kit's relations alone, reads the text of no claim, holds no state, and computes no figure: each number that it draws or states is the member of a kit relation of a statement, and each state is the core's at the position. The slots are the relations `frame`, `motors`, `propellers`, `battery`, `controller`, `camera`, and `payload`: a statement that asserts `(= battery |the 4S 1500 mAh pack|)` chooses that pack, and the part's figures are the statements that relate to the part by `mass-1`, `arms-1`, `diameter-1`, `thrust-1`, `thrust-2`, and the like. Every place comes from the whole log, so nothing moves as the position changes, and a claim not in the log at the position keeps its place hidden.

- **The airframe.** The drone from above, in a circle of 138 points round its centre, at the one scale that sets the longest arm with the widest propeller of the whole log at that radius. Each frame chosen draws its arms, as many as `arms` states and as long as `arm-length` states, from the centre. At the end of each arm lie a dashed circle as wide as the frame's `largest-propeller`, a disc as wide as the `diameter` of each propeller chosen, a ring for each `thrust` statement of a motor chosen with a propeller chosen, and a dot for each motor chosen. Each battery chosen is a box at the centre as long as its `pack-length` and as wide as its `pack-width`, with a box for its `energy` inside, and a second battery is drawn 8 points from the first. The frame, the camera, the flight controller, and the payload chosen are chips above and below the centre.
- **The dial.** A ring round the drone is an hour of flight, with a hairline at each fifth minute. Each `flight-time` statement is an arc from the top, clockwise, to its minutes, one ring outward for each, with its minutes beside its end; each `minutes-wanted` statement is a needle at its minutes; each `hover-power` statement is a token at the top left. The ring itself is the statement that uses both `flight-time` and `minutes-wanted` and asserts no equation of either, which is the flight goal.
- **The columns.** Four columns at the right, lift, current, voltage, and price, each a figure against a limit at one scale that the larger of them sets: `full-thrust` against `all-up-mass`, with `lift-ratio` as its factor, `peak-current` against `max-current`, `voltage` against `rated-voltage`, and `total-price` against `budget`. A figure is a bar from the floor and a limit is a line across, and a figure or a limit of a part counts only where the part is chosen. The frame of a column is the statement that uses both symbols and asserts no equation of either: the lift goal, the handbook's current rule, its voltage rule, and the price goal. Under each column, each figure, limit, and factor is a token with its value.
- **The handbook.** Each other statement that asserts no equation, such as the rule of the all-up mass, is a square marked § under the drone.
- **Contradictions.** Each NOT is a line through the places of its premises that the airframe draws: dotted in `--faint` until its claims are all accepted, and dashed in `--no` and 2 px wide when they are, so the red line runs from the 6S pack to the motors and to the voltage column where the drone contradicts itself.
- **The subject.** The claim in focus is the subject, or with none the claim of the action at the position. Under the drone, a card lists every figure of the subject's part, the subject's text heads a paragraph that says in the drone's words why it is accepted or is not, and a button for each claim of its step lists the premises: the machine and the key that proved the subject, or the claims that it follows from and the machine and the key that proved the step, the steps that z3 refused with their premises, the claims that it cannot be true together with, and, with an accepted claim in focus, the count of the claims that would stop being accepted if it were set aside. A button sets the subject aside, or restores it, with the probe of that change, and a button for each step that concludes the subject and each NOT that it is in moves the focus there. Each premise of the step is ringed in `--ink` where it is drawn, and the subject has a double ring.
- **States.** Each mark codes its claim's state by its outline, as [Colour and motion](37-colour-and-motion.md#the-applications-palette) states: only a contradiction is in `--no`, only a contested claim in `--mixed` and `--tint`, and only the focus in `--focus`. A notched corner marks each claim that would stop being accepted if the accepted claim in focus were set aside, and a 3 px bar in `--ink` the claim of the action at the position.
- **Motion.** A change of a mark's state is a transition of `--enter`, eased out, and under `prefers-reduced-motion` each change is instant.
- **Size.** The field is 560 by 440 points, so it fits a window 1,000 points wide beside the pane. Every part, chip, bar, line across, token, square, and dial is a button, so the keyboard reaches each claim that the airframe draws; an arm, an arc, a needle, and a line of a NOT are lines that a press focuses, and each claim that they draw also has a button.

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
| `a_view_is_offered_only_where_it_applies_and_the_hood_is_under_every_store` | The deduction for the Sudoku, and no view of its own for a store with no cells, the hood under the Sudoku with the same position and focus, and a query's answer with its marks on the timeline |
| `the_marks_of_a_change_of_position_are_the_diff_of_the_core` | The marks between two positions, against the lines of `praxis diff` |
| `a_probe_is_the_marks_of_the_change_made` | Each probe, against the marks of the scene that its control leads to |
| `an_address_round_trips_through_the_scene` | An address, whatever the order of its parts |
| `the_site_folder_holds_the_application_and_one_log_and_one_view_file_for_each_store` | The files of a written site, and the records of a log |
| `an_action_appended_to_a_served_store_reaches_the_stream` | The served files, and the event of an action added |
| `the_logic_kit_relates_each_smt_lib_statement_by_the_rules_of_its_page` | The relations of the logic kit, through queries |
| `the_hood_opens_at_a_scale_that_draws_a_node_s_text_at_11_pixels_or_more` | The size of a box's text in the served sheet, and the opening camera on a stage of 1,000 by 580: the dinner's graph fitted and centred, and the Sudoku's at scale 11/14, centred on the claim in focus, or on the claim of the action at the position |
| `the_rows_above_the_surface_wrap_and_keep_one_line_for_the_readout` | The four rows in each scene, the line of a probe empty for the renderer, and the rules of the served sheet that wrap each row of toggles, keep the line of a probe one line of a fixed height, give the surface the room under the rows, drop a trust toggle's count before its name, and keep a trust toggle's width when it is pressed |
| `each_toggle_of_the_trust_names_its_machine_or_key_and_what_it_did_and_no_hash` | Each toggle of the drone's trust, against the names of the drone's text, the sign actions of its hood, and the count of its actions, with no hash in a toggle's text and, under the hood, the whole hash in its title |
| `the_trust_of_the_hypotheses_gives_each_toggle_its_full_name_as_text` | Each of the 14 toggles of the hypotheses' trust has the whole name that the view's file gives its machine or key as its text, then the count of what it did, with the machines before the keys and the name and the count in its title |
| `a_view_file_with_names_reads_as_the_same_view_as_without_them` | For each example store, the view file names each machine and each key, and `praxis query` and the hood's states read the same with the names cut from the file |
| `the_focus_pane_of_a_derived_claim_says_why_by_the_text_of_its_premises` | The pane of a deduced cell of the Sudoku lists the premises of its step by their text, with the machine and the key of the step by name, and the pane of a printed cell names the machine that proved it and the key that signed |
| `no_text_of_a_scene_outside_the_hood_shows_a_hash` | Each example store at its end, at its first action, with a claim in focus, and with a claim in focus under the hood: no text outside the hood shows 8 or 64 hexadecimal digits; a scene outside the hood shows no number of a claim in any text or title, and no hash in any title; under the hood each claim of the rows set aside and of the goals keeps its number; and the pane outside the hood shows no number of a claim and no exit |
| `the_deduction_draws_each_beat_of_a_deduction_and_the_board_at_each_end` | The Sudoku at its first action, after its printed cells, at the `claim` of its first deduced cell, the `claim` of the step, and the `sign` of the step, and at the end: the dots of every open cell, the hollow digit, the opened cell with a line from each premise in its row, column, or box, faint and then live, and at the end the 81 cells as the premises of the goal; no text or title of the board names a claim by its number or shows a hash |
| `the_premises_that_the_deduction_draws_for_a_cell_in_focus_are_those_of_its_step` | For the first, a middle, and the last deduced cell of each puzzle in focus, the claims that the board marks as premises are the premises of the step that concludes the cell, each premise in its row, column, or box has a line, and the cell opens into its digits |
| `the_deduction_applies_to_both_puzzles_by_their_vocabulary_and_draws_each` | Both puzzles open on the deduction, with 81 cells and 81 digits; after their printed cells, 34 and 26 digits are accepted, and every other cell shows its dots |
| `the_dispatch_draws_the_fleet_at_each_moment_of_its_day` | The fleet after its map's signs, at 06:00, at the radio's report of 07:30, and at the end: the six places and no van; the four vans proved at the depot with four rings; Wren as two contested ghosts joined by a line; and at the end Wren moved from the depot to the quarry, nine dots of earlier reports, seven route lines, two red conflict rings round one place, the plan's frame derived, and the clock at 09:00 |
| `the_dispatch_applies_to_both_fleets_by_their_vocabulary_and_draws_each` | Both fleets open on the dispatch, with 6 and 4 places, 4 and 3 vehicles, and 9 and 4 rules, and the Sudoku is not offered it |
| `the_premises_that_the_dispatch_draws_for_a_derived_claim_in_focus_are_those_of_its_derivation` | For the first, a middle, and the last derived claim of each fleet in focus, the claims that the map marks as premises are the premises of the derivation that makes it accepted, and the line under the map says why it holds with no number of a claim |
| `the_approach_applies_to_both_trackers_by_their_vocabulary_and_draws_each` | Both trackers open on the approach, which draws each statement once and no claim but a statement or a NOT, heads a band with each goal, and shows no number of a claim and no hash in any text or title; the picnic, which has no work, is offered no approach |
| `the_claims_the_approach_shows_as_ready_are_the_query_for_claims_whose_premises_are_all_accepted` | For both trackers at five positions, the claims that the approach draws as ready are the answer of the query of the section above in the search box at the same position, and at the end they are the tracker's six and the second project's three |
| `the_approach_places_each_claim_by_its_state_at_each_position_and_says_why_of_the_claim_in_focus` | The tracker at its first action holds its first goal alone, ready; at four more positions each claim drawn has one place, the claims past the line are the accepted statements in no contradiction and not contested, and each refused claim and each premise of a contradiction wait for a person; and with a claim proved, derived, blocked, refused, an approval, and the contradiction in focus, the line above the field rings it and says why it is done or what stands between it and done |
| `the_sheets_meet_the_figures_of_their_rules_and_docs_37_records_them` | The program `colour` on `src/wui/tokens.css` and every sheet of the application, and the tables of [Colour and motion](37-colour-and-motion.md#the-applications-palette) against its output |
| `an_entrance_is_eased_out_and_longer_than_an_exit_and_reduced_motion_stops_each_transition` | The durations and easings of the served sheet's entrance and exit, and its rule for `prefers-reduced-motion` |

The tests of `machines-tests/tests/river.rs` build the two budgets alone and draw the river: the claims and actions of each budget, each cell in one place at five positions, the premises of a computed cell in focus, both budgets by their vocabulary, and the contested figure, the correction, and the broken condition, as [the spreadsheet's page](39-spreadsheet.md#the-tests) states.

The tests of `machines-tests/tests/hypotheses.rs` draw the elimination, as [Competing hypotheses](40-hypotheses.md#the-tests) states.

The tests of `machines-tests/tests/terrain.rs` build the schools, its second text, and the picnic with `examples/make`, and read them through `praxis wui --scene` and `praxis query`.

| Test | Asserts |
|---|---|
| `the_terrain_draws_the_debate_at_each_beat_of_its_log` | The schools at its first action, after its claims, after z3's proofs, and at its end, with its 47 statements, its 5 schools, and its 12 fault lines in each: one statement in the log at the first; none accepted and no fault line proved after the claims; every fault line proved and dotted after the proofs; and at the end, the live fault lines and the statements in a contradiction, accepted, and contested, against the core's |
| `the_terrain_draws_each_trust_of_the_schools_as_the_core_reads_it` | The compatibilist school alone, and the hard determinist and libertarian schools together: the schools lit, the live fault lines, and the statements accepted, against the core's under the same trust |
| `the_premises_that_the_terrain_draws_for_an_argument_in_focus_are_those_of_the_store` | Each of the 23 arguments in focus: the statements ringed as its premises and its conclusion are the store's, and a line runs from each premise; under the compatibilist school alone, the consequence argument breaks at one premise, the transfer principle, which the paragraph says that school denies |
| `the_terrain_applies_to_both_texts_by_their_vocabulary_and_draws_each` | Both texts open on the terrain with each of their statements, a button for each goal, and each school by the name of the view's file; the picnic, whose statements are English, opens on the hood |
| `the_contradictions_of_each_trust_of_the_schools_are_those_that_docs_32_lists` | Each row of the table of collisions of [the schools](32-schools.md#where-the-schools-collide), against the live fault lines of the scene under that trust |

The tests of `machines-tests/tests/airframe.rs` build the two drones and the picnic with `examples/make`, and read them through `praxis wui --scene`.

| Test | Asserts |
|---|---|
| `the_airframe_draws_each_claim_in_the_state_that_the_core_gives_it_at_each_position` | Both drones at their first action, a third and two thirds through their logs, and at their end: every mark of the airframe has the states that the answer of `*` in the search box gives its claim at that position, and a claim not in the log at the position is hidden |
| `the_airframe_draws_the_drone_at_each_beat_of_its_log` | The drone after the lead designer's choices, with the 4S pack and the four rotors accepted, the 6S pack not yet in the log, and the flight goal open; after z3's steps on the 4S pack, with the lift and the price goals derived, the flight goal open, and no contradiction; and at the end, with both packs and the motors in a contradiction through two live lines, the flight goal derived, the thrust contested, and two arcs on the dial |
| `the_airframe_applies_to_both_drones_by_their_vocabulary_and_draws_each` | The drone with 4 rotors and 2 packs, and the second drone with 12 rotors and 1 pack, each with four columns and one frame; the second drone's rotors in a contradiction, its frame's largest propeller in a contradiction, and its pack's energy contested; and the picnic on the hood |
| `the_premises_that_the_airframe_draws_for_a_derived_claim_in_focus_are_those_of_its_step` | For each derived claim of both drones in focus, the premises that the airframe lists and rings are the premises of the first step in the text that concludes it with every premise accepted; for each step in focus, its premises; and no text or title names a claim by its number |
| `setting_a_part_aside_marks_in_place_what_would_stop_being_accepted` | With the 6S pack in focus, the claims that the airframe notches are those that the core stops accepting with the pack set aside, the flight goal among them, and the button that sets it aside carries the probe of that change |

No test draws a page in a browser. A person reads the layout, the size of the stage that a window gives, the motion, the dragging of the timeline, the panning of the hood, the map of the terrain, the airframe and its dial, and the arrival of an action in an open page.
