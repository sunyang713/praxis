# The picnic

The picnic is the smallest example store: a plan for one Saturday whose statements depend on the weather, and one correction of the forecast. The store is read-only, and the theme `checklist` of [the web interface](23-web-interface.md) shows it as a list of items that are checked when they are accepted. Each control of the page changes the view and never the store: it sets a claim aside or restores it, in the page's address alone, as `aside=` or `restore=`. The page shows three things that Praxis does: a statement is derived from accepted statements, a correction is a new claim and the setting aside of the old one, and two accepted statements that cannot both be true are a contradiction.

## The store

[`examples/picnic/claims`](../examples/picnic/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. The store contains 17 statements, 8 claims with a conclusion, and 1 NOT.

- The plan's facts and its conditionals, such as "If rain falls in Riverside Park on Saturday, 19 June 2027, the picnic of that day is under the park's pavilion", are proved by the machine `host`.
- "Saturday, 19 June 2027, is dry in Riverside Park", px-2, is proved by the machine `thursday-forecast`, and "Rain falls in Riverside Park on Saturday, 19 June 2027, from noon", px-9, by the machine `friday-forecast`.
- Each claim with premises is proved by the machine `reader`. Two chains lead from the weather to the plan: a dry day implies the lawn, blankets, and the grill, and rain implies the pavilion, its tables, and cold food. Each chain implies the goal, px-16, "The picnic of Saturday, 19 June 2027, has a place, seats for its guests, and a way to serve its food", so the goal has two alternative proofs.
- The NOT of px-2 and px-9 states that the day is not both dry and rainy.

The view file trusts the four machines and the build's keys, sets px-2 aside, and has px-16 as its goal. Friday's forecast corrected Thursday's: the correction is px-9 and the setting aside of px-2.

| View | Accepted statements | Not accepted | In a contradiction |
|---|---|---|---|
| The view file: px-2 set aside | 13: every statement but the dry day and its chain | px-2, px-4, px-6, px-8 | none |
| px-2 restored | all 17 | none | px-2 and px-9 |
| px-2 restored and px-9 set aside | 13: every statement but the rain and its chain | px-9, px-11, px-13, px-15 | none |
| px-2 and px-9 set aside | 8 | px-2, px-9, both chains, and the goal, px-16 | none |

## The theme `checklist`

The theme is one more theme of the web interface, beside `raw`, `tracker`, `argument`, and `changes`: it serves any store, every other theme serves the picnic, and it adds no state of its own. It obeys the rules that the other themes obey: the type, the spacing, the lines, and the colours are the web interface's own, and the theme's sheet only arranges. The box, the gray, and the colours of the marks are classes of the web interface's own sheet, and the strike-through is the HTML element `<s>`.

The theme's list, `/`, is the checklist.

- The view's goals come first, under the theme's word for goals, "Aims", each with its state.
- Each claim without premises is one item, in creation order, with a box, its number, and its statement. The box is checked when the item is accepted. An item that is not accepted is unchecked and gray. An item that the view sets aside is struck through. An item in a contradiction has the badge "! clashing", and a contested item the badge "± disputed", each in the colour that the other themes give it.
- A checked item that is derived shows one line under its statement, "follows from", that names the items it is derived from, each a link that puts the focus on that item. An item with two derivations, such as px-16 when both chains are accepted, names the conditions of each.
- Each item has one control. On an item that the view does not set aside, the control, "cross out", sets it aside, and on an item set aside, the control, "restore", restores it. The control is a link, and the address records the change as `aside=` or `restore=`, as the trust panel's `add=` and `drop=` record a change of trust.
- The heading above the items counts the checked items of all items, such as "13 of 17 items checked". When the address crosses out or restores an item, a summary under the heading lists what that change made worse and what it made better against the same address without the change: each item that became unchecked or checked, and each item that entered or left a contradiction, from the core's `diff` in both directions. A link returns to the address without the change, and keeps the address's change of trust or of the goals.
- The right pane shows the claim in focus, as in every theme, in the theme's words, and each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme reuse an existing theme's renderings where a checklist has no drawing of its own. The board sorts the items into the lanes Unchecked, Checked, Clashing, and Crossed out; the graph draws the items as the tracker's graph draws tickets; and the breakdown, the sources, the levels, and a search are the theme `raw`'s, in the checklist's words.

## Claims set aside and goals in a page's address

A page's address names a change to the claims that the view sets aside and to its goals, in the same form as the change of trust: a parameter that adds members to the named view's set and a parameter that removes members from it, each a list of claims by number. `aside=` sets claims aside and `restore=` restores them, the words of `praxis aside` and of the MCP server's tool `trust`; `goal=` adds goals and `ungoal=` removes them, as `praxis goal` and `praxis goal --remove` do. The parameters hold on every page of every theme, a choice in the header's rows keeps them as it keeps `add=` and `drop=`, and the named view's file is never written. The row of named views shows "view changed".

## The published pages

`praxis wui --site` writes the checklist of each store with its controls. A static site has no server to compute a view, so the site contains one page for each address that the controls reach within two changes of the view's file, each with a pane of each claim in that address's view, and a control that would make a third change is not drawn. A store of n items has 1 + n + n(n − 1)/2 such addresses. For the picnic, the two changes "restore px-2" and "set aside px-9" reach every row of the table above, at `restore/px-2/`, `aside/px-9/restore/px-2/`, and `aside/px-9/` in the picnic's folder `checklist/`. A link from such a page to another rendering, theme, or store leads to that page in the view's file. `make site` writes the picnic's checklist, 17 items and 26 claims, as 4,214 pages: 154 addresses, each with its page and 26 panes, and 56 pages of the other renderings. The checklists of the other example stores are 726 pages for the fleet, 1,185 for the dinner, 1,978 for the decision, and 3,058 for the tracker. A written checklist holds at most 5,000 pages of its own, a page and a pane of each claim at each address: the Sudoku's 83 items would reach 3,487 addresses within two changes and 84 within one, so its checklist is written in the view's file alone, in 361 pages. The docs' index links to the published checklist of the picnic.

## The test

The test `the_checklist_shows_each_view_of_the_picnic_by_its_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the checklist's pages with `praxis wui --page`. It asserts each row of the table above from the page's own marks: which items are checked, unchecked, struck through, and in a contradiction; that the control of px-2 on the first page leads to the second row's page; and that a written site contains the pages of all four rows and no control for a third change. It writes the stores decision, dinner, fleet, picnic, and tracker as `make site` does, and asserts for each that the checklist's pages number at most its addresses times one more than its panes, plus the pages of the theme `raw`.
