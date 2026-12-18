# The schools

The schools is an example store in which three schools of philosophy answer one question, whether a human act is free: 9 statements, 4 steps of argument, and 4 NOTs. The store is read-only, and the theme `schools` of [the web interface](23-web-interface.md) draws it as the argument under a row of the machines that the view trusts. The schools show one thing that Praxis does: a view is a function of the machines that its reader trusts, so each school alone is a consistent view of the same log, and a reader who trusts two schools reads a contradiction.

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

## The theme `schools`

The theme is one more theme of the web interface. It serves any store, every other theme serves the schools, and it has no state of its own. It obeys the rules that the other themes obey: the type, the spacing, the lines, and the colours are the web interface's own, and the theme's sheet only arranges.

The theme calls a machine a school when the machine signed a claim without premises. The theme's list, `/`, is the argument.

- A row at the top names each school of the store, in the order of its first `sign` in the log, by its short hash, with the statements that it proved and that it did not prove in the log, and with a box that is checked when the page's view trusts it. The store keeps no trace of a run, so no page can name a school by the first line of its trace, and the short hash and the statements that the school signed name it in its place. Each school has two controls, each a link. The first, "drop" or "add", drops the school from the trusted machines or adds it, by the address parameters `drop=` and `add=` that every page has. The second, "only", drops every other school, and adds this one when the view does not trust it. A machine that is no school keeps its trust under both controls, and so does a key. One more control, "the view's trust", returns to the view file's trust, on a page whose address changes the trust.
- The heading counts, such as "2 of 3 schools trusted, 8 of 9 statements accepted, 7 in a contradiction", and says "none in a contradiction" when no statement is in one.
- Under the heading the page draws each claim without premises in the log's order, with its state. Beside an accepted statement the page names each trusted school that proved it and each trusted school that did not, in a line "proved by …; not proved by …" of the schools' short hashes, and, when no trusted school proved it, the step that derives it and the step's premises, in a line such as "derived by px-10 from px-1 and px-2". A statement that is not accepted is gray. A contested statement and a statement in a contradiction have the marks and the colours that every theme gives them, and a statement in a contradiction names the statements that share its NOT, in a line "in a contradiction with …".
- A click on a statement puts the focus on its claim, and the right pane shows the claim in full, as in every theme.
- Each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme reuse the theme `raw`'s renderings, in the theme's words: the board, the graph, the breakdown, the sources, the levels, a search, and the pane.

## The published pages

`praxis wui --site` writes the argument of each store in the view's file, with each single school that the view's file trusts dropped, and with each school alone, so the row's controls are links between written pages: 7 pages of argument for the schools. A control that leads to a trust with no written page is drawn without a link, and the page says so under the row. The argument at a change of trust is in the folder `drop/HASH/`, `add/HASH/`, or `drop/HASH/add/HASH/` of the theme's folder, where HASH is the SHA-256 of the parameter's value: the value names each machine by its 64-digit hash, and a list of them would outgrow the 255 bytes of a folder's name. A pane for each claim is written in the view's file, and a link from the argument at another trust to another rendering, theme, or store leads to that page in the view's file. A store of s schools has at most 1 + 2s pages of argument, so its theme `schools` holds at most its pages of the theme `raw` and 2s more. `make site` writes the schools' theme `schools` as 107 pages, and the theme of the other example stores as 103 pages for the Constitution, 105 for the decision, 87 for the dinner, 76 for the fleet, 134 for the picnic, 587 for the Sudoku, 104 for the tracker, and 110 for the weather. The docs' index links to the published argument of the schools.

## The test

The test `the_schools_show_each_trust_of_the_argument_by_their_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the argument's pages with `praxis wui --page`. It follows the controls of the row from the page in the view's file, and asserts each row of the third table above from the page's own marks: the schools that the row marks trusted, the heading, the accepted statements, the statements with the mark of a contradiction, and the contested statements. It asserts that the page of `hard-determinist` alone names px-10 and its premises beside px-4. It writes every example store as `make site` does, and asserts that the written site contains the 7 pages of argument, each linked from the row of the page in the view's file or of a page that it links to, that each store's theme `schools` numbers at most its pages of the theme `raw` and two for each of its schools, and that each store's site holds the count of pages that this page states. A second test, `the_machine_libertarian_proves_px_9_and_not_px_1`, runs the machine `libertarian` on px-9 and asserts exit 0, and on px-1 and asserts exit 1.
