# The schools

The schools is an example store in which three schools of philosophy answer one question, whether a human act is free: 9 statements, 4 steps of argument, and 4 NOTs. The store is read-only, and [the web interface](23-web-interface.md) reads it by the views that every store has, with the shared control of the trust to drop and to add each school's machine. The schools show one thing that Praxis does: a view is a function of the machines that its reader trusts, so each school alone is a consistent view of the same log, and a reader who trusts two schools reads a contradiction.

## The store

[`examples/schools/claims`](../examples/schools/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it.

| Claim | Statement |
|---|---|
| px-1 | Every event, human acts among them, is necessitated by earlier events and the laws of nature. |
| px-2 | If every event is necessitated by earlier events and the laws of nature, no human act is free. |
| px-3 | Some human acts are free. |
| px-4 | No human act is free. |
| px-5 | Some events are not necessitated by earlier events and the laws of nature. |
| px-6 | A human act is free when it comes from the agent's own reasons and nothing forces it. |
| px-7 | A person is morally responsible only for a free act. |
| px-8 | No person is morally responsible for any act. |
| px-9 | Some persons are morally responsible for some acts. |

Four claims with premises are the steps: px-10 derives px-4 from px-1 and px-2, px-11 derives px-3 from px-9 and px-7, px-12 derives px-5 from px-2 and px-3, and px-13 derives px-8 from px-4 and px-7. Four claims are NOTs: px-14 of px-1, px-2, and px-3; px-15 of px-3 and px-4; px-16 of px-1 and px-5; and px-17 of px-8 and px-9.

Four machines sign them under one key, and none asks a model. Each of the first three is a school: it proves each statement that the school holds, by a list, and exits 1 on any other statement.

| Machine | Proves | Run also on, and exits 1 |
|---|---|---|
| `hard-determinist` | px-1, px-2, px-7 | px-9 |
| `libertarian` | px-2, px-7, px-9 | px-1 |
| `compatibilist` | px-1, px-6, px-7, px-9 | px-2 |
| `logician` | px-10 to px-17, each step and each NOT | |

The machine `logician` proves any claim with premises and exits 77 on a statement, so it holds no thesis. The view file trusts the four machines and both keys, has no goal, and sets nothing aside. The log has 38 actions: a `claim` for each of the 17 claims and 21 `sign`s.

| Schools trusted, with `logician` | Accepted statements | Statements in a contradiction | Contested |
|---|---|---|---|
| `hard-determinist` | px-1, px-2, px-4, px-7, px-8 | none | none |
| `libertarian` | px-2, px-3, px-5, px-7, px-9 | none | none |
| `compatibilist` | px-1, px-3, px-6, px-7, px-9 | none | none |
| `hard-determinist`, `libertarian` | all but px-6 | px-1, px-2, px-3, px-4, px-5, px-8, px-9 | px-1, px-9 |
| `hard-determinist`, `compatibilist` | all 9 | the same 7 | px-2, px-9 |
| `libertarian`, `compatibilist` | all 9 | the same 7 | px-1, px-2 |
| all three, the view file | all 9 | the same 7 | px-1, px-2, px-9 |

A claim is contested when a trusted machine proved it and another trusted machine did not, and a contested claim stays accepted.

## The views

No kit reads the schools' statements, so the store has no view of its own: the web interface offers it the six views that every store has, in the raw words, and opens it in the list. Earlier builds drew the schools under a theme `schools`, which drew no kit's relation and was removed.

- The shared control of the trust lists each machine and each key that the log names, each a link that drops it from the page's trust or adds it, by the address parameters `drop=` and `add=`. Dropping two schools' machines leaves the third school alone, and a machine that is no school keeps its trust, as does a key.
- The list, with the query `(intersect accepted (minus * (image (converse premise) *)))`, lists the accepted statements under the page's trust, and with `contradiction` or `contested` in place of `accepted`, the statements in a contradiction and the contested statements.
- The right pane of a statement names the machines that proved it and that did not, the claims that derive it, and the NOTs that put it in a contradiction.

## The published pages

`praxis wui --site` writes the schools in the view's file alone, as 101 pages: the list, the sources, the board, the breakdown, the graph at each action of the log, and a pane for each claim. A written page changes no trust, so each row of the third table above but the last is read from a served store. The docs' index links to the published store.

## The test

The test `the_schools_are_read_by_the_views_that_every_store_has_under_each_trust` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the list with `praxis wui --page` under each trust of the third table above, by `drop=` of the other schools' machines. It asserts the accepted statements, the statements in a contradiction, and the contested statements of each row, that the schools open in the list in the raw words, and that the store has no view `schools`. A second test, `the_machine_libertarian_proves_px_9_and_not_px_1`, runs the machine `libertarian` on px-9 and asserts exit 0, and on px-1 and asserts exit 1.
