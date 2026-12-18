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

- A row at the top names each school of the store by the first line of its trace or, without one, by its short hash, with a mark for trusted or not trusted. Each school has two controls. The first drops the school from the trusted machines or adds it, by the address parameters `drop=` and `add=` that every page has. The second, "only", drops every other school. A machine that is no school keeps its trust under both controls. One more control returns to the view file's trust.
- The heading counts, such as "2 of 3 schools trusted, 8 of 9 statements accepted, 7 in a contradiction".
- Under the heading the page draws each claim without premises in the log's order, with its state. Beside an accepted statement the page names each trusted school that proved it and each trusted school that did not, or names the step that derives it and the step's premises. A statement that is not accepted is gray. A contested statement and a statement in a contradiction have the marks and the colours that every theme gives them, and a statement in a contradiction names the statements that share its NOT.
- A click on a statement puts the focus on its claim, and the right pane shows the claim in full, as in every theme.
- Each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme reuse an existing theme's renderings.

## The published pages

`praxis wui --site` writes the argument of each store in the view's file, with each single school dropped, and with each school alone, so the row's controls are links between written pages: 7 pages of argument for the schools. A control that leads to a trust with no written page is drawn without a link. A pane for each claim is written in the view's file. The docs' index links to the published argument of the schools.

## The test

A test in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the argument's pages with `praxis wui --page`. It asserts each row of the third table above from the page's own marks: the accepted statements, the statements with the mark of a contradiction, and the contested statements. It asserts that the page of `hard-determinist` alone names px-10 and its premises beside px-4, and that a written site contains the 7 pages of argument, each linked from the row of the page in the view's file or of a page that it links to. A second test runs the machine `libertarian` on px-9 and asserts exit 0, and on px-1 and asserts exit 1.
