# The picnic

The picnic is the smallest example store: a plan for one Saturday whose statements depend on the weather, and one correction of the forecast. The store is read-only, and [the web interface](23-web-interface.md) reads it by the views that every store has: no kit reads its statements, so it has no view of its own. The shared control of the claims set aside changes the view and never the store: it sets a claim aside or restores it, in the page's address alone, as `aside=` or `restore=`. The store shows three things that Praxis does: a statement is derived from accepted statements, a correction is a new claim and the setting aside of the old one, and two accepted statements that cannot both be true are a contradiction.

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

## The views

No kit reads the picnic's statements, so the store has no view of its own: the web interface offers it the six views that every store has, in the raw words, and opens it in the list. Earlier builds drew the picnic under a theme `checklist`, which drew no kit's relation and was removed.

- The list, with the query `(intersect accepted (minus * (image (converse premise) *)))`, lists the accepted statements of each row of the table above, and with `contradiction` in place of `accepted`, the statements in a contradiction.
- The shared control of the claims set aside lists px-2 with the link "restore", and with a claim in focus it offers "set aside" for that claim. Each link changes `aside=` or `restore=` in the page's address, and the controls then show "view changed".
- The board sorts each claim that is not accepted into the lanes Not needed, Work left, Not proved, and Set aside, and the graph draws each statement as the board's card and each claim with premises as a small mark.
- The right pane shows the claim in focus in full.

## Claims set aside and goals in a page's address

A page's address names a change to the claims that the view sets aside and to its goals, in the same form as the change of trust: a parameter that adds members to the named view's set and a parameter that removes members from it, each a list of claims by number. `aside=` sets claims aside and `restore=` restores them, the words of `praxis aside` and of the MCP server's tool `trust`; `goal=` adds goals and `ungoal=` removes them, as `praxis goal` and `praxis goal --remove` do. The parameters hold in every view, a choice of another view keeps them as it keeps `add=` and `drop=`, and the named view's file is never written. The shared controls show "view changed".

## The published pages

`praxis wui --site` writes the picnic in the view's file alone, as 128 pages: the list, the sources, the board, the breakdown, the graph at each action of the log, and a pane for each claim. A static site has no server to compute a view, and a written page draws the shared controls without the links that would change the view, so the rows of the table above other than the first are read from a served store. The docs' index links to the published store.

## The test

The test `the_picnic_is_read_by_the_views_that_every_store_has` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the list with `praxis wui --page` at the address of each row of the table above. It asserts the accepted statements and the statements in a contradiction of each row, that the picnic opens in the list in the raw words, that a page whose address restores px-2 shows "view changed", and that the store has no view `checklist`. The test `praxis_wui_site_writes_for_each_store_only_the_views_that_apply` asserts the count of pages of each store.
