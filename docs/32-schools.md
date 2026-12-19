# The schools

The schools is an example store in which three schools of philosophy answer one question, whether a human act is free: 9 statements, 4 steps of argument, and 4 NOTs. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, with the row of the trust to drop and to add each school's machine. The schools show one thing that Praxis does: a view is a function of the machines that its reader trusts, so each school alone is a consistent view of the same log, and a reader who trusts two schools reads a contradiction.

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

## In the web interface

No view reads the schools' statements, so the store opens on [the hood](23-web-interface.md#the-hood).

- The row of the trust lists each machine and each key that the log names, each a toggle that drops it from the page's trust or adds it, by the parts `drop` and `add` of the address. Dropping two schools' machines leaves the third school alone, and a machine that is no school keeps its trust, as does a key. Before a toggle is pressed, the page states the count of the claims that the change would stop accepting and of those that it would put in a contradiction.
- The queries `accepted`, `contradiction`, and `contested` in the search box list the statements in each state under the page's trust.
- The pane of a statement in focus says why it is accepted or is not by the names of the schools that proved it or did not, as "proved by a hard determinist, signed by the student", lists by their text the premises that it follows from and the claims that it cannot be true together with, and lists the claims that follow from it.

The site has the same application, so each row of the third table above is read from the published store as from a served one.

## The tests

The test `the_scene_of_each_example_store_draws_at_three_positions_in_both_orders` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and draws the schools' scene with `praxis wui --scene`. The test `the_machine_libertarian_proves_px_9_and_not_px_1` in `machines-tests/tests/demos.rs` runs the machine `libertarian` on px-9 and asserts exit 0, and on px-1 and asserts exit 1.
