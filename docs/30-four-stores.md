# The four first stores

The dinner, the tracker, the fleet, and the decision are the four example stores that Praxis had before the demos. The dinner and the decision are written in English, which no kit reads, so [the web interface](23-web-interface.md) opens each of them on the hood, in SPEC's words; the tracker is written in the vocabulary of work, so it opens on its own view, [the approach](23-web-interface.md#the-approach); and the fleet is a morning of a delivery operation in the vocabulary of a fleet, so it opens on its own view, [the dispatch](23-web-interface.md#the-dispatch), and [The fleet](38-dispatch.md) states it. Each store is read-only, and each example is one file `claims` of `praxis` commands, one command to a line: a reader with `praxis` installed runs the file line by line in a copy of the example's folder, which contains the example's machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. This page states what each store contains. SPEC is the design: the page states of a claim only what the view determines, and each control is a viewing control over the store.

## The stores

The log of each built store is the text that `praxis log` prints for it; `make demo` writes that text into the site, and no file of the tree contains it.

- [dinner](../examples/dinner/claims): NOTs written over a plan, and a correction of one statement of the plan; <a href="../../logs/dinner.txt">the log of the built store</a>.
- [tracker](../examples/tracker/claims): a team's project of three goals over time, with two people's judgements, four machines, a correction, and a NOT of four facts; <a href="../../logs/tracker.txt">the log of the built store</a>.
- [tracker-2](../examples/tracker-2/claims): a second project in the same vocabulary, with a claim that two benchmarks are each assigned; <a href="../../logs/tracker-2.txt">the log of the built store</a>.
- [fleet](../examples/fleet/claims): a morning of four delivery vans on the map of their district; <a href="../../logs/fleet.txt">the log of the built store</a>.
- [decision](../examples/decision/claims): a decision that follows from its reasons, and a second person's objection to one reason; <a href="../../logs/decision.txt">the log of the built store</a>.

### The dinner

A host plans a dinner party and writes every claim with the key `host`: the statements of the plan, px-11, which concludes from the guests and the table that eight people sit at it, and four NOTs. px-12 is the NOT of the eight guests at a table that seats six. px-13 is the NOT of the one main course, roast lamb, and a guest who eats no meat. px-14 is the NOT of the oven's free hours and the hour of the dinner. px-15 states a second main course, a mushroom pie, and px-16 is the NOT of the two main courses and the same guest. The machine `reader` is assigned each claim with premises, and the machine `counter` is assigned each NOT.

The store has two named views, `default` and `one-course`, and each trusts the host's key and the keys of the two machines. The named view `default` sets aside px-6, "The dinner party's only main course is roast lamb.", which px-15 corrects. The named view `one-course` sets nothing aside, so it shows the plan before the correction, with px-6 and the NOT px-13 that names it.

### The tracker

A team of two, Ana and Ben, works toward three goals, the goals of both named views: the team blog is live with its first three posts, px-1; the deploy docs move to the docs site, px-27; and the first issue of the newsletter reaches its subscribers, px-48. Each piece of work is a statement in [SMT-LIB](35-smt-lib.md) whose first line is its English and whose assertion gives it a short name in the vocabulary of work:

```smt2
; The blog's domain, blog.example.org, points at the web host.
(declare-fun done (String) Bool)
(assert (= (done "domain") true))
```

A statement that asserts `(= (approved "…") true)` in place of `done` is an approval, which a person gives. What a piece of work needs is the premises of a claim that concludes it, and that claim is the step of the plan that does the work: px-24 concludes that the post 'Why we write claims' is published, px-7, from Ben's approval of it, px-18, and the publish job proves px-24 when it publishes the post. A claim that concludes a milestone from its parts, such as px-10, which concludes the first three posts, px-4, from the three posts, is proved by the plan's reader when the plan is written. The four facts of the contradiction are statements in English, which are no piece of work.

The file writes the plan of each goal as the work reaches it, and runs each machine where the work is done, so the log reads as the project's history. The planner of the projects writes every claim with the key `planner`. Ana and Ben each sign their own judgements with a key of their own, `ana` and `ben`, by lines `praxis sign`, and the feed validator, the site's check, the publish job, and the plan's reader are the four machines.

