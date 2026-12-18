# The drone

The drone is an example store of an engineering problem with hard constraints: 6 parts for the 3 slots of a camera drone, 2 limits, 2 goals, 3 steps, and 7 NOTs. The store is read-only, and the theme `design` of [the web interface](23-web-interface.md) draws it as a what-if board: a column for each slot, the limits, and the goals. The board shows what setting a claim aside does in Praxis: a design is the view that sets aside every part but one in each slot, a hard constraint is a NOT that a machine computed, and a reader reads which goals each design reaches and which limits it contradicts.

## The store

[`examples/drone/claims`](../examples/drone/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. A part's statement has the form "The motors are the strong set: 280 g, 130 dollars.": the slot, the part, its mass, and its price.

| Claim | Statement |
|---|---|
| px-1 | The motors are the light set: 180 g, 80 dollars. |
| px-2 | The motors are the strong set: 280 g, 130 dollars. |
| px-3 | The battery is the small pack: 250 g, 60 dollars. |
| px-4 | The battery is the large pack: 420 g, 110 dollars. |
| px-5 | The camera is the action camera: 110 g, 150 dollars. |
| px-6 | The camera is the gimbal camera: 290 g, 320 dollars. |
| px-7 | The three parts weigh at most 950 g together. |
| px-8 | The three parts cost at most 500 dollars together. |
| px-9 | The drone flies for at least 20 minutes. |
| px-10 | The drone films steady footage in wind. |

Three claims with premises are the steps: px-11 derives px-9 from px-4, px-12 derives px-9 from px-1 and px-3, and px-13 derives px-10 from px-2 and px-6. Seven claims are NOTs. Three are of the two parts of one slot: px-14 of px-1 and px-2, px-15 of px-3 and px-4, and px-16 of px-5 and px-6. Three are of the cost limit and parts that cost more than 500 dollars together: px-17 of px-8, px-1, px-4, and px-6; px-18 of px-8, px-2, px-3, and px-6; and px-19 of px-8, px-2, px-4, and px-6. One is of the mass limit and parts that weigh more than 950 g together: px-20 of px-7, px-2, px-4, and px-6.

Four machines are run on them under one key, and none asks a model.

- `supplier` proves the 6 parts, by a list.
- `client` proves the 2 limits, by a list.
- `engineer` is run on the 3 steps, by a list of what a choice of parts achieves, and exits 1 on a step that its list lacks. It proves px-11 and exits 1 on px-12 and px-13, so the view accepts neither of those two steps.
- `rules` computes. It proves a NOT of two different parts of one slot. It proves a NOT of one limit and some parts when the parts' masses, or their prices, add up to more than the limit. It exits 1 on a NOT of those forms that the numbers do not support, and 77 on any other claim.

The view file trusts the four machines and both keys, has the goals px-9 and px-10, and sets aside px-2, px-4, and px-6, so it reads the design of the light set, the small pack, and the action camera. The log has 38 actions: a `claim` for each of the 20 claims and 18 `sign`s.

| Design: the parts not set aside | px-9 accepted | px-10 accepted | Statements in a contradiction |
|---|---|---|---|
| px-1, px-3, px-5, the view file | no | no | none |
| px-1, px-3, px-6 | no | no | none |
| px-1, px-4, px-5 | yes | no | none |
| px-1, px-4, px-6 | yes | no | px-1, px-4, px-6, px-8 |
| px-2, px-3, px-5 | no | no | none |
| px-2, px-3, px-6 | no | no | px-2, px-3, px-6, px-8 |
| px-2, px-4, px-5 | yes | no | none |
| px-2, px-4, px-6 | yes | no | px-2, px-4, px-6, px-7, px-8 |

No design reaches both goals. The view accepts px-9 only through px-11, in the four designs with the large pack, and accepts px-10 in no design, because `engineer` did not prove px-12 and px-13. The design of px-2, px-4, and px-6 contradicts both limits. With px-8 also set aside, it has px-2, px-4, px-6, and px-7 in a contradiction; with px-7 and px-8 both set aside, it has no contradiction, px-9 accepted, and px-10 not accepted.

## The named relations of a part

The kit for parts of a design computes four named relations from a statement's bytes, as the kit for cells computes `row`. For a statement of the form "The SLOT is the OPTION: MASS g, COST dollars.", or the same with "are" for "is", the relations `slot`, `option`, `mass`, and `cost` relate the statement to SLOT, to OPTION, and to the two numbers. The web interface adds the relations to every view that it reads, so `(image (converse slot) "battery")` lists px-3 and px-4. Acceptance does not read them.

## The theme `design`

The theme is one more theme of the web interface. It serves any store, every other theme serves the drone, and it has no state of its own: the board adds no number and decides nothing, and every mark on it is the state of a claim in the view. It obeys the rules that the other themes obey: the type, the spacing, the lines, and the colours are the web interface's own, and the theme's sheet only arranges. The sheet wraps the columns to the width of the page, so the board fits a window 1,000 points wide without a horizontal scroll.

The theme's list, `/`, is the board.

- The page draws a column for each slot that the relation `slot` names, in the log's order, and in it a card for each part: the number, the option, the mass, and the price. An accepted part is drawn in full, a part set aside is faint, with the dashed outline of a claim set aside, and a part in a contradiction has the mark and the colour of a contradiction.
- Each card of a part set aside has the control "choose", which restores the part and sets aside every other part of its slot, by the address parameters `restore=` and `aside=` that every page has. The card of a part that shares its slot with another part not set aside has the control too, so the board reaches each design from a view that sets aside no part of a slot.
- Under the columns the page lists each other claim without premises that shares a NOT with a part, as a limit, with its state and the control "set aside", or "restore" when the view sets the limit aside. A limit in a contradiction names the parts that it is in the contradiction with, in a line "in a contradiction with …".
- Under the limits the page lists each goal of the view with its state, and under an accepted goal the step that derives it and the step's premises, in a line "derived by … from …".
- Under the goals the page lists each claim without premises that is no part, no limit, and no goal, under "Claims without premises outside the board", with its state. The drone has none.
- The heading counts, such as "3 of 3 slots filled, 1 of 2 goals reached, 4 statements in a contradiction", or "no statement in a contradiction". A slot is filled when one of its parts is accepted, and a goal is reached when it is accepted. The view's file draws "3 of 3 slots filled, 0 of 2 goals reached, no statement in a contradiction".
- On a page whose address sets claims aside or restores them, one control, "back to the claims that the named view … sets aside", returns to the view file's claims set aside. In its place, the board of the view's file names the named view whose claims set aside it reads.
- A click on a card puts the focus on its claim, and the right pane shows the claim in full, as in every theme.
- Each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme are the theme `raw`'s, in SPEC's words: the board of the work, the graph, the breakdown, the sources, the levels, a search, a query, and the pane.

## The published pages

`praxis wui --site` writes the board of each store for each choice of one part in every slot, with each subset of the limits set aside, so every control of the board is a link between written pages: 32 pages of board for the drone, 8 designs with 4 settings of the 2 limits. The board at a change is in the folder of the change, such as `aside/px-1/restore/px-2/` for the design of px-2, px-3, and px-5. A slot in which the view's file does not set aside every part but one counts the view file's own setting among its choices. A store with more than 64 such boards has the board of the view's file and one page for each single control, and a control on such a page that would make a second change is drawn without a link. A pane for each claim is written in the view's file alone, so the right pane beside a board at a change shows a claim as the view's file reads it, and the page says so. Each store's theme `design` therefore holds at most its pages of the theme `raw` and one page for each written board but the board of the view's file. `make site` writes the drone's theme `design` as 134 pages, and the theme of the other example stores, which name no part, as 102 pages for the Constitution, 103 for the decision, 86 for the dinner, 75 for the fleet, 210 for the music history, 128 for the picnic, 101 for the schools, 585 for the Sudoku, 98 for the tracker, and 108 for the weather. The docs' index links to the published board.

## The test

The test `the_board_shows_each_design_of_the_drone_by_its_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the board's pages with `praxis wui --page`. It reaches each row of the table of designs by the controls "choose" from the board of the view's file, and asserts the row from the page's own marks: the parts drawn in full, the state of each goal, and the statements with the mark of a contradiction. It asserts the heading of the view's file and of the design of px-1, px-4, and px-6; the two settings of the limits that the paragraph under the table states, by the controls of the limits; the states of px-11, px-12, and px-13 in their panes; and that the query `(image (converse slot) "battery")` lists px-3 and px-4. It writes every example store as `make site` does, and asserts that the written site contains the 32 pages of board, each reached by the controls from the board of the view's file and each beside the panes of the view's file; that each store's theme `design` holds at most its pages of the theme `raw` and one page for each written board but the board of the view's file; and that each store's theme holds the count of pages that this page states. A second test, `the_machine_rules_of_the_drone_proves_px_19_and_not_a_not_of_px_8_px_1_px_3_and_px_6`, runs the machine `rules` on px-19 and asserts exit 0, and on a NOT of px-8, px-1, px-3, and px-6 and asserts exit 1.
