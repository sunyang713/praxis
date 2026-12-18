# The four first stores

The dinner, the tracker, the fleet, and the decision are the four example stores that Praxis had before the demos, and each is shown by one of the four first themes of [the web interface](23-web-interface.md): `raw`, `tracker`, `changes`, and `argument`. Each store is read-only, `examples/make` builds it from its file `claims` with the store's view file beside it, and each theme serves every store. This page states what each store contains and what its theme shows of it, and it is the specification that the themes and their test are held to. SPEC is the design: a theme's page states of a claim only what the view determines, in the theme's words for SPEC's words, and each control is a viewing control over the store.

## The stores

| Store | Theme | What it shows | Claims | Accepted in the view file |
|---|---|---|---|---|
| [dinner](../examples/dinner/claims) | `raw` | Contradictions found in a plan, and a correction that ends one | 16 | 11 |
| [tracker](../examples/tracker/claims) | `tracker` | A goal, the work left under it, and a correction of a requirement | 21 | 10 |
| [fleet](../examples/fleet/claims) | `changes` | A correction of a premise, and what is no longer derived after it | 14 | 9 |
| [decision](../examples/decision/claims) | `argument` | A decision derived from its reasons, and a second key's objection that contradicts one | 20 | 20 |

### The dinner

A host plans a dinner party in 10 statements, with one claim that concludes a count of seats and four NOTs. The view file sets aside px-6, "The dinner party's only main course is roast lamb.", which px-15 corrects with a second main course. Eight guests at a table of six is a contradiction, px-12, in the view file. The NOT px-13, of the one main course and a guest who eats no meat, is a contradiction when px-6 is restored and none in the view file.

### The tracker

A team launches a blog. The goal is px-1, "The team blog is launched.", which px-14 concludes from four requirements and px-16 from the corrected four. The view file sets aside px-3, the default theme, and px-14. The work left is what the goal needs and the view does not accept: the second post is proved under the build's second key, the third post and the company's theme are proved by no machine. The NOT px-21, of the launch day, the author's leave, and the review of each post, is a contradiction of four accepted statements.

### The fleet

An operator computes a fleet's capacity. The view file sets aside px-1, "The fleet has 100 nodes", and px-4, the capacity that followed from it; px-10 corrects the count to 50 nodes, and the capacity px-12 is derived from it. The goal px-8, "The fleet serves its peak load", was derived before the correction and is not accepted after it: no accepted claim concludes it from the capacity of 50,000.

### The decision

A team decides to move its build cache to SQLite. The goal px-10 is derived from three reasons, each derived in turn. A second person, under the build's second key, states that twelve runners write to the cache at once, px-15, and that SQLite does not fit that pattern, px-16. The view file trusts both keys, so every claim is accepted, and px-17 and px-20 are contradictions: of px-1 with px-15, and of px-3 with px-18. With the second key not trusted, the decision is derived with no contradiction.

## What a theme shows

Each theme's list, its pane of a claim, its graph, its board, and its other renderings state the view's facts in the theme's words. For each store in its theme, the page in the view's file shows the counts of the table above, the claims set aside as set aside, each goal as a goal with the work left under it, each contradiction with its premises, and each `sign` with its machine and its exit. A page states nothing that the view does not determine: no state of a claim beyond accepted, not accepted, contested, set aside, and in a contradiction, and no order of claims but the log's and the relations'.

## The published pages

`praxis wui --site` writes each store in each theme, and the docs' index links to each of the four stores in its theme.

## The test

A test in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads each store's pages in its theme with `praxis wui --page`. It asserts, from each page's own marks, the counts of the table above and each sentence of the store's section: the claims set aside, the goals, the work left, the contradictions and their premises, and, for the decision, that the page with the second key not trusted shows no contradiction and the goal accepted.