- **Revised.** px-3, the default theme, and px-6, the launch step that needs it, are set aside, and px-39, the company's theme, with px-42, the launch step that needs it, correct them.
- **The NOT.** px-47 states that the launch day, px-43, Ana's leave, px-44, the review of each post by its author in the week before it is published, px-45, and the publication of the three posts on the launch day, px-46, cannot all be true, and the plan's reader is assigned it.

The store has two named views, `default` and `sources`. Each has the goals px-1, px-27, and px-48 and sets px-3 and px-6 aside. The named view `default` trusts the planner's key, the two people's keys, and the four machines' keys, and assigns each machine its claims. The named view `sources` trusts the two people's keys and the four machines' keys and not the planner's key, so it shows where the work stands: a claim has an `accept` there only from Ana, from Ben, or from a machine.

### The tracker's second project

[`examples/tracker-2/claims`](../examples/tracker-2/claims) is a second store in the same vocabulary: Mira and Tom release version 2.0 of a command-line tool, `tally`, px-1, and publish its migration guide, px-18. The planner of the release writes every claim with the key `planner`, and Mira and Tom each sign their own judgements with the keys `mira` and `tom`. Two benchmarks are each assigned the speed of 2.0, px-4: the benchmark on Mira's laptop and the benchmark in CI. A step that built the macOS binaries without their notarization, px-11, is set aside, and px-16, which needs the notarization, corrects it. The store's two named views, `default` and `sources`, differ as the tracker's do: each has the goals px-1 and px-18 and sets px-11 aside, and `sources` trusts the keys of Mira, Tom, and the four machines and not the planner's key. The approach draws it unchanged, since it reads the vocabulary and not the store's name.

### The fleet

A dispatcher runs four vans through one morning. Each fact is a statement in SMT-LIB that is assigned to a named source, and each derivation is assigned to z3. [The fleet](38-dispatch.md) states the store, its rules, its two named views, its second text, and its view of the web interface.

### The decision

A team decides to move its build cache to SQLite. Lena writes the decision and its reasons with the key `lena`: the goal px-10 follows from three reasons, and each reason follows in turn from two statements. A second person, Omar, writes his objection with a key of his own, `omar`: that twelve runners write to the cache at once, px-15, that SQLite does not fit that pattern, px-16, that the two imply px-18, "SQLite does not fit the build cache's access pattern.", and two NOTs, px-17 of px-1 with px-15 and px-20 of px-3 with px-18. The machine `reader` is assigned each claim with premises but px-14, and the lines `praxis work` run it on px-11, px-12, px-13, px-17, px-19, and px-20. The store has two named views, each with the goal px-10. The named view `default` is Lena's view: it trusts the keys of both people and the key of `reader`. The named view `without-omar` trusts Lena's key and the key of `reader`, and not Omar's key, so Omar's `sign` actions do not count there, and it shows the decision without his objection.

## In the web interface

No view reads the statements of the dinner and the decision, so each opens on [the hood](23-web-interface.md#the-hood), which states the view's facts in SPEC's words: each claim as accepted, derived, not accepted, contested, set aside, or in a contradiction, each claim set aside and each goal in its row, and each `sign` with its key and its exit. The tracker and its second project open on [the approach](23-web-interface.md#the-approach), which places each piece of work by its state and its distance from done under the goal that needs it, and the hood is under them. The fleet and its second text open on [the dispatch](23-web-interface.md#the-dispatch), which draws each vehicle, range, assignment, and conflict on a map of the area that the store states, and the hood is under them too. The queries `*`, `accepted`, `contradiction`, and `work-left` in the search box list the claims in each of those states. The page states nothing that the view does not determine: no state of a claim beyond those, and no order of claims but the log's and the order of derivation. The docs' index links to each published store.

## The tests

`make check` builds each of the five stores from nothing by running its file `claims`, runs `praxis verify` on it, and runs `praxis log` on it. No test reads a store's claims or its named views. `make demo` builds each store and writes its log for the site.
