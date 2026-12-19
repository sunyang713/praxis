# The weather

The weather is an example store in which two forecasters disagree: the hill office and the coast office each forecast Saturday's sky over the 12 squares of one map, and they name different skies over 4 squares. The store is read-only, and the view `maps` of [the web interface](23-web-interface.md) draws it as two maps side by side, one for each key that the view trusts, and the map of the view under them. The maps show three things that Praxis does: a view is a function of the keys that an agent trusts, so one log yields a different forecast for each key; a claim that one trusted key proves and another rejects is contested, and nothing resolves it; and two accepted forecasts of one square are a contradiction, which ends when the agent stops trusting one key or sets one forecast aside.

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
| px-13 set aside | 15 | the 8: the map of the view marks the 7 but px-13 | the 8 but px-6 and px-13 |

A claim that the view sets aside stays contested, because its `accept` and its `reject` still count, so px-13 is contested in the last row. The map of the view draws the skies of accepted claims alone, so it marks the other 7 contested claims, and px-13's pane shows px-13 set aside and contested.

## The named relations of a forecast

The kit for forecasts, `src/forecasts.rs`, computes five named relations from a statement's bytes, as the kit for cells computes `row`, `column`, and `digit`: `day`, `place`, `row`, `column`, and `sky` relate a statement of the form "The forecast of DAY for PLACE, at row R, column C of the map, is SKY." to each of its five parts, and relate a statement of another form to nothing. A comma that ends DAY closes the date and is no part of it, so the weather's day is "Saturday, 19 June 2027". `row` and `column` are the names that the kit for cells uses, and each of the two relations is the union of what the two kits compute. The web interface adds the relations to every view that it reads, so `(image (converse sky) "rain")` lists the forecasts of rain, px-1, px-2, px-6, and px-9. Acceptance does not read them.

## The view `maps`

The view is offered for a store that has claims in the five relations, first in the store's row of views and open when the address names no view, and it has no state of its own: each map is a function of the log, the view's machines, one key, and the claims that the view sets aside, and the map of the view is a function of the view. It obeys the rules that every view obeys: the type, the spacing, the lines, and the colours are the web interface's own, and the view's sheet only arranges. Its marks are the web interface's own: ⊥ in the colour of a contradiction, ± in the colour of a contested claim, and ≠ in the colour of the type.

The view, `/?view=maps`, is the maps. Its heading counts the maps and the squares of each, such as "2 maps of 12 squares", and a line under it names each day that the relation `day` names: "Forecasts of Saturday, 19 June 2027." for the weather.

- The page draws one map for each key that the view trusts, side by side where the page has room for them, in the order in which the control of the trust lists keys, which is the order of the keys' ids. A square is 15 ch wide, so the weather's two maps of 4 columns stand side by side in a window 1,790 points wide, and a window without room for two draws them one under the other. `examples/make` makes new keys at each build, so either office's map can come first. A map is headed by its key as the control of the trust names a key, "office" and the first 8 digits of the key's id, and it is a function of the log, the view's machines, that key alone, and the claims that the view sets aside.
- A map has a square for each pair of a row and a column that the relations name. A square shows its place and the sky of each claim that the relations place in it and that the map's view accepts; a claim to which the relations give no sky shows its number. A square with no accepted claim shows its place alone.
- A square whose accepted skies in one key's map differ from the accepted skies of the same square in another key's map has the mark ≠ on each of the two maps, so the 4 squares where the offices differ are visible at a glance. A square with no accepted sky in one of the two maps differs from neither.
- Under the maps, one more map draws the view itself, with every trusted key: a contested claim's sky has the mark ± and the colour of a contested claim, and a square in a contradiction has the mark ⊥ and the colour of a contradiction and shows both skies. The map of the view has no mark ≠.
- A click on a sky puts the focus on its claim, in every map that shows it, and the right pane shows the claim in full, with each `sign` action on it in its history, as in every view.
- The pane of a claim in focus that is in a contradiction, or that is set aside, has the control that sets it aside or restores it, "discount" or "restore", in the address parameters `aside=` and `restore=`, as in the view `grid`. The control keeps the focus.
- The shared control of the trust adds or drops a key: with one key dropped, the page draws one key's map, and the map of the view under it equals it.
- Each page ends with the list of the maps' words against SPEC's, unless the reader chose the raw words.

The weather's other views are the six that every store has, in the maps' words unless the reader chooses the raw words. The board sorts the claims without premises into the lanes Unissued, Undisputed, Disputed, In conflict, and Discounted; the graph draws each as the board's card, with a line from each ground to the forecast that its inference concludes; and the list, the breakdown, the sources, the levels, and a search say the maps' words.

## The published pages

`praxis wui --site` writes the maps of each store that has the view, which among the examples is the weather alone, as the view `grid` is written: the page in the view's file, a pane for each claim, and one page for each single change that a pane's control makes, each with its own pane of each claim, and a pane there draws no control that would make a second change. The page in the view's file contains both keys' maps, so the published page shows the disagreement with no server. The weather's view file puts 8 claims in a contradiction, so its maps are written at 9 addresses at the log's end, such as `aside/px-13/` in the weather's folder, and in the view's file at each of its 60 actions, in the folder `at/N/`. `make site` writes the weather as 490 pages: the maps and the five other written views in the maps' words, and the same in the raw words in its folder `raw/`. The docs' index links to the published maps of the weather.

## The test

The test `the_maps_show_each_view_of_the_weather_by_their_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the maps' pages with `praxis wui --page`. It asserts each row of the table above from the page's own marks: the count of maps and of squares, the claims whose skies the map of the view shows, the claims with the mark of a contested claim, the claims in a square with the mark of a contradiction, and the squares with the mark ≠. It asserts that the page in the view's file draws two maps of 12 squares, in the order of the keys' ids, under the line "Forecasts of Saturday, 19 June 2027.", and that the view's sheet gives a square a width with which the two maps, at a ch of 9 points, fit side by side in the drawing of a window 1,790 points wide, the first key's map with rain over Millbrook and Port Ansel and the second key's with cloud over them; that exactly the 4 squares of Millbrook, Harlow, Port Ansel, and Saltmarsh have the mark ≠; that the map of the view shows both skies in those squares, each with the mark of a contested claim, in a square with the mark of a contradiction; that with one key dropped the page draws one map with no mark, and the map of the view equals it; that the control of px-13's pane sets px-13 aside, and that the pane then shows px-13 contested, with the control that restores it; and that the query `(image (converse sky) "rain")` lists px-1, px-2, px-6, and px-9. It writes every example store as `make site` does, and asserts that the written maps of the view's file and of px-13 set aside mark the first and the last rows of the table, that the written control that restores px-13 leads to a written page, that a written pane draws no control for a second change. The test `praxis_wui_site_writes_for_each_store_only_the_views_that_apply` asserts the count of pages of each store. A second test, `the_machine_one_sky_proves_a_not_of_two_skies_of_one_square_and_no_other`, runs the machine `one-sky` on px-17 and asserts exit 0, and on a NOT of px-1 and px-16, two forecasts of different squares, and asserts exit 1.
