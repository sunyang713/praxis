# The four first stores

The dinner, the tracker, the fleet, and the decision are the four example stores that Praxis had before the demos. No kit reads their statements, so [the web interface](23-web-interface.md) reads each by the six views that every store has, in the raw words; earlier builds read three of them under the themes `tracker`, `changes`, and `argument`, which drew no kit's relation and were removed. Each store is read-only, and `examples/make` builds it from its file `claims` with the store's view file beside it. This page states what each store contains, and it is the specification that the test of the four stores is held to. SPEC is the design: a page states of a claim only what the view determines, and each control is a viewing control over the store.

## The stores

| Store | What it shows | Claims | Accepted in the view file |
|---|---|---|---|
| [dinner](../examples/dinner/claims) | Contradictions found in a plan, and a correction that ends one | 16 | 11 |
| [tracker](../examples/tracker/claims) | A goal, the work left under it, and a correction of a requirement | 21 | 10 |
| [fleet](../examples/fleet/claims) | A correction of a premise, and what is no longer derived after it | 14 | 9 |
| [decision](../examples/decision/claims) | A decision derived from its reasons, and a second key's objection that contradicts one | 20 | 20 |

### The dinner

A host plans a dinner party in 10 statements, with one claim that concludes the count of the people at the table and four NOTs. The view file sets aside px-6, "The dinner party's only main course is roast lamb.", which px-15 corrects with a second main course. Eight guests at a table of six is a contradiction, px-12, in the view file, and px-12 is contested: the machine `reader` proves it and the machine `counter` does not. The machine `reader` does not prove px-11, which concludes from the guests and the table that eight people sit at it, so that count, px-10, is not accepted; px-14 and px-16, the NOTs of the oven and of the mushroom pie, are not proved either. The NOT px-13, of the one main course and a guest who eats no meat, is a contradiction when px-6 is restored and none in the view file.

### The tracker

A team launches a blog. The goal is px-1, "The team blog is launched.", which px-14 concludes from four requirements and px-16 from the corrected four. The view file sets aside px-3, the default theme, and px-14. The work left is what the goal needs and the view neither accepts nor sets aside, 9 claims: the goal; px-6, the third post, and px-15, the company's theme, which no machine proves; px-9, the home page's link to its feed, which the site's check does not prove; px-7 and px-11, that the first three posts are published and that the site passes its checks; and px-12, px-13, and px-16, which conclude px-7, px-11, and the goal. The second post, px-5, is proved under the build's second key alone, so it is work left when that key is not trusted. The NOT px-21, of the launch day, the author's leave, the review of each post, and the posts' publication on the launch day, is a contradiction of four accepted statements.

### The fleet

An operator computes a fleet's capacity. The view file sets aside px-1, "The fleet has 100 nodes", and px-4, the capacity that followed from it; px-10 corrects the count to 50 nodes, and the capacity px-12 is derived from it. The goal px-8, "The fleet serves its peak load", is derived from the capacity of 100,000 when px-1 and px-4 are restored, and is not accepted in the view file: the calculator does not prove px-13, which concludes it from the capacity of 50,000 and the peak load of 60,000. The work left is px-8, px-13, and px-11, which concludes the capacity of 100,000 from 50 nodes and which the calculator does not prove.

### The decision

A team decides to move its build cache to SQLite. The goal px-10 is derived from three reasons, each derived in turn. Under the build's second key, a second person's machine, `omar`, proves that twelve runners write to the cache at once, px-15, and that SQLite does not fit that pattern, px-16, and the machine `reader` proves px-19, that the two imply px-18, "SQLite does not fit the build cache's access pattern." The view file trusts both keys, so every claim is accepted, and px-17 and px-20 are contradictions: of px-1 with px-15, and of px-3 with px-18. With the second key not trusted, the decision is derived with no contradiction.

## What the views show

The list, the pane of a claim, the graph, the board, and the breakdown state the view's facts in SPEC's words. For each store, the page in the view's file shows the counts of the table above, the claims set aside as set aside, each goal as a goal with the work left under it, each contradiction with its premises, and each `sign` with its machine and its exit. A page states nothing that the view does not determine: no state of a claim beyond accepted, not accepted, contested, set aside, and in a contradiction, and no order of claims but the log's and the relations'.

## The published pages

`praxis wui --site` writes each store in the views that apply to it, which for these four are the list, the sources, the graph, the board, and the breakdown, and the docs' index links to each of the four stores.

## The test

The test `the_four_first_stores_show_in_the_views_of_every_store_what_their_page_states` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads each store's pages with `praxis wui --page`. It asserts, from each page's own marks, the counts of the table above, as the lists of the queries `*` and `accepted` count them, and each sentence of the store's section: the claims set aside, the goals and the board's counts of the claims that they need and of the work left, the lanes of the dinner's board, the contradictions and their premises, the claims that a machine does not prove, and, for the tracker and the decision, the page with the second key not trusted, in which the tracker's second post is work left and the decision shows no contradiction. It asserts that the dinner's list shows each claim in the log's order, in a state that the view determines, and it reports every difference that it finds at once.
