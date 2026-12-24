# The four first stores

The dinner, the tracker, the fleet, and the decision are the four example stores that Praxis had before the demos. The dinner and the decision are written in English, which no kit reads, so [the web interface](23-web-interface.md) opens each of them on the hood, in SPEC's words; the tracker is written in the vocabulary of work, so it opens on its own view, [the approach](23-web-interface.md#the-approach); and the fleet is a morning of a delivery operation in the vocabulary of a fleet, so it opens on its own view, [the dispatch](23-web-interface.md#the-dispatch), and [The fleet](38-dispatch.md) states it. Each store is read-only, and `examples/make` builds it from its file `claims` with the store's view file beside it. This page states what each store contains. SPEC is the design: the page states of a claim only what the view determines, and each control is a viewing control over the store.

## The stores

| Store | What it shows | Claims | Accepted in the view file |
|---|---|---|---|
| [dinner](../examples/dinner/claims) | Contradictions found in a plan, and a correction that ends one | 16 | 11 |
| [tracker](../examples/tracker/claims) | A team's project of three goals over time: work landed, ready, blocked, and waiting for a person, a correction, and a contradiction | 57 | 27 |
| [tracker-2](../examples/tracker-2/claims) | A second project in the same vocabulary, with a claim that two machines disagree on | 28 | 9 |
| [fleet](../examples/fleet/claims) | A morning of four delivery vans on the map of their district, with a contested position and two conflicts at one place | 109 | 108 |
| [decision](../examples/decision/claims) | A decision derived from its reasons, and a second key's objection that contradicts one | 20 | 20 |

### The dinner

A host plans a dinner party in 10 statements, with one claim that concludes the count of the people at the table and four NOTs. The view file sets aside px-6, "The dinner party's only main course is roast lamb.", which px-15 corrects with a second main course. Eight guests at a table of six is a contradiction, px-12, in the view file, and px-12 is contested: the machine `reader` proves it and the machine `counter` does not. The machine `reader` does not prove px-11, which concludes from the guests and the table that eight people sit at it, so that count, px-10, is not accepted; px-14 and px-16, the NOTs of the oven and of the mushroom pie, are not proved either. The NOT px-13, of the one main course and a guest who eats no meat, is a contradiction when px-6 is restored and none in the view file.

### The tracker

A team of two, Ana and Ben, works toward three goals, the goals of the view file: the team blog is live with its first three posts, px-1; the deploy docs move to the docs site, px-27; and the first issue of the newsletter reaches its subscribers, px-48. Each piece of work is a statement in [SMT-LIB](35-smt-lib.md) whose first line is its English and whose assertion gives it a short name in the vocabulary of work:

```smt2
; The blog's domain, blog.example.org, points at the web host.
(declare-fun done (String) Bool)
(assert (= (done "domain") true))
```

A statement that asserts `(= (approved "…") true)` in place of `done` is an approval, which a person gives. What a piece of work needs is the premises of a claim that concludes it, and that claim is the step of the plan that does the work: px-24 concludes that the post 'Why we write claims' is published, px-7, from Ben's approval of it, px-18, and the publish job proves px-24 when it publishes the post. A claim that concludes a milestone from its parts, such as px-10, which concludes the first three posts, px-4, from the three posts, is proved by the plan's reader when the plan is written. The four facts of the contradiction are statements in English, which are no piece of work.

The text writes the plan of each goal as the work reaches it, and runs each machine where the work is done, so the log reads as the project's history in 82 `sign` actions: 57 that write a claim, and 25 of Ana's and Ben's judgements and of the machines' exits. At the end of the log, in the view file:

- **Done.** 27 claims are accepted, among them the domain, the company's theme, the first post with Ben's approval of it, Ana's approval of the second post, the feed, the home page's title, the docs site, and the three ported pages.
- **Ready.** The second post, which the publish job can publish now that Ana approved it; Ana's draft of the third post; the signup form; and the check of the links of the ported pages.
- **Blocked.** The third post waits on Ben's approval, which waits on Ana's draft; the first three posts wait on the second and the third; the blog's launch, 4 steps from done, waits on them and on the site's checks; and the newsletter's first issue, 6 steps from done, waits through its test send and its draft on the first three posts.
- **Waits for a person.** The on-call lead's approval of the ported on-call page, px-32, and counsel's approval of the privacy note, px-51, are ready; the home page's link to its feed, px-12, is a claim that the site's check did not prove, so a person revises it; and px-47 is a contradiction.
- **Revised.** px-3, the default theme, and px-6, the launch step that needs it, are set aside, and px-39, the company's theme, with px-42, the launch step that needs it, correct them.
- **The contradiction.** px-47 states that the launch day, px-43, Ana's leave, px-44, the review of each post by its author in the week before it is published, px-45, and the publication of the three posts on the launch day, px-46, cannot all be true, and the plan's reader proves it.

