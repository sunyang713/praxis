# The picnic

The picnic is the smallest example store: a plan for one Saturday whose statements depend on the weather, and one correction of the forecast. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, because no view reads its statements. The row of the claims set aside changes the view and never the store: it sets a claim aside or restores it, in the page's address alone, as `aside=` or `restore=`. The store shows three things that Praxis does: a statement is derived from accepted statements, a correction is a new claim and the setting aside of the old one, and two accepted statements that cannot both be true are a contradiction.

## The store

[`examples/picnic/claims`](../examples/picnic/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. The store contains 17 statements, 8 claims with a conclusion, and 1 NOT.

- The plan's facts and its conditionals, such as "If rain falls in Riverside Park on Saturday, 19 June 2027, the picnic of that day is under the park's pavilion", are signed with the key `host`, which states exit 0 on each: the host's own judgement.
- "Saturday, 19 June 2027, is dry in Riverside Park", px-2, has a `sign` of exit 0 from the key `thursday-forecast`, and "Rain falls in Riverside Park on Saturday, 19 June 2027, from noon", px-9, has one from the key `friday-forecast`.
- Each claim with premises is proved by the machine `reader`. Two chains lead from the weather to the plan: a dry day implies the lawn, blankets, and the grill, and rain implies the pavilion, its tables, and cold food. Each chain implies the goal, px-16, "The picnic of Saturday, 19 June 2027, has a place, seats for its guests, and a way to serve its food", so the goal has two alternative proofs.
- The NOT of px-2 and px-9 states that the day is not both dry and rainy.

The view file trusts the three keys and the key of the machine `reader`, and names each in the store's words: the host, Thursday's forecast, Friday's forecast, and a reader of the plan. It assigns the machine `reader` the nine claims with premises that the text's `run` line names, sets px-2 aside, and has px-16 as its goal. Friday's forecast corrected Thursday's: the correction is px-9 and the setting aside of px-2.

| View | Accepted statements | Not accepted | In a contradiction |
|---|---|---|---|
| The view file: px-2 set aside | 13: every statement but the dry day and its chain | px-2, px-4, px-6, px-8 | none |
| px-2 restored | all 17 | none | px-2 and px-9 |
| px-2 restored and px-9 set aside | 13: every statement but the rain and its chain | px-9, px-11, px-13, px-15 | none |
| px-2 and px-9 set aside | 8 | px-2, px-9, both chains, and the goal, px-16 | none |

## In the web interface

No view reads the picnic's statements, so the store opens on [the hood](23-web-interface.md#the-hood): the graph of its claims, their premises and conclusions, and their `sign` actions, in SPEC's words.

- The row of the claims set aside lists px-2 with the toggle that restores it, and with a claim in focus it offers to set that claim aside. Each toggle changes `aside` or `restore` in the page's address alone, and before it is pressed the page states the count of the claims that the change would accept, stop accepting, or put in a contradiction.
- A query in the search box, such as `contradiction` or `accepted`, lists the statements in that state at the position of the timeline, and the timeline marks each position at which the answer is not empty.
- The pane says why the claim in focus is accepted or is not. The goal px-16 follows from the pavilion, its tables, and cold food, each a click away. px-2 is set aside though Thursday's forecast signed exit 0 on it, and it could not be true together with Friday's rain.

The address holds the claims set aside and the goals in the same form as the trust: `aside` sets claims aside and `restore` restores them, as `praxis view aside`, `praxis view aside --remove`, and the tool `aside` of `praxis view mcp` do, and `goal` adds goals and `ungoal` removes them, as `praxis view goal` and `praxis view goal --remove` do. The named view's file is never written. The site has the same application, the picnic's log, and its view's file, so each row of the table above is read from the published store as from a served one.

## The tests

No test reads the picnic. `make demo` builds its store for the site.
