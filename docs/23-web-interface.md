# The web interface

`praxis wui` serves a store to a web browser on this computer, and only reads: it writes no action to the log and changes no named view. Each page reads the store in one named view, and a change of trust, of the claims set aside, or of the goals that you make on a page lasts only in that page's address. The pages are a list of claims, a map of the whole graph through the log's history, a board of the work, the sources and their propositions, and the counts of a level. Every page but the last has two panes: its own drawing of the claims on the left, and on the right the claim in focus, in full. In the theme `tracker`, chosen at the top of each page, the same pages are a tracker's, in a tracker's words, each beside the ticket in focus. Each page reads the store again within a second of a change.

The header of every page links to the six renderings: the list, the sources, the graph, the board, the breakdown, and the levels. The list is the page of claims, and the board is the page of the work. A click on a claim stays on its page and puts the focus on the claim. Three links lead from one page to another:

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
| `--page TARGET` | Prints the page at TARGET, such as `/log?focus=px-3` or `/?store=tracker&theme=tracker`, and serves nothing; exits 1 when the page, the store, or the theme does not exist |
| `--site DIR` | Writes the pages of every store to DIR as files, and serves nothing; [A static site](#a-static-site) describes the files |
| `--view NAME` or `--view FILE` | Shows a page whose address names no named view in the view passed; a value with a `/`, such as `./view`, is the view's file, with a line `machine <hash>` for each machine, `key <id>` for each key, `aside <id>` for each claim set aside, `goal <id>` for each goal, and `order <hash>` for each machine of the machine order, and the pages name the view by the file's name; one `--view` applies to every store, one `--view` for each `--store` gives each store its own view, the first `--view` to the first `--store`, the second to the second, and so on, and any other count of `--view` makes the command exit 1 |

`praxis wui` prints one line for each store, such as `praxis wui: /Users/you/project at http://127.0.0.1:52817/` for the first and `…/?store=tracker` for another, and serves until you stop it with `Ctrl-C`. Open an address in a browser. One server serves every store at one port, so a change of store or of theme needs no restart. The interface answers only a request to `127.0.0.1` or `localhost` at that port.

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

`praxis wui` prints one line for each store in each theme, such as `praxis wui: tracker in the theme tracker: 70 pages`, and writes these files:

- `site/index.html` lists the stores. Its `Praxis` link leads to the folder that contains `site`, so a larger site that contains `site` as a folder is one step away.
- `site/project/` and `site/tracker/` each contain one store's pages: the claims, the sources, the graph, the work, and a page for each source and each query that a page links to. The folder `pane/` in each contains one file for each claim, the claim in full, which every page shows in its right pane when its address names the claim, as in `log/?focus=px-3`.
- `site/wui/` contains the program that pans and zooms the graph in the browser.

Each page names its store by the store's folder name. Two stores whose folders have one name are each named by the shortest end of the path that tells them apart, such as `work/tracker` and `samples/tracker`, and the site's folder for such a store has `_2f` in place of the `/`. Every link in a page is relative, so the site works at any address. To add a store, add a `--store` and run the command again; to update the site after a store changes, run the same command again. A run replaces a `site` that an earlier run wrote, and refuses a folder that it did not write.

The pages of a static site have no search box, no row of named views, no panel of trust, no levels, and no step through the log but the slider of the theme `text`, no change of trust but the row of the theme `schools`, and they mark nothing as yours. Each store is written in every theme: its folder holds the raw pages, and a folder inside it for each other theme, such as `tracker/`, holds that theme's pages. The row of themes links one to the other.

The theme `checklist` is written with its controls. Its folder holds the checklist in the view's file and the checklist at each address that its controls reach within two changes of the view's file, each change one item crossed out or restored: `restore/px-2/` restores px-2, and `aside/px-9/restore/px-2/` restores px-2 and crosses out px-9. Each such address has its own folder `pane/`, with a pane of each claim in that address's view, and its page draws no control that would make a third change. A store of n items has 1 + n + n(n − 1)/2 such addresses: the picnic, with 17 items and 26 claims, has 154, and its checklist is 4,214 pages. A written checklist holds at most 5,000 pages of its own, a page and a pane of each claim at each address: when the addresses within two changes would hold more, the controls reach the addresses within one change, or none. The Sudoku's 83 items would reach 3,487 addresses within two changes and 84 within one, so its checklist is written in the view's file alone, in 361 pages. A link from such a page to another rendering, theme, or store, or to a query, leads to that page in the view's file.

The theme `grid` is written with the control of its pane. Its folder holds the grid in the view's file and, for each claim that the view's file puts in a contradiction or sets aside, the grid at the address of that one change: `aside/px-83/` sets px-83 aside. Each such address has its own folder `pane/`, with a pane of each claim in that address's view, and a pane there draws no control that would make a second change. A written grid has no slider. The Sudoku's view file puts four claims in a contradiction, so its grid is 5 addresses and 894 pages.

The theme `maps` is written as the theme `grid` is: its folder holds the maps in the view's file and, for each claim that the view's file puts in a contradiction or sets aside, the maps at the address of that one change, such as `aside/px-13/`, each address with its own folder `pane/`, and a pane there draws no control that would make a second change. The page in the view's file draws a map for each key that the view's file trusts. The weather's view file puts eight claims in a contradiction, so its maps are 9 addresses and 260 pages.

The theme `text` is written with its slider and the control beside it. Its folder holds the text at each stop of the slider, in the view's file and with nothing set aside, such as `at/14/` and `restore/px-17_2cpx-2_2cpx-3_2cpx-4_2cpx-5_2cpx-6/at/14/`, so the slider and the control are links between written pages, and each of the two has its own folder `pane/` with a pane of each claim at the log's end. As the theme `grid` is written, the folder also holds the text at the log's end at the address of each single change that a pane's control makes in the view's file, each address with its own folder `pane/`; a pane there draws no control that would make a second change, and the slider of such a page leads to the years in the view's file. The Constitution's 10 years are 20 pages of text, and its text is 267 pages.

The theme `schools` is written with its row of schools. Its folder holds the argument in the view's file, with each school that the view's file trusts dropped, and with each school alone, so the row's controls are links between written pages, and a control that leads to a trust with no written page is drawn without a link. The argument at a change of trust is in the folder `drop/HASH/`, `add/HASH/`, or `drop/HASH/add/HASH/` of the theme's folder, where HASH is the SHA-256 of the parameter's value, because the value names each machine by its 64-digit hash. The panes are written in the view's file alone, and a link from the argument at another trust to another rendering, theme, or store leads to that page in the view's file. A store of s schools has at most 1 + 2s pages of argument, so its folder holds at most its pages of the theme `raw` and 2s more. The schools' 3 schools are 7 pages of argument, and its argument is 107 pages.

The theme `timeline` is written with the links of its composers and the control of its pane. Its folder holds the timeline in the view's file, the timeline rooted at each composer in the folder `root/px-N/`, and the timeline at the address of each single change that a pane's control makes in the view's file, such as `aside/px-6/`, so a click on a composer and the control are links between written pages. A written timeline at a change is rooted at the composer that the change sets aside or restores, a click on a composer there shows it in the pane, and a pane there draws no control that would make a second change. Each change has its own folder `pane/`, with a pane of each claim in that address's view, and the rooted timelines share the panes of the view's file. A written timeline holds at most 5,000 pages of its own, (1 + c)(1 + n) + c for a store of c composers and n claims; a store whose timeline would hold more is written in the view's file alone, where a click on a composer shows it in the pane. The music history's 15 composers are 31 pages of timeline, and its timeline is 885 pages.

The theme `design` is written with its controls. Its folder holds the board in the view's file and the board at each address that its controls reach from it: each choice of one part in every slot, with each subset of the limits set aside, such as `aside/px-1/restore/px-2/`, so every control is a link between written pages. A slot in which the view's file does not set aside every part but one counts the view file's own setting among its choices. A store whose board would reach more than 64 addresses has the board of the view's file and the board at the address of each of its controls, and a control there that would make a second change is drawn without a link. The panes are written in the view's file alone, so the right pane beside a board at another address shows a claim as the view's file reads it, and the page says so. A store's theme `design` holds at most its pages of the theme `raw` and one page for each written board but the board of the view's file. The drone's 8 designs with 4 settings of its 2 limits are 32 pages of board, and its theme `design` is 134 pages.

In a clone of Praxis's own repository, `make site` writes `target/site`: these documents as pages under `docs/`, the specification under `SPEC/`, and the example stores under `stores/`, each store in its own view. The program `site` in the folder `site/` renders each markdown file. The script `examples/make FOLDER` writes each folder `examples/NAME` as the store `FOLDER/NAME`, with the store's view's file `FOLDER/NAME/view` beside it, and makes the two keys that sign the stores' actions, `FOLDER/key` and `FOLDER/other`. Each view trusts its store's machines and both keys. The script runs the `praxis` that `PATH` finds, and `make site` runs it into `target/examples` with the `praxis` that it built:

```sh
make site
```

To add an example store, add a folder to `examples/` that holds the store's machines and a file `claims`, in the format that `examples/make` prints when you run it with no FOLDER. `make site` publishes every folder of `examples/`.

## The header

Every page has the same header. It has a row of choices for each of four things, and each row marks the one that is on with ◉. Click another choice in a row to change that one thing; the other three stay as they are.

| Row | Its choices | In a page's address |
|---|---|---|
| store | Each store that the command names | `store=NAME`, the store's folder name, or the shortest end of its path that tells it from another store of that name |
| theme | `raw`, `tracker`, `argument`, `changes`, `checklist`, `grid`, `maps`, `text`, `schools`, `timeline`, and `design` | `theme=NAME` |
| rendering | The list `/`, the sources `/source`, the graph `/log`, the board `/work`, the breakdown `/breakdown`, and the levels `/levels`, each drawn by every theme | The path, such as `/work` |
| named view | The files in `~/.config/praxis/views/`, and `default` | `view=NAME` |

- A page whose address names no store shows the first one, and a page whose address names no theme shows the theme `raw`.
- When the command names one store, the header shows the store's folder in place of the row.
- The store, the theme, and the rendering are independent: any three make a page. A choice of another store keeps the theme and the rendering, and a choice of another theme keeps the store, the rendering, and the trust, the claims set aside, and the goals that the address changes.
- A choice of another store keeps a named view that you chose in the row of named views, and otherwise shows that store in the view that `--view` gave it.
- A choice of another theme, rendering, or named view keeps [the focus](#the-focus), and a choice of another store drops it, since a claim's number is one store's own.
- A choice in a row loads a whole page. A click on a claim changes the right pane in place.
- A page whose trust you changed shows "trust changed" in the row of named views, and a page whose address changes the claims set aside or the goals shows "view changed".
- Type in the search box to find claims by their words. The box shows up to 8 claims as you type; press `↑` and `↓` to choose one, `Enter` to open it, and `Esc` to clear the box. Press `/` on any page to move to the search box.

## The focus

The focus is the one claim that a page shows in full. Click a claim on any page to put the focus on it: the page stays as it is, marks the claim with a line 2 pixels wide, and shows the claim in the right pane. The address records the focus as `focus=px-N`, so the browser's back button returns to the claim before.

The right pane describes the claim in focus:

- Its words, or, for a claim with premises, "X and Y imply Z", and for a NOT, "X … cannot all be true".
- Its state: whether it is accepted, set aside, contested, in a contradiction, a goal, or work left; the machines that proved it and that did not; the claims that it is derived from; the claims that put it in a contradiction; and, while it is not accepted, up to 6 lines of what it still needs, such as a machine of the named view that proves it, or a claim with premises whose premises are accepted.
- Its linked claims, in groups, each group with a link to the same group as a query on the claims page. When more than 8 claims of one group are not accepted, the pane folds them under "and N not accepted"; click that line to show them. A click on a linked claim puts the focus on it.
- Its machines: each machine of the named view that signed a run on it, marked ✓ proved, ✗ not proved, or ± proved under one key and not under another. A click on a machine lists the claims that the machine signed.
- Its history: each action that names it, linked to the graph at the moment of that action. An action that does not count in the named view is marked so.
- Its details: its number, when it was written, and its id.
- For a document that was ingested, a link "Read px-N as a source".

## The pages

### Claims

The claims page, `/`, lists the claims that have no premises and that the named view does not set aside: each claim's label, its state, and its words. Type a query in [SPEC's grammar](../SPEC.md#grammar) in the box at the top, such as `(intersect goals contested)`; the page searches text that is not a query as words. Click a chip under the box to narrow the list to one set: accepted, not accepted, contested, contradiction, goals, work left, set aside, or another set of a view, each shown with its count. Press `↑` and `↓`, or `j` and `k`, to move through the list, and `Enter` to put the focus on the claim. Click "oldest first" to reverse the list. A query can also name the relations `row`, `column`, and `digit` that [the grid](#the-grid) reads, and `day`, `place`, and `sky` that [the maps](#the-maps) read with `row` and `column`, and `part` and `year` that [the text](#the-text) reads, and `composer`, `born`, `died`, and `by` that [the timeline](#the-timeline) reads, and `slot`, `option`, `mass`, and `cost` that [the design](#the-design) reads, and the page lists a member of an answer that is no claim and no machine, such as a row's number or a sky, as a value.

### The graph

The graph page, `/log`, draws every claim of the store at one place, which the claim's premises and conclusions set and which no click changes. A claim without premises is the card that the work page draws, and a claim with premises is a small mark, ⇒ or ⊥. A click on a claim puts the focus on it and moves the view to it over about a second, at the zoom that you set; no claim moves. The page also moves through the log's history: at action k of N, the map shows the claims written by action k, and the right pane shows, under the claim in focus, action k, its key, whether it counts in the named view, what it changed from action k − 1, and the 6 actions on each side. Claims with premises over the same claims are drawn as one mark, such as `⇒⇒⊥`, which opens when you point at it. The tiles above the map count the claims of each set; click a tile to light that set's claims on the map. The key at the foot of the right pane explains the marks.

### The work

The work page, `/work`, shows the work that the named view asks for, as [the loop of work](07-working.md) reads it. A list at the top of the page has four rows:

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

The sources page, `/source`, lists each document that was [ingested](09-ingest.md), with a count of its propositions. The page of a source, `/source/px-N`, shows the document's text on the left and its propositions on the right: how many are accepted and how many are in a contradiction, whether a machine proved that the propositions state all that the document states, and for each proposition, whether a machine proved that the document states it and the NOTs that it is a premise of. A NOT that is accepted or in a contradiction is listed, and the others are counted in one line. The link "on the map" opens the graph with the focus on the source.

### Levels

The levels page, `/levels`, counts for each chosen level k the sets of k claims that lack their claims with premises, and shows the command that writes them. Choose levels with the checkboxes, or type another. [Levels and strategies](15-levels-and-strategies.md) explains levels.

## Trust on one page

The trust panel, on the claims page and on the graph page, lists each machine and each key that the named view, another named view, or the log names. Click one to trust it or stop trusting it on this page: the address records the change, as `add=` and `drop=`, and the named view's file stays as it was. The panel then lists the claims that the change of trust made accepted, not accepted, in a contradiction, or out of one, against the same address with the named view's trust, with the cause of each. Click a button with `+` and another named view's name to add that view's members, or "back to the named view" to remove every change of trust. To change a named view itself, run `praxis trust`, or press `T` in [the terminal interface](22-terminal-interface.md#writing-from-the-interface). [The schools](#the-schools) draws a row of the schools above its list, whose controls change `drop=` and `add=` one school at a time.

## Claims set aside and goals on one page

A page's address names a change to the claims that the named view sets aside and to its goals, in the form of the trust panel's `add=` and `drop=`: one parameter adds claims to the named view's set, and one removes claims from it. Each takes a list of claims by number, joined by commas, such as `aside=px-9,px-11`.

| Parameter | Change on the page | The same change to the named view's file |
|---|---|---|
| `aside=` | Sets the claims aside | `praxis aside <claim>...` |
| `restore=` | Restores claims that the named view sets aside | `praxis aside --remove <claim>...` |
| `goal=` | Adds the claims to the goals | `praxis goal <claim>...` |
| `ungoal=` | Removes the claims from the goals | `praxis goal --remove <claim>...` |

The MCP server's tool `trust` names the first two changes `aside` and `restore`. The parameters hold on every page of every theme: the drawings, the counts, the pane, and the trust panel read the changed view. A choice of another theme, rendering, or focus keeps them, as it keeps `add=` and `drop=`, and a choice of another store or named view drops both; the levels page, which reads no acceptance, keeps neither. The row of named views shows "view changed", and the named view's file stays as it was. [The checklist](#the-checklist) draws a link on each item that sets the item aside or restores it, [the grid](#the-grid) draws one in the pane of a fact in an error or erased, [the maps](#the-maps) draw one in the pane of a forecast in a conflict or discounted, [the text](#the-text) draws one in the pane of a part in a conflict or superseded, and beside its slider a row that restores every claim that the named view sets aside, [the timeline](#the-timeline) draws one in the pane of each composer, and [the design](#the-design) draws one on each limit and "choose" on the card of a part, which restores the part and sets aside every other part of its slot.

## Moving through time

The graph page has a slider under the map, from the first action to the last. Drag the slider, press `←` or `→`, or press ▶ to play the actions in order; the map and the right pane show the store as it was at that action. A click on a claim keeps the moment, and the address records it as `at=`. [The grid](#the-grid) has the same slider under the grid, with no ▶: move the slider and press "show", or press a step, and the grid and the right pane show the store after that action. [The text](#the-text) has a slider of its own under its heading, a row of links with a stop for each year: a click on a year shows the text after that year's last action.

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

## Themes

A theme shows a store in the renderings and the words of one kind of use. The themes are `raw`, the pages that this document describes first, `tracker`, `argument`, `changes`, `checklist`, `grid`, `maps`, `text`, `schools`, `timeline`, and `design`. The header's row of themes changes the theme with one click, and an address names its theme as `theme=NAME`. A theme chooses which renderings exist, what each lists, and how each is arranged. The type, the spacing, the lines, and the colours are the web interface's own in every theme, and each colour keeps its meaning. A store has no theme of its own: the same store is served in any theme.

Each page of a theme ends with a list of the theme's words. The list shows, for each word, the word of [SPEC](../SPEC.md#terms) or the set that it stands for, and for a set, the query that defines it. Each theme has its own word for each of the named view's choices and for the sets of the work:

| SPEC's word | raw | tracker | argument | changes | checklist | grid | maps | text | schools | timeline | design |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Set aside | set aside | closed | struck | dropped | crossed out | erased | discounted | superseded | set aside | set aside | set aside |
| Goals | goals | milestones | theses | targets | aims | objectives | watch list | agenda | goals | goals | goals |
| Needed | needed | in scope | at issue | in scope | required | in play | on watch | on the agenda | needed | needed | needed |
| Work left | work left | backlog | unresolved | to check | outstanding | unsolved | unsettled | pending | work left | work left | work left |
| Machine order | machine order | assignee order | order of reviewers | check order | checker order | solver order | forecaster order | record order | machine order | machine order | machine order |

A count of claims on a page of a theme, such as the board's count of the claims that the goals need or the heading of a list, names the claims in the theme's word for a claim without premises, as in "6 tickets", when no claim counted has premises, and names them claims otherwise, as in "9 claims". Where the lists of a theme name no word for a SPEC term, such as an action, a key, or a `sign`, the theme says SPEC's word.

### The tracker

To read a store as a tracker of work, choose the theme `tracker` at the top of a page. A ticket is a claim without premises that the named view does not set aside. The tracker draws no claim with premises: such a claim appears as the tickets that its conclusion depends on.

| The tracker's word | In Praxis |
|---|---|
| Ticket | A claim without premises that the named view does not set aside |
| Depends on | A premise of a claim that concludes the ticket |
| Needed for | The conclusion of a claim that names the ticket as a premise |
| Assignee | A machine |
| Signed off | An `accept`: an assignee proved the ticket |
| Sent back | A `reject`: an assignee did not prove the ticket |
| Confirmed | Accepted, said of a claim with premises |
| Conflict | In a contradiction |
| Disputed | Contested |
| Closed | Set aside |
| Milestones | Goals |
| In scope | Needed by the goals |
| Backlog | Work left |
| Assignee order | Machine order |

The tracker draws the same renderings in its own words. The list, `/`, lists the tickets, and its search box finds tickets by their words. The sources and the levels are the pages with no theme, beside the tracker's pane. The board, `/work`, sorts each ticket into one of five lanes, and each lane is a set of the view:

| Lane | The tickets in it |
|---|---|
| Blocked | Neither done nor failed, and concluded by a claim with premises of which a premise is neither done nor closed |
| To do | Not done, and in no other lane |
| In progress | In the backlog, and neither blocked nor failed |
| Failed | An assignee sent the ticket back, and none signed it off |
| Done | Accepted |

A closed ticket is in no lane: the tile `closed` lists the closed tickets. A card on the board shows the assignees that signed the ticket off or sent it back, each marked ✓ signed off or ✗ sent back, and the tickets that block it. Above the lanes, the board lists the milestones, the counts of the claims in scope and in the backlog, and the assignee order.

The breakdown, `/breakdown`, lists each ticket above the tickets that it depends on, from the tickets that nothing needs down to the tickets that depend on nothing. Where a ticket has several claims that conclude it, the breakdown lists the premises of each under a line "Done when all of these are done".

The board, the breakdown, and the graph show the same tickets in three arrangements. The graph, `/log`, draws each ticket once, as the card that the board draws, under the tickets that it depends on, so the work reads from the top down toward the ticket that nothing else needs. Each ticket is at the place that it has on the graph page with no theme, and [the map moves](#moving-on-a-map) in the same way. A line runs from each ticket to the ticket that depends on it. A line is green from a ticket that is done, red from a ticket that failed, and gray otherwise. The slider under the graph shows the tickets after any number of the log's actions, as it does with no theme. A claim has no time in it, so the graph orders tickets by what depends on what and draws no dates.

A click on a ticket in any of the three puts [the focus](#the-focus) on it and keeps the rendering. The right pane shows the ticket in focus: its whole statement, its assignees, what it still needs before it is done, the tickets that it depends on and that it is needed for, its conflicts, and its history, in which an action that does not count in the named view is marked so.

A static site, written by the command of [A static site](#a-static-site), contains every store in the tracker's theme too, in the folder `tracker/` of the store's folder. On a static site, the row of stores links to the same rendering of another store in the same theme.

### The argument

To read a store as an argument, such as a design document, a decision, or a body of doctrine, choose the theme `argument` at the top of a page. A point is a claim without premises that the named view does not set aside, an argument is a claim with premises and a conclusion, and its premises are its reasons. The graph draws each argument as a mark ⇒ and each incompatibility as a mark ⊥ between the points that it joins, as the pages with no theme do.

| The argument's word | In Praxis |
|---|---|
| Point | A claim without premises that the named view does not set aside |
| Reason | A premise |
| Argument | A claim with premises and a conclusion |
| Incompatibility | A NOT |
| Reviewer | A machine |
| Upheld | An `accept`: a reviewer proved the point |
| Established | Accepted |
| Inconsistent | In a contradiction |
| Disputed | Contested |
| Struck | Set aside |
| Theses | Goals |
| At issue | Needed by the goals |
| Unresolved | Work left |
| Order of reviewers | Machine order |

The board, `/work`, sorts each point into one of five lanes:

| Lane | The points in it |
|---|---|
| Asserted | No argument concludes the point, and no reviewer upheld it |
| Argued | An argument concludes the point, and the point is not established |
| Overruled | A reviewer did not uphold the point, and none upheld it |
| Established | Accepted, and in no contradiction |
| Inconsistent | In a contradiction |

A struck point is in no lane, and the pane marks it "Struck". The pane shows the point in focus with the arguments for it, the arguments in which it is a reason, the incompatibilities that name it, its reviewers, what it still needs before it is established, and its history. An argument in focus shows its reasons and its point.

### The changes

To read a store as a record of changes, such as a build, a deploy, or a release, choose the theme `changes` at the top of a page. An item is a claim without premises, and the theme shows an item that the named view sets aside as dropped. The graph draws each gate as lines from its inputs to the item that it gives, as the tracker does, and the panel under the graph lists what each event made worse: the items no longer verified and the items newly in a conflict.

| The changes' word | In Praxis |
|---|---|
| Item | A claim without premises |
| Dropped | Set aside |
| Targets | Goals |
| In scope | Needed by the goals |
| To check | Work left |
| Check order | Machine order |
| Gate | A claim with premises and a conclusion |
| Conflict check | A NOT |
| Check | A machine |
| Passed | An `accept`: a check proved the item |
| Failed | A `reject`: a check did not prove the item |
| Verified | Accepted |

The board, `/work`, sorts each item into one of five lanes:

| Lane | The items in it |
|---|---|
| Pending | Not verified, failed, in a conflict, or dropped |
| Failed | A check failed the item, and none passed it |
| Verified | Accepted, and in no contradiction |
| In a conflict | In a contradiction |
| Dropped | Set aside |

The pane shows the item in focus with the items that it is built from and that it goes into, the conflict checks that name it, its checks, what it still needs before it is verified, and its history.

### The checklist

To read a store as a checklist, choose the theme `checklist` at the top of a page. An item is a claim without premises, and an item is checked when it is accepted. The theme was made for [the picnic](27-picnic.md), and it serves any store.

| The checklist's word | In Praxis |
|---|---|
| Item | A claim without premises |
| Condition | A premise |
| Rule | A claim with premises and a conclusion |
| Exclusion | A NOT |
| Checker | A machine |
| Ticked | An `accept`: a checker proved the item |
| Did not tick | A `reject`: a checker did not prove the item |
| Mark | A `sign` |
| Checked | Accepted |
| Clash | A contradiction |
| Disputed | Contested |
| Crossed out | Set aside |
| Aims | Goals |
| Required | Needed by the goals |
| Outstanding | Work left |
| Checker order | Machine order |

The list, `/`, is the checklist. Its heading counts the checked items of all items, such as "13 of 17 items checked". The aims come first, each with its state, and then every item in creation order, the items that the view sets aside among them. Each item has a box, its number, and its statement:

| Mark | Meaning |
|---|---|
| A checked box | The item is accepted |
| An empty box and gray words | The item is not accepted |
| Struck-through words | The view sets the item aside |
| ! clashing | The item is in a contradiction, in the colour of a contradiction |
| ± disputed | The item is contested, in the colour of a contested claim |
| A line "follows from" | The item is derived: the line names the conditions of each rule that derives it, each a link that puts the focus on that item |

Each item has one control, a link: "cross out" on an item that the view does not set aside, and "restore" on an item that it does. The link changes `aside=` or `restore=` in the page's address and keeps the rest of the address: the trust, the goals, the focus, the named view, and the store stay the header's, the trust panel's, and the pane's. On a page whose address crosses out or restores an item, a summary under the heading lists what that change makes worse and better against the same address without it, from the core's `diff` in both directions: the items no longer checked, newly in a clash, newly checked, and no longer in a clash. A link under the summary returns to the address without the change. The checklist holds no state of its own and reads no statement's words: what it draws is a function of the view alone.

The board, `/work`, sorts each item into one of four lanes, and each lane is a set of the view:

| Lane | The items in it |
|---|---|
| Unchecked | Neither checked nor crossed out |
| Checked | Checked, and in no clash |
| Clashing | Checked, and in a clash |
| Crossed out | Set aside |

The graph draws each item as the board's card, with a line from each condition to the item that its rule concludes, as the tracker's graph does. The breakdown, the sources, the levels, and a search or a query are the pages of the theme `raw`, in the checklist's words. The pane shows the item in focus with the rules that conclude it, the rules that it is a condition of, the exclusions that name it, its checkers, and its history.

### The grid

To read a store as a puzzle's grid, choose the theme `grid` at the top of a page. A fact is a claim without premises, and a fact is filled when it is accepted. The theme was made for [the Sudoku](28-sudoku.md), and it serves any store: a store whose statements name no cell has a grid of no cells, and lists each fact under it.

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

The grid reads three named relations, which the kit for cells computes from a statement's bytes in `src/cells.rs`: `row`, `column`, and `digit` relate a statement of the form "The cell at row R, column C of the puzzle holds D." to R, to C, and to D, and relate a statement of another form to nothing. A view carries the named relations that an interface adds beside the core's four, and the web interface adds these three to every view that it reads, so a query names them on every page of every theme as it names `premise`: `(image (converse row) "3")` lists the facts of row 3. A member of a named relation that is no claim, such as a row's number, is a member of a query's answer as a machine is: `(image row "px-23")` answers `3`, which the claims page lists as a value. Acceptance reads no named relation.

The list, `/`, is the grid. Its heading counts the cells that hold a filled digit, such as "50 of 81 cells filled". The grid has a cell for each pair of a row and a column that the relations name, in boxes that a gap sets apart: a box's side is the square root of the count of rows, 3 for 9 rows, and a count that is no square makes the grid one box. A cell shows the digit of each fact that the relations place in it and that the view does not erase:

| Mark | Meaning |
|---|---|
| A digit in bold | A solver confirmed the fact: it is given |
| A digit in regular weight | The fact is derived |
| A small gray digit | The fact is not filled |
| ! on the cell, in the colour of a contradiction | A fact of the cell is in an error; the cell shows each of its filled digits side by side |
| ± on the cell, in the colour of a contested claim | A fact of the cell is disputed |
| A line 2 pixels wide around a digit | The fact in focus |
| A line 2 pixels wide around a cell | The cell holds a reason of the fact in focus |

A click on a digit puts the focus on its fact, and the right pane shows the fact in full. The grid then marks the cells of the facts that the focus is derived from, one step down its provenance: the reasons of each filled step that concludes it from filled reasons, or, for a step in focus, the step's own reasons. The pane of a fact in an error has the control "erase", and the pane of an erased fact the control "restore"; each is a link that changes `aside=` or `restore=` in the page's address, as the checklist's control does, and keeps the focus, the moment, the trust, the named view, and the store. The facts that no cell holds, such as the Sudoku's rule, are listed under the grid with their states. A slider under the grid moves through the log in `at=`: the grid after action k shows what was filled after it, in the rows and the columns that the whole log names. The grid holds no state of its own: what it draws is a function of the view and of the three relations.

The board, `/work`, sorts each fact into one of five lanes, and each lane is a set of the view:

| Lane | The facts in it |
|---|---|
| Empty | Neither filled nor erased |
| Given | A solver confirmed it, and it is in no error |
| Derived | A filled step concludes it from filled reasons, no solver confirmed it, and it is in no error |
| Wrong | Filled, and in an error |
| Erased | Set aside |

The graph draws each fact as the board's card, with a line from each reason to the fact that its step concludes, as the checklist's graph does. The breakdown, the sources, the levels, and a search or a query are the pages of the theme `raw`, in the grid's words. The pane shows the fact in focus with the steps that conclude it, the steps that it is a reason of, the conflicts that name it, its solvers, and its history.

### The maps

To read a store as maps of forecasts, one map for each key that the view trusts, choose the theme `maps` at the top of a page. A forecast is a claim without premises, and a forecast stands when it is accepted. The theme was made for [the weather](29-weather.md), and it serves any store: a store whose statements name no square has maps of no squares.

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

The maps read five named relations, which the kit for forecasts computes from a statement's bytes in `src/forecasts.rs`: `day`, `place`, `row`, `column`, and `sky` relate a statement of the form "The forecast of DAY for PLACE, at row R, column C of the map, is SKY." to each of its five parts, and relate a statement of another form to nothing. A comma that ends DAY closes the date and is no part of it, as in "The forecast of Saturday, 19 June 2027, for Millbrook, …", whose day is "Saturday, 19 June 2027". `row` and `column` are also relations of the kit for cells, and each is the union of what the two kits compute. The web interface adds the five to every view that it reads, so a query names them on every page of every theme: `(image (converse sky) "rain")` lists the forecasts of rain. Acceptance reads no named relation.

The list, `/`, is the maps. Its heading counts the maps and the squares of each, such as "2 maps of 12 squares", and a line under it names each day that the relation `day` names, such as "Forecasts of Saturday, 19 June 2027.". The page draws one map for each key that the view trusts, side by side where the page has room for them and otherwise one under the other, in the order in which the trust panel lists keys, each headed by its key as the trust panel names it, and under them the map of the view, with every trusted key. A key's map is the view with that key alone trusted: the log, the view's machines, that key, and the claims that the view sets aside. A map has a square for each pair of a row and a column that the relations name, and a square shows its place and the sky of each forecast that the relations place in it and that the map's view accepts; a forecast to which the relations give no sky shows its number:

| Mark | Meaning |
|---|---|
| ≠ on a square of a key's map | The square's standing skies differ from its standing skies in another key's map |
| ⊥ on a square, in the colour of a contradiction | A forecast of the square is in a conflict; the square shows each of its standing skies |
| ± on a sky, in the colour of a contested claim | The forecast is disputed |
| A line 2 pixels wide around a sky | The forecast in focus, in each map that shows it |

A click on a sky puts the focus on its forecast, and the right pane shows the forecast in full, with each of its reports in its history. The pane of a forecast in a conflict has the control "discount", and the pane of a discounted forecast the control "restore"; each is a link that changes `aside=` or `restore=` in the page's address, as the grid's control does, and keeps the focus, the trust, the named view, and the store. The trust panel adds or drops a key: with one key dropped, the page draws one key's map, and the map of the view equals it. The maps hold no state of their own: each map is a function of the log, the view's machines, one key, and the claims set aside.

The board, `/work`, sorts each forecast into one of five lanes, and each lane is a set of the view:

| Lane | The forecasts in it |
|---|---|
| Unissued | Neither standing nor discounted |
| Undisputed | Standing, neither disputed nor in a conflict |
| Disputed | Standing and disputed, and in no conflict |
| In conflict | Standing, and in a conflict |
| Discounted | Set aside |

The graph draws each forecast as the board's card, with a line from each ground to the forecast that its inference concludes, as the checklist's graph does. The breakdown, the sources, the levels, and a search or a query are the pages of the theme `raw`, in the maps' words. The pane shows the forecast in focus with the inferences that conclude it, the inferences that it is a ground of, the exclusions that name it, its forecasters, and its history.

### The text

To read a store as a text that changes over time, such as a law and its amendments, choose the theme `text` at the top of a page. A part is a claim without premises, and a part is in force when it is accepted. The theme was made for [the Constitution](31-constitution.md), and it serves any store: a store whose statements name no year has one stop, the log's end, and lists each part under the text.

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

The text reads two named relations, which the kit for parts computes from a statement's bytes in `src/parts.rs`: `part` and `year` relate a statement of the form "PART (YEAR): TEXT", where YEAR is four digits, to PART and to YEAR, and relate a statement of another form to nothing. PART is the text before the first " (" that four digits and "): " follow, and neither PART nor TEXT is empty. The web interface adds the two to every view that it reads, so a query names them on every page of every theme: `(image (converse year) "1933")` lists the parts of 1933. Acceptance reads no named relation.

The list, `/`, is the text. Its heading counts the parts in force of the parts that the log contains, such as "11 of 17 parts in force". Each statement that the relations name is a paragraph, in the log's order, under its part's name and year, and the paragraph is the statement's TEXT:

| Mark | Meaning |
|---|---|
| Words in full | The part is in force |
| Struck-through words and ⊖ superseded | The view sets the part aside; a line "with …" under it names each part in force that shares an exclusion with it |
| Gray words and ○ not in force | The part is neither in force nor superseded |
| ⊥ in a conflict, in the colour of a contradiction | The part is in a conflict; a line "with …" under it names the parts that the conflict joins it to |
| ± disputed, in the colour of a contested claim | The part is contested |
| A line 2 pixels wide around a part | The part in focus |

Under the heading, a slider moves through the log in `at=`. It is a row of links, one for each year that the relation `year` names, each named by its year, and ◉ marks the year of the page's position. The stop of a year is the last action before the first action on a statement of a later year, and the stop of the last year is the log's end, whose address has no `at=`; a store whose statements name no year has one stop, "the log's end". The text at a stop shows the parts that the log contains there, in force or not as they were after that action. Beside the slider, the row "superseded" chooses between "the view's", the address with no `aside=` and no `restore=`, and "none", the address with `restore=` for each claim that the named view sets aside; each keeps the position in the log, the trust, the goals, and the focus.

A click on a part puts the focus on it, and the right pane shows the part in full. The pane of a part in a conflict has the control "supersede", and the pane of a superseded part the control "restore"; each is a link that changes `aside=` or `restore=` in the page's address, as the grid's control does, and keeps the focus, the moment, the trust, the named view, and the store. The claims without premises that the relations do not name are listed under the text, under "Parts outside the text", with their states. The text holds no state of its own: what it draws is a function of the log up to the position, the view's trust, and the claims set aside.

The board, `/work`, sorts each part into one of four lanes, and each lane is a set of the view:

| Lane | The parts in it |
|---|---|
| Not in force | Neither in force nor superseded |
| In force | In force, and in no conflict |
| In conflict | In force, and in a conflict |
| Superseded | Set aside |

The graph draws each part as the board's card, with a line from each ground to the part that its inference concludes, as the checklist's graph does. The breakdown, the sources, the levels, and a search or a query are the pages of the theme `raw`, in the text's words. The pane shows the part in focus with the inferences that conclude it, the inferences that it is a ground of, the exclusions that name it, its records, and its history.

### The schools

To read a store as schools that each hold some statements and do not hold others, choose the theme `schools` at the top of a page. A statement is a claim without premises, and a school is a machine that signed a statement. The theme was made for [the schools](32-schools.md), and it serves any store: a store in which no machine signed a statement has no school, and draws its statements under an empty row.

| The schools' word | In Praxis |
|---|---|
| Statement | A claim without premises |
| Step | A claim with premises and a conclusion |
| School | A machine that signed a claim without premises |
| Trusted | In the machines that the page's view trusts |
| Proved by | An `accept` of a school |
| Not proved by | A `reject` of a school |
| Derived | Accepted as the conclusion of an accepted step whose premises are all accepted |

The theme says SPEC's word for every other term: a NOT, accepted, contested, a contradiction, set aside, the goals, needed, work left, and the machine order.

The list, `/`, is the argument. A row at its top names each school of the store, in the order of its first `sign` in the log, by its short hash, with the statements that it proved and that it did not prove in the log, and with a box that is checked when the page's view trusts the school. The store keeps no trace of a run, so the short hash is the name that a page gives a school. Each school has two controls, each a link that changes `drop=` or `add=` in the page's address and keeps the rest of the address: "drop" or "add" drops the school from the trusted machines or adds it, and "only" drops every other school and adds this one when the named view does not trust it. A machine that is no school, such as one that checks only steps and NOTs, keeps its trust under both controls, and so does every key. On a page whose address changes the trust, "the view's trust" under the row returns to the named view's trust. The heading counts the schools trusted, the statements accepted, and the statements in a contradiction, such as "2 of 3 schools trusted, 8 of 9 statements accepted, 7 in a contradiction", or "none in a contradiction". Under the heading, the page draws each statement in the log's order:

| Mark | Meaning |
|---|---|
| ✓ accepted | The statement is accepted |
| ○ not accepted, and gray words | The statement is neither accepted nor set aside |
| ⊖ set aside, and struck-through words | The view sets the statement aside |
| ⊥ in a contradiction, in the colour of a contradiction | The statement is in a contradiction; a line "in a contradiction with …" names the statements that share a NOT with it |
| ± contested, in the colour of a contested claim | The statement is contested |
| A line "proved by …; not proved by …" | Beside an accepted statement, the short hash of each trusted school whose `sign` on it counts |
| A line "derived by … from …" | Beside an accepted statement that no trusted school proved, each accepted step that concludes it from accepted premises |
| A line 2 pixels wide around a statement | The statement in focus |

A click on a statement puts the focus on it, and the right pane shows the claim in full, as the pages with no theme show it. The theme holds no state of its own: what it draws is the core's view of the page's address, and each control is a link that changes the address. The board, the graph, the breakdown, the sources, the levels, a search, a query, and the pane are the pages of the theme `raw`, in the schools' words, and every page ends with the list of the theme's words.

### The timeline

To read a store as lives on an axis of years and what each rests on, choose the theme `timeline` at the top of a page. A composer is a statement that the relations `born` and `died` name, and an attribution is a statement that the relation `by` names. The theme was made for [the music history](33-music.md), and it serves any store: a store whose statements name no composer has a timeline of no rows, and lists each claim without premises under it.

| The timeline's word | In Praxis |
|---|---|
| Composer | A statement that the relations `born` and `died` name |
| Attribution | A statement that the relation `by` names |
| Rests on | A composer rests on each premise of a claim with premises that concludes it, and on all that each premise rests on |
| Before | A composer that the composer in focus rests on |
| After | A composer that rests on the composer in focus |
| Faint | A composer that neither rests on the composer in focus nor is rested on by it |

The theme says SPEC's word for every other term: a claim, a premise, a claim with premises, a NOT, a machine, a key, accepted, contested, a contradiction, set aside, the goals, needed, work left, and the machine order.

The timeline reads four named relations, which the kit for composers computes from a statement's bytes in `src/composers.rs`: `composer`, `born`, and `died` relate a statement of the form "NAME (BORN-DIED) is a composer of the Western tradition.", where BORN and DIED are four digits each, to NAME, to BORN, and to DIED, and `by` relates a statement that ends " is by NAME." to NAME, the text after the last " is by ". Each relates a statement of another form to nothing. The web interface adds the four to every view that it reads, so a query names them on every page of every theme: `(image (converse by) "Joseph Haydn")` lists the attributions to Joseph Haydn. Acceptance reads no named relation.

The list, `/`, is the timeline. Its heading counts the composers accepted and the attributions contested, such as "15 of 15 composers accepted, 3 of 4 attributions contested". Under the heading an axis of years runs from the earliest birth to the latest death, and under the axis each composer has a row, in the order of birth: its name, its two years, and a bar from the birth to the death at the axis's scale. Each attribution to the composer's name is listed under the row, with its state. The claims without premises that no row draws, which are those that the relations do not name and an attribution to a name that no composer has, are listed under the timeline, under "Claims without premises outside the timeline", with their states.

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

A click on a composer's name loads the timeline rooted at that composer, by the address parameter `focus=`. The heading then names the root, such as "Ludwig van Beethoven rests on 5 composers, and 7 rest on Ludwig van Beethoven", and the counts move to a line under it; each other composer is marked before or after, or drawn faint; and the row of the composer in focus names each direct premise and each direct conclusion with the claim through which it rests, in the lines "rests directly on …" and "rested on directly by …". The timeline reads what a composer rests on from the store's claims with premises, accepted or not, by the queries `(image (closure (union (converse conclusion) premise)) "px-N")` for before and `(image (closure (union (converse premise) conclusion)) "px-N")` for after. A click on an attribution, on a claim with premises, or on a claim in the right pane shows that claim in the pane and keeps the root. The pane is the pane of the theme `raw`; the pane of a composer has the control "set aside", and the pane of a composer set aside the control "restore", each a link that changes `aside=` or `restore=` in the page's address, as the grid's control does, and keeps the focus, the trust, the named view, and the store. The timeline holds no state of its own: what it draws is a function of the view of the page's address and of the four relations.

The board, the graph, the breakdown, the sources, the levels, a search, and a query are the pages of the theme `raw`, and every page ends with the list of the theme's words. The theme's sheet only arranges: the bar's fill, the axis's line, and a faint row are rules of the web interface's own sheet.

### The design

To read a store as a what-if board of the parts of a design, choose the theme `design` at the top of a page. A part is a statement that the relation `slot` names, a design is the view that sets aside every part but one in each slot, and a limit is a claim without premises, no part, that shares a NOT with a part. The theme was made for [the drone](34-drone.md), and it serves any store: a store whose statements name no slot has a board of no columns, and lists each claim without premises under it.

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

The theme says SPEC's word for every other term: a claim, a premise, a claim with premises, a NOT, a machine, a key, accepted, contested, a contradiction, set aside, the goals, needed, work left, and the machine order.

The board reads four named relations, which the kit for parts of a design computes from a statement's bytes in `src/designs.rs`: `slot`, `option`, `mass`, and `cost` relate a statement of the form "The SLOT is the OPTION: MASS g, COST dollars.", or the same with "are" for "is", to SLOT, to OPTION, to MASS, and to COST, and relate a statement of another form to nothing. MASS and COST are digits, with an optional fraction after a point. The web interface adds the four to every view that it reads, so a query names them on every page of every theme: `(image (converse slot) "battery")` lists the parts of the slot battery. Acceptance reads no named relation.

The list, `/`, is the board. Its heading counts the slots filled, the goals reached, and the statements in a contradiction, such as "3 of 3 slots filled, 1 of 2 goals reached, 4 statements in a contradiction", or "no statement in a contradiction". Under the heading the board draws a column for each slot that the relation `slot` names, in the log's order, and in the column a card for each part: its number, its option, its mass, and its cost. The columns wrap to the width of the page, so the board fits a window 1,000 points wide without a horizontal scroll. Under the columns the board lists the limits, under them the goals of the view, and under them, under "Claims without premises outside the board", each claim without premises that is no part, no limit, and no goal.

| Mark | Meaning |
|---|---|
| ✓ accepted, and a card or words in full | The part, the limit, or the goal is accepted |
| ○ not accepted, and gray words | It is neither accepted nor set aside |
| ⊖ set aside, and a faint card with a dashed outline, or struck-through words | The view sets it aside |
| ⊥ in a contradiction, in the colour of a contradiction | It is in a contradiction; under a limit, a line "in a contradiction with …" names the parts that share an accepted NOT with it |
| ± contested, in the colour of a contested claim | It is contested |
| A line "derived by … from …" | Under an accepted goal, each accepted step that concludes it from accepted premises |
| A line 2 pixels wide around a card | The claim in focus |

The card of a part that the view sets aside, or that shares its slot with another part that the view does not set aside, has the control "choose", which restores the part and sets aside every other part of its slot. Each limit has the control "set aside", or "restore" when the view sets it aside. Each control is a link that changes `aside=` and `restore=` in the page's address and keeps the rest of the address: the trust, the goals, the focus, the named view, and the store. On a page whose address sets claims aside or restores them, the link "back to the claims that the named view … sets aside" returns to the address without that change. A click on a card, a limit, or a goal puts the focus on its claim, and the right pane shows the claim in full, as the pages with no theme show it. The board holds no state of its own: what it draws is the core's view of the page's address and the four relations, and it adds no mass and no cost, because the NOTs that a machine proved carry the limits.

The board of the work, the graph, the breakdown, the sources, the levels, a search, a query, and the pane are the pages of the theme `raw`, and every page ends with the list of the theme's words.

## When the store changes

Each page requests the log's last actions from the server once a second. When they change, the claims, work, sources, and levels pages load again, and a map page draws the change in place, while its slider is at the last action.
