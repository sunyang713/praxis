# The weather

The weather is an example store in which two forecasters disagree: the hill office and the coast office each forecast Saturday's sky over the 12 squares of one map, and they name different skies over 4 squares. The store is read-only, and the theme `maps` of [the web interface](23-web-interface.md) draws it as two maps side by side, one for each key that the view trusts. The maps show three things that Praxis does: a view is a function of the keys that an agent trusts, so one log yields a different forecast for each key; a claim that one trusted key proves and another rejects is contested, and nothing resolves it; and two accepted forecasts of one square are a contradiction, which ends when the agent stops trusting one key or sets one forecast aside.

## The store

[`examples/weather/claims`](../examples/weather/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. The store contains 16 statements and 4 NOTs.

- px-1 to px-12 are the hill office's forecast, row by row over a map of 3 rows and 4 columns, each of the form "The forecast of Saturday, 19 June 2027, for Millbrook, at row 2, column 2 of the map, is rain." A sky is `sun`, `cloud`, or `rain`.
- px-13 to px-16 are the coast office's forecasts of the 4 squares where it names another sky: cloud for Millbrook, sun for Harlow, cloud for Port Ansel, and sun for Saltmarsh.
- px-17 to px-20 are the NOTs of the two forecasts of each of those squares: px-6 and px-13, px-7 and px-14, px-9 and px-15, px-10 and px-16.

Three machines prove them, and none asks a model.

- `hill-office` proves px-1 to px-12 and proves no other statement. The build runs it on all 16 statements and signs each exit with the build's first key, so that key signs exit 1 on px-13 to px-16.
- `coast-office` proves the 8 forecasts that the offices share and px-13 to px-16. The build runs it on all 16 statements and signs each exit with the build's second key, so that key signs exit 1 on px-6, px-7, px-9, and px-10.
- `one-sky` computes. It proves a NOT whose premises contain two forecasts of one day for one square that name different skies, and it exits 77 on any claim of another form. The build runs it on the 4 NOTs under each key.

The view file trusts the three machines and both keys, sets nothing aside, and has no goal.

| View | Accepted statements | Contested | In a contradiction |
|---|---|---|---|
| The view file | 16 | px-6, px-7, px-9, px-10, px-13, px-14, px-15, px-16 | the same 8 |
| The first key alone trusted | 12: px-1 to px-12 | none | none |
| The second key alone trusted | 12: px-1 to px-5, px-8, px-11 to px-16 | none | none |
| px-13 set aside | 15 | the 8 but px-13 | the 8 but px-6 and px-13 |

## The named relations of a forecast

The kit for forecasts computes five named relations from a statement's bytes, as the kit for cells computes `row`, `column`, and `digit`: `day`, `place`, `row`, `column`, and `sky` relate a statement of the form "The forecast of DAY for PLACE, at row R, column C of the map, is SKY." to each of its five parts. `row` and `column` are the names that the kit for cells uses, and each of the two relations is the union of what the two kits compute. The web interface adds the relations to every view that it reads, so `(image (converse sky) "rain")` lists the forecasts of rain. Acceptance does not read them.

## The theme `maps`

The theme is one more theme of the web interface. It serves any store, every other theme serves the weather, and it has no state of its own. It obeys the rules that the other themes obey: the type, the spacing, the lines, and the colours are the web interface's own, and the theme's sheet only arranges.

The theme's list, `/`, is the maps.

- The page draws one map for each key that the view trusts, side by side, in the order in which the interface lists keys. A map is headed by its key as the interface names a key, and it is a function of the log, the view's machines, that key alone, and the claims that the view sets aside.
- A map has a square for each pair of a row and a column that the relations name. A square shows its place and the sky of each claim that the relations place in it and that the map's view accepts. A square with no accepted claim shows its place alone.
- A square whose accepted sky differs from the same square's sky in another map is marked on each map, so the 4 squares where the offices differ are visible at a glance.
- Under the maps, one more map draws the view itself, with every trusted key: a contested claim has the mark and the colour of a contested claim, and a square in a contradiction shows both skies with the mark and the colour of a contradiction.
- A click on a sky puts the focus on its claim, and the right pane shows the claim in full, with its `sign` actions, as in every theme.
- The pane of a claim in focus that is in a contradiction, or that is set aside, has the control that sets it aside or restores it, as in the theme `grid`.
- The trust panel of the web interface is the control that adds or drops a key: with one key dropped, the page draws one map, and the map of the view equals it.
- Each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme reuse an existing theme's renderings.

## The published pages

`praxis wui --site` writes the maps of each store: the page in the view's file, a pane for each claim, and one page for each single change that a pane's control makes, as the theme `grid` is written. The page in the view's file contains both keys' maps, so the published page shows the disagreement with no server. The docs' index links to the published maps of the weather.

## The test

A test in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the maps' pages with `praxis wui --page`. It asserts each row of the table above from the page's own marks: that the page in the view's file draws two maps of 12 squares, the first with rain over Millbrook and Port Ansel and the second with cloud over them; that exactly the 4 squares of Millbrook, Harlow, Port Ansel, and Saltmarsh have the mark of a difference; that the map of the view shows both skies in those squares with the marks of a contested claim and of a contradiction; that with one key dropped the page draws one map with no mark; and that the query `(image (converse sky) "rain")` lists px-1, px-2, px-6, and px-9. A second test runs the machine `one-sky` on px-17 and asserts exit 0, and on a NOT of two forecasts of different squares and asserts exit 1.
