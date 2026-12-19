# The weather

The weather is an example store in which two forecasters disagree: the hill office and the coast office each forecast Saturday's sky over the 12 squares of one map, and they name different skies over 4 squares. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, where the row of the trust drops and adds each office's key. The store shows three things that Praxis does: a view is a function of the keys that an agent trusts, so one log yields a different forecast for each key; a claim that one trusted key proves and another rejects is contested, and nothing resolves it; and two accepted forecasts of one square are a contradiction, which ends when the agent stops trusting one key or sets one forecast aside.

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

## In the web interface

Earlier builds drew the weather as maps, from a kit that matched the English of its statements. That kit and its view are removed. A later change restates the store and gives it a view by [the contract of a view](23-web-interface.md#the-contract-of-a-view), and until then the store opens on [the hood](23-web-interface.md#the-hood).

- The row of the trust drops and adds each office's key, and states before a toggle is pressed the count of the forecasts that the change would stop accepting and of those that it would take out of a contradiction. With one key dropped, the hood shows one office's forecast and no contradiction.
- A contested forecast has the mark ±, and the premises of a contradiction have the mark ⊥ and the one accent colour. The queries `contested` and `contradiction` in the search box list them.
- The pane of a forecast in focus names each `sign` on it by its machine's name and its key's name and says whether the machine proved it, as "proved by the hill office's forecaster, signed by the hill office", and the row of the claims set aside offers to set the forecast aside.

## The tests

The test `the_scene_of_each_example_store_draws_at_three_positions_in_both_orders` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and draws the weather's scene with `praxis wui --scene`. The test `the_machine_one_sky_proves_a_not_of_two_skies_of_one_square_and_no_other` in `machines-tests/tests/demos.rs` runs the machine `one-sky` on px-17 and asserts exit 0, and on a NOT of px-1 and px-16, two forecasts of different squares, and asserts exit 1.
