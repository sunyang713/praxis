# The web interface

`praxis wui` serves a store to a web browser on this computer, and only reads: it writes no action to the log and changes no named view. Each store has one flat list of views, and a view is one page over a store. Six views apply to every store: the list of claims, the sources and their propositions, the graph of every claim, the board of the work, the breakdown, and the counts of a level. A store whose statements a kit reads has one view more, drawn for that kit: `grid`, `maps`, `text`, `timeline`, or `design`. Every view but the levels has two panes: its own drawing on the left, and on the right the claim in focus, in full. Every view of every store draws one set of controls: the position in the log, the trust, the claims set aside, the goals, the focus, and the search. A change that you make with a control lasts only in the page's address. Each page reads the store again within a second of a change.

A click on a claim stays on its page and puts the focus on the claim. Three links lead from one page to another:

- A document on the sources page opens the page of that source.
- "on the map" on a source's page opens the graph with the focus on the source.
- "Read px-N as a source" in the right pane opens the page of that source.

## Starting

```sh
praxis wui [--store DIR]... [--view NAME|FILE]... [--key FILE] [--port PORT] [--page TARGET] [--site DIR]
```

| Option | Effect |
|---|---|
| none | Serves the nearest folder, from the current folder up, that contains `.praxis/praxis.db`, and otherwise your home folder |
| `--store DIR` | Serves the store in DIR; repeat it to serve several stores |
| `--key FILE` | Names your key, which decides "your machine" and "your key"; without it, the first key in `~/.ssh` that [the terminal interface](22-terminal-interface.md#starting) also uses |
| `--port PORT` | Serves every store at PORT; without it, the system chooses a free port; when the standard input is a connected socket, TCP or Unix, as tcpserver gives a server, the command answers that one connection, binds no port, prints no address, and exits |
| `--page TARGET` | Prints the page at TARGET, such as `/?view=graph&focus=px-3` or `/?store=tracker&view=board`, and serves nothing; exits 1 when the page, the store, or the view of that store does not exist |
| `--site DIR` | Writes the pages of every store to DIR as files, and serves nothing; [A static site](#a-static-site) describes the files |
| `--view NAME` or `--view FILE` | Shows a page whose address names no named view in the view passed; a value with a `/`, such as `./view`, is the view's file, with a line `machine <hash>` for each machine, `key <id>` for each key, `aside <id>` for each claim set aside, `goal <id>` for each goal, and `order <hash>` for each machine of the machine order, and the pages name the view by the file's name; one `--view` applies to every store, one `--view` for each `--store` gives each store its own view, the first `--view` to the first `--store`, the second to the second, and so on, and any other count of `--view` makes the command exit 1 |

`praxis wui` prints one line for each store, such as `praxis wui: /Users/you/project at http://127.0.0.1:52817/` for the first and `…/?store=tracker` for another, and serves until you stop it with `Ctrl-C`. Open an address in a browser. One server serves every store at one port, so a change of store or of view needs no restart. The interface answers only a request to `127.0.0.1` or `localhost` at that port.

`praxis wui` refuses a `--store` folder that contains no store, and makes no store there. To make a store in a folder, run `praxis init` in it.

## A static site

To publish stores as files that any web server serves, run `praxis wui` with `--site` and the file of the view that the pages show:

```sh
praxis wui --site site --view ./view --store ~/project --store ~/samples/tracker
```

The view's file decides what the pages show as accepted. To make one, create an empty file `view`, and add each machine and key with `praxis trust --view ./view <machine or key>...`. To show each store in a view of its own, name one `--view FILE` for each `--store`, in the same order:

```sh
praxis wui --site site --store ~/project --view ~/project/view --store ~/samples/tracker --view ~/samples/tracker/view
```

Without `--view FILE`, with a `--view NAME`, or with a FILE that does not exist, `praxis wui --site` writes nothing and exits 1.

`praxis wui` prints one line for each store, such as `praxis wui: tracker: 98 pages in the views list, sources, graph, board, breakdown`, and writes these files:

- `site/index.html` lists the stores. Its `Praxis` link leads to the folder that contains `site`, so a larger site that contains `site` as a folder is one step away.
- `site/project/` and `site/tracker/` each contain one store's pages. The store's first view is the folder's own page, and each other view that applies to the store has a folder: `list/`, `sources/`, `graph/`, `board/`, and `breakdown/`, with a page for each source and each query that a page links to. A view that does not apply to the store is not written, and the levels are not written. The folder `pane/` in each contains one file for each claim, the claim in full, which every page shows in its right pane when its address names the claim, as in `graph/?focus=px-3`.
- `site/wui/` contains the program that pans and zooms the graph in the browser.

Each page names its store by the store's folder name. Two stores whose folders have one name are each named by the shortest end of the path that tells them apart, such as `work/tracker` and `samples/tracker`, and the site's folder for such a store has `_2f` in place of the `/`. Every link in a page is relative, so the site works at any address. To add a store, add a `--store` and run the command again; to update the site after a store changes, run the same command again. A run replaces a `site` that an earlier run wrote, and refuses a folder that it did not write.

A store with a view of its own is written twice: in that view's words in its folder, and in the raw words in the folder `raw/` of its folder. The link "raw words" leads from each page to the same view in the other words, at the same position where that view is written at each action. The pages of a static site have no search box and no levels, and they mark nothing as yours. They draw the shared controls with the links that lead to a written page and no other: the control of the trust lists what the view's file trusts, and the controls of the claims set aside and of the goals list them. The graph and the store's first view, its own view where it has one and the list where it has none, are written in the view's file at each action of the log, in the folder `at/N/` of the view's folder, such as `at/14/` and `graph/at/14/`, so on them the step back, the step forward, the slider, and play load the written page of the next position and change the page in place, as a served page does, and the row of views leads from either of the two to the other at the same position. Every other page is written at the log's end, and its control of the position says "written at the end", or names the page's position where the page is written at an earlier action, and links to the first view at that position.

The view `grid` is written with the control of its pane. The store's folder holds the grid in the view's file and, for each claim that the view's file puts in a contradiction or sets aside, the grid at the address of that one change: `aside/px-83/` sets px-83 aside. Each such address has its own folder `pane/`, with a pane of each claim in that address's view, and a pane there draws no control that would make a second change. The Sudoku's view file puts four claims in a contradiction, so its grid is written at 5 addresses at the log's end, and in the view's file at each of its 219 actions.

The view `maps` is written as the view `grid` is: the store's folder holds the maps in the view's file and, for each claim that the view's file puts in a contradiction or sets aside, the maps at the address of that one change, such as `aside/px-13/`, each address with its own folder `pane/`, and a pane there draws no control that would make a second change. The page in the view's file draws a map for each key that the view's file trusts. The weather's view file puts eight claims in a contradiction, so its maps are written at 9 addresses at the log's end, and in the view's file at each of its 60 actions.

The view `text` is written with its slider of years and the control beside it. The store's folder holds the text at each action of the log, in the view's file and with nothing set aside, such as `at/14/` and `restore/px-17_2cpx-2_2cpx-3_2cpx-4_2cpx-5_2cpx-6/at/14/`, so the slider and the control are links between written pages, and so is the control of the position in the view's file, and each of the two has its own folder `pane/` with a pane of each claim at the log's end. As the view `grid` is written, the folder also holds the text at the log's end at the address of each single change that a pane's control makes in the view's file, each address with its own folder `pane/`; a pane there draws no control that would make a second change, and the slider of such a page leads to the years in the view's file. The Constitution's 46 actions are 93 pages of text, 20 of them at its 10 years.

The view `timeline` is written with the links of its composers and the control of its pane. The store's folder holds the timeline in the view's file at the log's end and at each action, the timeline rooted at each composer in the folder `root/px-N/`, and the timeline at the address of each single change that a pane's control makes in the view's file, such as `aside/px-6/`, so a click on a composer and the control are links between written pages. A written timeline at a change is rooted at the composer that the change sets aside or restores, a click on a composer there shows it in the pane, and a pane there draws no control that would make a second change. Each change has its own folder `pane/`, with a pane of each claim in that address's view, and the rooted timelines share the panes of the view's file. A written timeline at the log's end holds at most 5,000 pages of its own, (1 + c)(1 + n) + c for a store of c composers and n claims; a store whose timeline would hold more is written in the view's file alone, where a click on a composer shows it in the pane. The music history's 15 composers are 31 pages of timeline at the log's end, and its 77 actions are 77 pages more.

The view `design` is written with its controls. The store's folder holds the board in the view's file and the board at each address that its controls reach from it: each choice of one part in every slot, with each subset of the limits set aside, such as `aside/px-1/restore/px-2/`, so every control is a link between written pages. A slot in which the view's file does not set aside every part but one counts the view file's own setting among its choices. A store whose board would reach more than 64 addresses has the board of the view's file and the board at the address of each of its controls, and a control there that would make a second change is drawn without a link. The panes are written in the view's file alone, so the right pane beside a board at another address shows a claim as the view's file reads it, and the page says so. The drone's 8 designs with 4 settings of its 2 limits are 32 pages of board at the log's end, and its 38 actions are 38 pages more of the board in the view's file.

`make site` writes the eleven example stores as 5,395 pages. A test bounds each store at 2,500 pages and holds each count:

| Store | Views written | Pages |
|---|---|---|
| constitution | text, list, sources, graph, board, breakdown | 559 |
| decision | list, sources, graph, board, breakdown | 138 |
| dinner | list, sources, graph, board, breakdown | 121 |
| drone | design, list, sources, graph, board, breakdown | 346 |
| fleet | list, sources, graph, board, breakdown | 100 |
| music | timeline, list, sources, graph, board, breakdown | 1,266 |
| picnic | list, sources, graph, board, breakdown | 173 |
| schools | list, sources, graph, board, breakdown | 139 |
| sudoku | grid, list, sources, graph, board, breakdown | 1,932 |
| tracker | list, sources, graph, board, breakdown | 131 |
| weather | maps, list, sources, graph, board, breakdown | 490 |

In a clone of Praxis's own repository, `make site` writes `target/site`: these documents as pages under `docs/`, the specification under `SPEC/`, and the example stores under `stores/`, each store in its own view. The program `site` in the folder `site/` renders each markdown file. The script `examples/make FOLDER` writes each folder `examples/NAME` as the store `FOLDER/NAME`, with the store's view's file `FOLDER/NAME/view` beside it, and makes the two keys that sign the stores' actions, `FOLDER/key` and `FOLDER/other`. Each view trusts its store's machines and both keys. The script runs the `praxis` that `PATH` finds, and `make site` runs it into `target/examples` with the `praxis` that it built:

```sh
make site
```

To add an example store, add a folder to `examples/` that holds the store's machines and a file `claims`, in the format that `examples/make` prints when you run it with no FOLDER. `make site` publishes every folder of `examples/`.

The tests of `machines-tests/tests/wui.rs` that read the example stores share one build of them. The first such test of a run builds them with `examples/make` into `target/tmp/praxis-wui-examples`, under a lock that the other tests wait on, and the folder is built again only when a file of `examples/` or `sample/`, or the built `praxis` or `smt-decides`, has changed since its build. Each test links the stores and the keys of that folder into its own folder and only reads them.

## The top of a page

Every page has the same two lines at its top. The first holds the name Praxis, the menu of stores, the row of views, and at its right end the link "raw words"; the second holds the position, the trust, the claims set aside, the goals, and the search box. Each line is a row of its parts with a gap between each two, and no part lies over another: the slider takes the width that the other parts leave and is never narrower than 160 points, the search box is 160 points wide where the line has room and narrows to 80 points before the line moves a part under it, and the text of the position has a width of its own beside it. In a window 1,000 points wide each line fits on one line; in a narrower window the second line moves whole parts to a line under it. No part is a row of radio buttons: the view that is on is in bold, with a line under it.

| Part | What it is | In a page's address |
|---|---|---|
| store | A menu of each store that the command names, which opens on a click and needs no script | `store=NAME`, the store's folder name, or the shortest end of its path that tells it from another store of that name |
| views | One row of the store's views, its own view first | `view=NAME` |
| raw words | A link that reads the store in the raw words, or in the words of its own view again | `words=raw` |
| position | A slider from the first action to the last, a step back, a step forward, and play | `at=N` |
| trust | The machines and the keys that the page trusts, and the named views: the files in `~/.config/praxis/views/`, and `default` | `drop=`, `add=`, and `named=NAME` |
| set aside, goals | The claims that the page's view sets aside, and its goals | `aside=`, `restore=`, `goal=`, and `ungoal=` |
| focus | The claim in focus, and × to put the focus on no claim | `focus=px-N` |
| search | The query of the list | `q=` |

A view is offered, linked, and written only where it applies. The views `list`, `sources`, `graph`, `board`, `breakdown`, and `levels` apply to every store. A view of a kit applies to a store that has claims in every relation that the view draws, which the web interface decides from the store's content and from nothing else:

| View | Applies where the store has claims in | Kit | Example store |
|---|---|---|---|
| `grid` | `cell-1`, `cell-2`, and `cell` | `src/logic.rs` | the Sudoku |
| `maps` | `day`, `place`, `row`, `column`, and `sky` | `src/forecasts.rs` | the weather |
| `text` | `part` and `year` | `src/parts.rs` | the Constitution |
| `timeline` | `composer`, `born`, and `died` | `src/composers.rs` | the music history |
| `design` | `slot`, `option`, `mass`, and `cost` | `src/designs.rs` | the drone |

- A store has at most one view of its own, the first of the table that applies. It is first in the store's row of views, and a page whose address names no view shows it. A store with no view of its own opens in the list.
- A page whose address names no store shows the first one. An address that names a view that does not apply to the store has no page: the answer is 404 and names the store's views.
- The words are no choice of their own. A store with a view of its own is read in that view's words in every view, the six views of every store included, and every other store is read in the raw words. The link "raw words" reads the store in the raw words, and the same link returns to the view's words.
- A choice of another view keeps the position, [the focus](#the-focus), the trust, the claims set aside, and the goals. A choice of another store shows that store's first view and drops them, since a claim's number is one store's own, and shows the store in a named view that you chose, and otherwise in the view that `--view` gave it.
- A choice of a store or of a view loads a whole page. A click on a claim changes the right pane in place, and play, a step, and the slider change the page in place, as [moving through time](#moving-through-time) describes.
- A page whose trust you changed shows "trust changed" beside the control of the trust, and a page whose address changes the claims set aside or the goals shows "view changed".
- The addresses `/log`, `/work`, `/breakdown`, `/source`, and `/levels` of earlier builds have no page, and `theme=` names nothing.
- Type in the search box to find claims by their words. The box shows up to 8 claims as you type; press `↑` and `↓` to choose one, `Enter` to open it, and `Esc` to clear the box. Press `/` on any page to move to the search box.

## The focus

The focus is the one claim that a page shows in full. Click a claim on any page to put the focus on it: the page stays as it is, marks the claim with a line 2 pixels wide, and shows the claim in the right pane. The address records the focus as `focus=px-N`, so the browser's back button returns to the claim before.

The right pane describes the claim in focus:

- Its words, or, for a claim with premises, "X and Y imply Z", and for a NOT, "X … cannot all be true".
- Its state: whether it is accepted, set aside, contested, in a contradiction, a goal, or work left; the machines that proved it and that did not; the claims that it is derived from; the claims that put it in a contradiction; and, while it is not accepted, up to 6 lines of what it still needs, such as a machine of the named view that proves it, or a claim with premises whose premises are accepted.
- Its linked claims, in groups, each group with a link to the same group as a query in the list. When more than 8 claims of one group are not accepted, the pane folds them under "and N not accepted"; click that line to show them. A click on a linked claim puts the focus on it.
- Its machines: each machine of the named view that signed a run on it, marked ✓ proved, ✗ not proved, or ± proved under one key and not under another. A click on a machine lists the claims that the machine signed.
- Its history: each action that names it, linked to the graph at the moment of that action. An action that does not count in the named view is marked so.
- Its details: its number, when it was written, and its id.
- For a document that was ingested, a link "Read px-N as a source".

## The pages

### The list

The list, `/?view=list`, lists the claims that have no premises and that the named view does not set aside: each claim's label, its state, and its words. Type a query in [SPEC's grammar](../SPEC.md#grammar) in the box at the top, such as `(intersect goals contested)`; the page searches text that is not a query as words. Click a chip under the box to narrow the list to one set: accepted, not accepted, contested, contradiction, goals, work left, set aside, or another set of a view, each shown with its count. Press `↑` and `↓`, or `j` and `k`, to move through the list, and `Enter` to put the focus on the claim. Click "oldest first" to reverse the list. A query can also name the relations of [the logic kit](36-logic-kit.md), `declares`, `uses`, `reading`, and the relations of each symbol, such as `cell-1`, `cell-2`, and `cell` that [the grid](#the-grid) reads, and `day`, `place`, `row`, `column`, and `sky` that [the maps](#the-maps) read, and `part` and `year` that [the text](#the-text) reads, and `composer`, `born`, `died`, and `by` that [the timeline](#the-timeline) reads, and `slot`, `option`, `mass`, and `cost` that [the design](#the-design) reads, and the page lists a member of an answer that is no claim and no machine, such as a row's number or a sky, as a value.

### The graph

The graph, `/?view=graph`, draws every claim of the store at one place, which the claim's premises and conclusions set and which no click changes. A claim without premises is the card that the board draws, and a claim with premises is a small mark, ⇒ or ⊥. A click on a claim puts the focus on it and moves the view to it over about a second, at the zoom that you set; no claim moves. The page also moves through the log's history: at action k of N, the map shows the claims written by action k, and the right pane shows, under the claim in focus, action k, its key, whether it counts in the named view, what it changed from action k − 1, and the 6 actions on each side. Claims with premises over the same claims are drawn as one mark, such as `⇒⇒⊥`, which opens when you point at it. The tiles above the map count the claims of each set; click a tile to light that set's claims on the map. The key at the foot of the right pane explains the marks.

### The board

The board, `/?view=board`, shows the work that the named view asks for, as [the loop of work](07-working.md) reads it. A list at the top of the page has four rows:

| Row | What it shows |
|---|---|
| Goals | The named view's goals, each a link that puts the focus on the claim |
| Needed | The count of the claims that the goals need, linked to the list of those claims |
| Work left | The count of the claims that the goals need and that are neither accepted nor set aside, linked to the list of those claims |
| Machine order | The machines of the named view's machine order, the most exact first; with no machine order, the machines that `praxis work` runs in its place |

Under the list, a board sorts each claim that is not accepted into one of four lanes, and each lane is a set of the view:

| Lane | Set | Mark | The claims in it |
|---|---|---|---|
| Not needed | `not-needed` | ○ | No goal needs the claim, so `praxis work` runs no machine on it |
| Work left | `to-run` | ▸ | A goal needs the claim, and no machine of the named view has signed that it did not prove the claim |
| Not proved | `not-proved` | ✗ | A machine of the named view did not prove the claim, and none proved it |
| Set aside | `aside` | ⊖ | The named view sets the claim aside |

Each claim shows the machines that signed a run on it, with your machine in blue. The page writes nothing: to make a claim a goal, run `praxis goal <claim>`; to set a claim aside, run `praxis aside <claim>`; and to set the machine order, run `praxis order <machine>...`. The next load of the page shows the change.

### Sources

The sources, `/?view=sources`, list each document that was [ingested](09-ingest.md), with a count of its propositions. The page of a source, `/source/px-N`, shows the document's text on the left and its propositions on the right: how many are accepted and how many are in a contradiction, whether a machine proved that the propositions state all that the document states, and for each proposition, whether a machine proved that the document states it and the NOTs that it is a premise of. A NOT that is accepted or in a contradiction is listed, and the others are counted in one line. The link "on the map" opens the graph with the focus on the source.

### The breakdown

The breakdown, `/?view=breakdown`, lists each claim without premises above the premises of each claim that concludes it, from the claims that nothing needs down to the claims that rest on nothing. A claim under two others is shown in full once and linked to at its later place.

### Levels

The levels, `/?view=levels`, count for each chosen level k the sets of k claims that lack their claims with premises, and shows the command that writes them. Choose levels with the checkboxes, or type another. [Levels and strategies](15-levels-and-strategies.md) explains levels.

## Trust on one page

The control "trust", in every view, lists each machine and each key that the named view, another named view, or the log names. Click one to trust it or stop trusting it on this page: the address records the change, as `add=` and `drop=`, and the named view's file stays as it was. The control then lists the claims that the change of trust made accepted, not accepted, in a contradiction, or out of one, against the same address with the named view's trust, with the cause of each. Click a button with `+` and another named view's name to add that view's members, or "back to the named view" to remove every change of trust. The control also lists the named views, and a click on one reads the store in it, as `named=NAME`. To change a named view itself, run `praxis trust`, or press `T` in [the terminal interface](22-terminal-interface.md#writing-from-the-interface).

## Claims set aside and goals on one page

A page's address names a change to the claims that the named view sets aside and to its goals, in the form of the trust's `add=` and `drop=`: one parameter adds claims to the named view's set, and one removes claims from it. Each takes a list of claims by number, joined by commas, such as `aside=px-9,px-11`.

| Parameter | Change on the page | The same change to the named view's file |
|---|---|---|
| `aside=` | Sets the claims aside | `praxis aside <claim>...` |
| `restore=` | Restores claims that the named view sets aside | `praxis aside --remove <claim>...` |
| `goal=` | Adds the claims to the goals | `praxis goal <claim>...` |
| `ungoal=` | Removes the claims from the goals | `praxis goal --remove <claim>...` |

The MCP server's tool `trust` names the first two changes `aside` and `restore`. The parameters hold in every view: the drawings, the counts, the pane, and the trust read the changed view. A choice of another view or focus keeps them, as it keeps `add=` and `drop=`, and a choice of another store or named view drops both. The controls show "view changed", and the named view's file stays as it was. The control "set aside", in every view, lists each claim that the page's view sets aside with the link "restore", and with a claim in focus the link that sets that claim aside. The control "goals" lists each goal with the link "remove", and with a claim in focus the link that adds that claim. The views of the kits draw links of their own for the same parameters: [the grid](#the-grid) draws one in the pane of a fact in an error or erased, [the maps](#the-maps) draw one in the pane of a forecast in a conflict or discounted, [the text](#the-text) draws one in the pane of a part in a conflict or superseded, and beside its slider a row that restores every claim that the named view sets aside, [the timeline](#the-timeline) draws one in the pane of each composer, and [the design](#the-design) draws one on each limit and "choose" on the card of a part, which restores the part and sets aside every other part of its slot.

## Moving through time

The control of the position, in every view, has a slider from the first action to the last, a step back, a step forward, and play. The address records the position as `at=N`, and every view shows the store as it was after action N: the list, the sources, the board, the breakdown, the levels, and the view of a kit read the log up to that action, the graph draws the claims written by then, and the right pane shows the claim as it was. A page opened at an address with `at=N` shows that position with no script. Play, a step, and the slider change the page in place: the page asks for the view at the next position, replaces the view's drawing, the right pane, and the text of the position, moves the slider, and records the position in the address with the browser's history, and the rest of the top of the page stays as it is. Play advances the position one action at a time, about 8 actions a second, and stops at the last action; pause stops it at once. `←` and `→` step, and the slider moves the page when you release it. A click on a claim and a choice of another view keep the position. [The text](#the-text) has beside it a slider of its own under its heading, a row of links with a stop for each year: a click on a year shows the text after that year's last action.

## Moving on a map

| To | Do |
|---|---|
| Move the map | Drag it, or scroll |
| Zoom | Pinch on a trackpad, or scroll with `Ctrl` held |
| See the whole map | Double-click |
| See a claim's words | Point at it |
| Read a claim in full | Click it |
| Light a claim and its lines | Point at its row in the right pane |
| Move through the right pane's rows | `j` and `k`; `Enter` puts the focus on the row's claim |

## What the marks mean

| Mark | Meaning |
|---|---|
| A rectangle | A claim with a statement |
| A pill with ⇒ | A claim with premises and a conclusion |
| A square box with ⊥ | A NOT |
| A line with an arrow | From a premise to the claim that names it, or from a claim with premises to its conclusion |
| A line 2 pixels wide around a claim | The claim in focus |
| A dashed outline | A claim set aside |
| Green | Accepted |
| Amber | Contested |
| Red | In a contradiction, or not proved |
| Gray | Not accepted |
| Blue | Yours: your machine or your key |

On the map, a claim's state colors its lines and its badge, and a claim with premises takes the color in its border. The web interface draws no machine and no agent on the map; the right pane lists a claim's machines. The badges of a claim's state are ⊥ contradiction, ± contested, ✓ accepted, ○ not accepted, ⊖ set aside, ◎ goal, ▸ work left, ✗ not proved, and ∅ not needed.

## The views of the kits

Five views are drawn for the statements that a kit reads, and each is offered where the table of [the top of a page](#the-top-of-a-page) says. A store with such a view is read in the view's words in every view, and each page then ends with a list of those words: for each word, the word of [SPEC](../SPEC.md#terms) or the set that it stands for, and for a set, the query that defines it. The type, the spacing, the lines, and the colours are the web interface's own in every view, and each colour keeps its meaning. A view's sheet only arranges. The views `grid`, `maps`, and `text` have words of their own for SPEC's terms, and the views `timeline` and `design` say SPEC's words and add a few. A count of claims on a page in a view's words, such as the heading of a list, names the claims in the view's word for a claim without premises, as in "6 facts", when no claim counted has premises, and names them claims otherwise.

Earlier builds had five themes more: `tracker`, `argument`, `changes`, `checklist`, and `schools`. Each drew no kit's relation, so nothing in a store's content decided where it applied, and each was removed with its words. The tracker, the fleet, the decision, the picnic, and the schools are read by the six views of every store, in the raw words.

### The grid

The view `grid`, `/?view=grid`, reads a store as a puzzle's grid. A fact is a claim without premises, and a fact is filled when it is accepted. The view was made for [the Sudoku](28-sudoku.md), and it applies to a store whose statements name a cell and a digit.

| The grid's word | In Praxis |
|---|---|
| Fact | A claim without premises |
| Reason | A premise |
| Step | A claim with premises and a conclusion |
| Conflict | A NOT |
| Solver | A machine |
| Confirmed | An `accept`: a solver proved the fact |
| Did not confirm | A `reject`: a solver did not prove the fact |
| Check | A `sign` |
| Move | An action |
| Player | A key |
| Filled | Accepted |
| Error | A contradiction |
| Disputed | Contested |
| Erased | Set aside |
| Objectives | Goals |
| In play | Needed by the goals |
| Unsolved | Work left |
| Solver order | Machine order |

The grid reads four named relations of [the logic kit](36-logic-kit.md), `src/logic.rs`, which reads a statement in SMT-LIB with the parser of `smt-decides`: `cell-1`, `cell-2`, and `cell` relate a statement that asserts `(= (cell R C) D)` to R, to C, and to D, and `reading` relates a statement to its line of English, which the grid shows for a fact. A statement that asserts no equation of `cell` has none of the first three, and the web interface names the three in every view, with no member in a store without such a statement, so the grid's sets are queries of every store. A view carries the named relations that an interface adds beside the core's four, and the web interface adds the logic kit's to every view that it reads, so a query names them in every view of every store as it names `premise`: `(image (converse cell-1) "3")` lists the facts of row 3. A member of a named relation that is no claim, such as a row's number, is a member of a query's answer as a machine is: `(image cell-1 "px-23")` answers `3`, which the claims page lists as a value. Acceptance reads no named relation.

The page's heading counts the cells that hold a filled digit, such as "50 of 81 cells filled". The grid has a cell for each pair of a row and a column that the relations name, in boxes that a gap sets apart: a box's side is the square root of the count of rows, 3 for 9 rows, and a count that is no square makes the grid one box. A cell shows the digit of each fact that the relations place in it and that the view does not erase:

| Mark | Meaning |
|---|---|
| A digit in bold | A solver confirmed the fact: it is given |
| A digit in regular weight | The fact is derived |
| A small gray digit | The fact is not filled |
| ! on the cell, in the colour of a contradiction | A fact of the cell is in an error; the cell shows each of its filled digits side by side |
| ± on the cell, in the colour of a contested claim | A fact of the cell is disputed |
| A line 2 pixels wide around a digit | The fact in focus |
| A line 2 pixels wide around a cell | The cell holds a reason of the fact in focus |

A click on a digit puts the focus on its fact, and the right pane shows the fact in full. The grid then marks the cells of the facts that the focus is derived from, one step down its provenance: the reasons of each filled step that concludes it from filled reasons, or, for a step in focus, the step's own reasons. The pane of a fact in an error has the control "erase", and the pane of an erased fact the control "restore"; each is a link that changes `aside=` or `restore=` in the page's address, and keeps the focus, the moment, the trust, the named view, and the store. The facts that no cell holds, such as the Sudoku's rule, are listed under the grid with their states. The shared control of the position moves the grid through the log in `at=`: the grid after action k shows what was filled after it, in the rows and the columns that the whole log names. The grid holds no state of its own: what it draws is a function of the view and of the four relations.

The board, `/?view=board`, sorts each fact into one of five lanes, and each lane is a set of the view:

| Lane | The facts in it |
|---|---|
| Empty | Neither filled nor erased |
| Given | A solver confirmed it, and it is in no error |
| Derived | A filled step concludes it from filled reasons, no solver confirmed it, and it is in no error |
| Wrong | Filled, and in an error |
| Erased | Set aside |

The graph draws each fact as the board's card, with a line from each reason to the fact that its step concludes. The list, the breakdown, the sources, and the levels are the views of every store, in the grid's words. The pane shows the fact in focus with the steps that conclude it, the steps that it is a reason of, the conflicts that name it, its solvers, and its history.

### The maps

The view `maps`, `/?view=maps`, reads a store as maps of forecasts, one map for each key that the view trusts. A forecast is a claim without premises, and a forecast stands when it is accepted. The view was made for [the weather](29-weather.md), and it applies to a store whose statements name a forecast.

| The maps' word | In Praxis |
|---|---|
| Forecast | A claim without premises |
| Ground | A premise |
| Inference | A claim with premises and a conclusion |
| Exclusion | A NOT |
| Forecaster | A machine |
| Issued | An `accept`: a forecaster proved the forecast |
| Did not issue | A `reject`: a forecaster did not prove the forecast |
| Report | A `sign` |
| Entry | An action |
| Office | A key |
| Map | The view with one key alone trusted |
| Standing | Accepted |
| Conflict | A contradiction |
| Disputed | Contested |
| Discounted | Set aside |
| Watch list | Goals |
| On watch | Needed by the goals |
| Unsettled | Work left |
| Forecaster order | Machine order |

The maps read five named relations, which the kit for forecasts computes from a statement's bytes in `src/forecasts.rs`: `day`, `place`, `row`, `column`, and `sky` relate a statement of the form "The forecast of DAY for PLACE, at row R, column C of the map, is SKY." to each of its five parts, and relate a statement of another form to nothing. A comma that ends DAY closes the date and is no part of it, as in "The forecast of Saturday, 19 June 2027, for Millbrook, …", whose day is "Saturday, 19 June 2027". The web interface adds the five to every view that it reads, so a query names them in every view of every store: `(image (converse sky) "rain")` lists the forecasts of rain. Acceptance reads no named relation.

The page's heading counts the maps and the squares of each, such as "2 maps of 12 squares", and a line under it names each day that the relation `day` names, such as "Forecasts of Saturday, 19 June 2027.". The page draws one map for each key that the view trusts, side by side where the page has room for them and otherwise one under the other, in the order in which the control of the trust lists keys, each headed by its key as that control names it, and under them the map of the view, with every trusted key. A key's map is the view with that key alone trusted: the log, the view's machines, that key, and the claims that the view sets aside. A map has a square for each pair of a row and a column that the relations name, and a square shows its place and the sky of each forecast that the relations place in it and that the map's view accepts; a forecast to which the relations give no sky shows its number:

| Mark | Meaning |
|---|---|
| ≠ on a square of a key's map | The square's standing skies differ from its standing skies in another key's map |
| ⊥ on a square, in the colour of a contradiction | A forecast of the square is in a conflict; the square shows each of its standing skies |
| ± on a sky, in the colour of a contested claim | The forecast is disputed |
| A line 2 pixels wide around a sky | The forecast in focus, in each map that shows it |

A click on a sky puts the focus on its forecast, and the right pane shows the forecast in full, with each of its reports in its history. The pane of a forecast in a conflict has the control "discount", and the pane of a discounted forecast the control "restore"; each is a link that changes `aside=` or `restore=` in the page's address, as the grid's control does, and keeps the focus, the trust, the named view, and the store. The control of the trust adds or drops a key: with one key dropped, the page draws one key's map, and the map of the view equals it. The maps hold no state of their own: each map is a function of the log, the view's machines, one key, and the claims set aside.

The board, `/?view=board`, sorts each forecast into one of five lanes, and each lane is a set of the view:

| Lane | The forecasts in it |
|---|---|
| Unissued | Neither standing nor discounted |
| Undisputed | Standing, neither disputed nor in a conflict |
| Disputed | Standing and disputed, and in no conflict |
| In conflict | Standing, and in a conflict |
| Discounted | Set aside |

The graph draws each forecast as the board's card, with a line from each ground to the forecast that its inference concludes. The list, the breakdown, the sources, and the levels are the views of every store, in the maps' words. The pane shows the forecast in focus with the inferences that conclude it, the inferences that it is a ground of, the exclusions that name it, its forecasters, and its history.

### The text

The view `text`, `/?view=text`, reads a store as a text that changes over time, such as a law and its amendments. A part is a claim without premises, and a part is in force when it is accepted. The view was made for [the Constitution](31-constitution.md), and it applies to a store whose statements name a part and a year.

| The text's word | In Praxis |
|---|---|
| Part | A claim without premises |
| Ground | A premise |
| Inference | A claim with premises and a conclusion |
| Exclusion | A NOT |
| Record | A machine |
| Attested | An `accept`: a record proved the part |
| Did not attest | A `reject`: a record did not prove the part |
| Finding | A `sign` |
| Entry | An action |
| Clerk | A key |
| In force | Accepted |
| Conflict | A contradiction |
| Disputed | Contested |
| Superseded | Set aside |
| Agenda | Goals |
| On the agenda | Needed by the goals |
| Pending | Work left |
| Record order | Machine order |

The text reads two named relations, which the kit for parts computes from a statement's bytes in `src/parts.rs`: `part` and `year` relate a statement of the form "PART (YEAR): TEXT", where YEAR is four digits, to PART and to YEAR, and relate a statement of another form to nothing. PART is the text before the first " (" that four digits and "): " follow, and neither PART nor TEXT is empty. The web interface adds the two to every view that it reads, so a query names them in every view of every store: `(image (converse year) "1933")` lists the parts of 1933. Acceptance reads no named relation.

The page's heading counts the parts in force of the parts that the log contains, such as "11 of 17 parts in force". Each statement that the relations name is a paragraph, in the log's order, under its part's name and year, and the paragraph is the statement's TEXT:

| Mark | Meaning |
|---|---|
| Words in full | The part is in force |
| Struck-through words and ⊖ superseded | The view sets the part aside; a line "with …" under it names each part in force that shares an exclusion with it |
| Gray words and ○ not in force | The part is neither in force nor superseded |
| ⊥ in a conflict, in the colour of a contradiction | The part is in a conflict; a line "with …" under it names the parts that the conflict joins it to |
| ± disputed, in the colour of a contested claim | The part is contested |
| A line 2 pixels wide around a part | The part in focus |

Under the heading, a slider moves through the log in `at=`. It is a row of links, one for each year that the relation `year` names, each named by its year, and the year of the page's position is in bold. The stop of a year is the last action before the first action on a statement of a later year, and the stop of the last year is the log's end; a store whose statements name no year has one stop, "the log's end". The text at a stop shows the parts that the log contains there, in force or not as they were after that action. Beside the slider, the row "superseded" chooses between "the view's", the address with no `aside=` and no `restore=`, and "none", the address with `restore=` for each claim that the named view sets aside; each keeps the position in the log, the trust, the goals, and the focus.

A click on a part puts the focus on it, and the right pane shows the part in full. The pane of a part in a conflict has the control "supersede", and the pane of a superseded part the control "restore"; each is a link that changes `aside=` or `restore=` in the page's address, as the grid's control does, and keeps the focus, the moment, the trust, the named view, and the store. The claims without premises that the relations do not name are listed under the text, under "Parts outside the text", with their states. The text holds no state of its own: what it draws is a function of the log up to the position, the view's trust, and the claims set aside.

The board, `/?view=board`, sorts each part into one of four lanes, and each lane is a set of the view:

| Lane | The parts in it |
|---|---|
| Not in force | Neither in force nor superseded |
| In force | In force, and in no conflict |
| In conflict | In force, and in a conflict |
| Superseded | Set aside |

The graph draws each part as the board's card, with a line from each ground to the part that its inference concludes. The list, the breakdown, the sources, and the levels are the views of every store, in the text's words. The pane shows the part in focus with the inferences that conclude it, the inferences that it is a ground of, the exclusions that name it, its records, and its history.

### The timeline

The view `timeline`, `/?view=timeline`, reads a store as lives on an axis of years and what each rests on. A composer is a statement that the relations `born` and `died` name, and an attribution is a statement that the relation `by` names. The view was made for [the music history](33-music.md), and it applies to a store whose statements name a composer.

| The timeline's word | In Praxis |
|---|---|
| Composer | A statement that the relations `born` and `died` name |
| Attribution | A statement that the relation `by` names |
| Rests on | A composer rests on each premise of a claim with premises that concludes it, and on all that each premise rests on |
| Before | A composer that the composer in focus rests on |
| After | A composer that rests on the composer in focus |
| Faint | A composer that neither rests on the composer in focus nor is rested on by it |

The view says SPEC's word for every other term: a claim, a premise, a claim with premises, a NOT, a machine, a key, accepted, contested, a contradiction, set aside, the goals, needed, work left, and the machine order.

The timeline reads four named relations, which the kit for composers computes from a statement's bytes in `src/composers.rs`: `composer`, `born`, and `died` relate a statement of the form "NAME (BORN-DIED) is a composer of the Western tradition.", where BORN and DIED are four digits each, to NAME, to BORN, and to DIED, and `by` relates a statement that ends " is by NAME." to NAME, the text after the last " is by ". Each relates a statement of another form to nothing. The web interface adds the four to every view that it reads, so a query names them in every view of every store: `(image (converse by) "Joseph Haydn")` lists the attributions to Joseph Haydn. Acceptance reads no named relation.

The page's heading counts the composers accepted and the attributions contested, such as "15 of 15 composers accepted, 3 of 4 attributions contested". Under the heading an axis of years runs from the earliest birth to the latest death, and under the axis each composer has a row, in the order of birth: its name, its two years, and a bar from the birth to the death at the axis's scale. Each attribution to the composer's name is listed under the row, with its state. The claims without premises that no row draws, which are those that the relations do not name and an attribution to a name that no composer has, are listed under the timeline, under "Claims without premises outside the timeline", with their states.

| Mark | Meaning |
|---|---|
| ✓ accepted, and words in full | The composer or the attribution is accepted |
| ○ not accepted, and gray words | It is neither accepted nor set aside |
| ⊖ set aside, and struck-through words | The view sets it aside |
| ± contested, in the colour of a contested claim | It is contested |
| ⊥ in a contradiction, in the colour of a contradiction | It is in a contradiction |
| before | The composer in focus rests on this composer |
| after | This composer rests on the composer in focus |
| A faint row | The composer is neither before nor after the composer in focus |
| A line 2 pixels wide around a row | The composer in focus |

A click on a composer's name loads the timeline rooted at that composer, by the address parameter `focus=`. The heading then names the root, such as "Ludwig van Beethoven rests on 5 composers, and 7 rest on Ludwig van Beethoven", and the counts move to a line under it; each other composer is marked before or after, or drawn faint; and the row of the composer in focus names each direct premise and each direct conclusion with the claim through which it rests, in the lines "rests directly on …" and "rested on directly by …". The timeline reads what a composer rests on from the store's claims with premises, accepted or not, by the queries `(image (closure (union (converse conclusion) premise)) "px-N")` for before and `(image (closure (union (converse premise) conclusion)) "px-N")` for after. A click on an attribution, on a claim with premises, or on a claim in the right pane shows that claim in the pane and keeps the root. The pane is the raw pane; the pane of a composer has the control "set aside", and the pane of a composer set aside the control "restore", each a link that changes `aside=` or `restore=` in the page's address, as the grid's control does, and keeps the focus, the trust, the named view, and the store. The timeline holds no state of its own: what it draws is a function of the view of the page's address and of the four relations.

The list, the sources, the graph, the board, the breakdown, and the levels are the views of every store, in SPEC's words, and every page ends with the list of the timeline's words. The view's sheet only arranges: the bar's fill, the axis's line, and a faint row are rules of the web interface's own sheet.

### The design

The view `design`, `/?view=design`, reads a store as a what-if board of the parts of a design. A part is a statement that the relation `slot` names, a design is the view that sets aside every part but one in each slot, and a limit is a claim without premises, no part, that shares a NOT with a part. The view was made for [the drone](34-drone.md), and it applies to a store whose statements name a part of a design.

| The board's word | In Praxis |
|---|---|
| Part | A statement that the relation `slot` names |
| Slot | A value of the relation `slot`, drawn as a column of parts |
| Design | The view that sets aside every part but one in each slot |
| Choose | Restore a part and set aside every other part of its slot |
| Limit | A claim without premises, no part, that shares a NOT with a part |
| Filled | Said of a slot: one of its parts is accepted |
| Reached | Said of a goal: it is accepted |
| Faint | Said of a part: the view sets it aside |

The view says SPEC's word for every other term: a claim, a premise, a claim with premises, a NOT, a machine, a key, accepted, contested, a contradiction, set aside, the goals, needed, work left, and the machine order.

The board reads four named relations, which the kit for parts of a design computes from a statement's bytes in `src/designs.rs`: `slot`, `option`, `mass`, and `cost` relate a statement of the form "The SLOT is the OPTION: MASS g, COST dollars.", or the same with "are" for "is", to SLOT, to OPTION, to MASS, and to COST, and relate a statement of another form to nothing. MASS and COST are digits, with an optional fraction after a point. The web interface adds the four to every view that it reads, so a query names them in every view of every store: `(image (converse slot) "battery")` lists the parts of the slot battery. Acceptance reads no named relation.

The page's heading counts the slots filled, the goals reached, and the statements in a contradiction, such as "3 of 3 slots filled, 1 of 2 goals reached, 4 statements in a contradiction", or "no statement in a contradiction". Under the heading the board draws a column for each slot that the relation `slot` names, in the log's order, and in the column a card for each part: its number, its option, its mass, and its cost. The columns wrap to the width of the page, so the board fits a window 1,000 points wide without a horizontal scroll. Under the columns the board lists the limits, under them the goals of the view, and under them, under "Claims without premises outside the board", each claim without premises that is no part, no limit, and no goal.

| Mark | Meaning |
|---|---|
| ✓ accepted, and a card or words in full | The part, the limit, or the goal is accepted |
| ○ not accepted, and gray words | It is neither accepted nor set aside |
| ⊖ set aside, and a faint card with a dashed outline, or struck-through words | The view sets it aside |
| ⊥ in a contradiction, in the colour of a contradiction | It is in a contradiction; under a limit, a line "in a contradiction with …" names the parts that share an accepted NOT with it |
| ± contested, in the colour of a contested claim | It is contested |
| A line "derived by … from …" | Under an accepted goal, each accepted step that concludes it from accepted premises |
| A line 2 pixels wide around a card | The claim in focus |

The card of a part that the view sets aside, or that shares its slot with another part that the view does not set aside, has the control "choose", which restores the part and sets aside every other part of its slot. Each limit has the control "set aside", or "restore" when the view sets it aside. Each control is a link that changes `aside=` and `restore=` in the page's address and keeps the rest of the address: the trust, the goals, the focus, the named view, and the store. On a page whose address sets claims aside or restores them, the link "back to the claims that the named view … sets aside" returns to the address without that change. A click on a card, a limit, or a goal puts the focus on its claim, and the right pane shows the claim in full, as every view shows it. The board holds no state of its own: what it draws is the core's view of the page's address and the four relations, and it adds no mass and no cost, because the NOTs that a machine proved carry the limits.

The list, the sources, the graph, the board of the work, the breakdown, and the levels are the views of every store, in SPEC's words, and every page ends with the list of the board's words.

## When the store changes

Each page requests the log's last actions from the server once a second. When they change, every view but the graph loads again, and the graph draws the change in place, while its slider is at the last action.