Ana and Ben each sign their own judgements with a key of their own, and the feed validator, the site's check, the publish job, and the plan's reader are the four machines. The view file names the two people's keys and the four machines' keys and trusts the six, assigns each of the four machines the claims of its `run` lines, sets px-3 and px-6 aside, and has the goals px-1, px-27, and px-48.

### The tracker's second project

[`examples/tracker-2/claims`](../examples/tracker-2/claims) is a second store in the same vocabulary: Mira and Tom release version 2.0 of a command-line tool, `tally`, px-1, and publish its migration guide, px-18. It holds 28 claims, 9 of them accepted in its view file. Two benchmarks disagree on the speed of 2.0, px-4: the benchmark on Mira's laptop proves it and the benchmark in CI does not, so it is contested and waits for a person to decide on it. A step that built the macOS binaries without their notarization, px-11, is set aside, and px-16, which needs the notarization, corrects it. The changelog and the Apple certificate are ready, Tom's approval of the migration guide waits for him, and the front page and the install page are needed by no goal. The approach draws it unchanged, since it reads the vocabulary and not the store's name.

### The fleet

A dispatcher runs four vans through one morning. Each fact is a statement in SMT-LIB that a named source proves, each derivation is proved by z3, and the view file trusts the keys of all eight machines. At the end, every claim but one is accepted, two reports of one van are contested, and two NOTs of the quarry's assignments are contradictions. [The fleet](38-dispatch.md) states the store, its rules, its second text, and its view.

### The decision

A team decides to move its build cache to SQLite. Lena writes the decision and its reasons with the key `lena`, 14 claims: the goal px-10 follows from three reasons, and each reason follows in turn from two statements. A second person, Omar, writes his objection with a key of his own, 6 claims: that twelve runners write to the cache at once, px-15, that SQLite does not fit that pattern, px-16, that the two imply px-18, "SQLite does not fit the build cache's access pattern.", and two NOTs, px-17 of px-1 with px-15 and px-20 of px-3 with px-18. The machine `reader` proves six of the nine claims with premises, so the log has 26 actions. The store has two named views, each with the goal px-10. The named view `default` is Lena's view: it trusts the keys of both people and the key of `reader`, so all 20 claims are accepted, and px-1, px-3, px-15, and px-18 are in a contradiction. The named view `without-omar` trusts Lena's key and the key of `reader`, and not Omar's key: px-15, px-16, and px-18 are not accepted there, the other 17 claims are accepted, and no claim is in a contradiction. [`examples/texts/decision/log`](../examples/texts/decision/log) is the text that `praxis log` prints for the built store, and [`examples/texts/decision/views`](../examples/texts/decision/views) lists how each claim reads in each of the two named views.

## In the web interface

No view reads the statements of the dinner and the decision, so each opens on [the hood](23-web-interface.md#the-hood), which states the view's facts in SPEC's words: each claim as accepted, derived, not accepted, contested, set aside, or in a contradiction, each claim set aside and each goal in its row, and each `sign` with its key and its exit. The tracker and its second project open on [the approach](23-web-interface.md#the-approach), which places each piece of work by its state and its distance from done under the goal that needs it, and the hood is under them. The fleet and its second text open on [the dispatch](23-web-interface.md#the-dispatch), which draws each vehicle, range, assignment, and conflict on a map of the area that the store states, and the hood is under them too. The queries `*`, `accepted`, `contradiction`, and `work-left` in the search box list the claims that the table above counts. The page states nothing that the view does not determine: no state of a claim beyond those, and no order of claims but the log's and the order of derivation. The docs' index links to each published store.

## The tests

`make check` builds the decision's store from nothing with `examples/make`, runs `praxis verify` on it, and refuses a difference between the two texts of the built store and the files of `examples/texts/decision`. `make check` and `make demo` build each store that has texts in `examples/texts`, and the dinner, the tracker, the fleet, and their second texts have none.
