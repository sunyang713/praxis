# The tracker

The tracker is an example store of a team's project: three goals over time, two people's judgements, four machines, a correction, and a NOT of four facts. The store is written in the vocabulary of work, so [the examples' application](23-web-interface.md#the-examples-application) opens it on its own page, [the approach](23-web-interface.md#the-approach). A second store states a second project in the same vocabulary. Each store is read-only, and each example is one file `claims` of `praxis` commands, one command to a line: a reader with `praxis` installed runs the file line by line in a copy of the example's folder, which contains the example's machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. SPEC is the design: the page states of a claim only what the view determines, and each control is a viewing control over the store.

Both projects, with their people and their dates, are invented for the examples.

## The stores

The log of each built store is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it.

- [tracker](../examples/tracker/claims): a team's project of three goals over time, with two people's judgements, four machines, a correction, and a NOT of four facts; <a href="../../logs/tracker.txt">the log of the built store</a>.
- [tracker-2](../examples/tracker-2/claims): a second project in the same vocabulary, with a claim that two benchmarks are each assigned; <a href="../../logs/tracker-2.txt">the log of the built store</a>.

## The project

A team of two, Ana and Ben, works toward three goals, the goals of the named view `default`: the team blog is live with its first three posts, px-1; the deploy docs move to the docs site, px-27; and the first issue of the newsletter reaches its subscribers, px-48. Each piece of work is a statement in [SMT-LIB](35-smt-lib.md) whose first line is its English and whose assertion gives it a short name in the vocabulary of work:

```smt2
; The blog's domain, blog.example.org, points at the web host.
(declare-fun done (String) Bool)
(assert (= (done "domain") true))
```

A statement that asserts `(= (approved "…") true)` in place of `done` is an approval, which a person gives. What a piece of work needs is the premises of a claim that concludes it, and that claim is the step of the plan that does the work: px-24 concludes that the post 'Why we write claims' is published, px-7, from Ben's approval of it, px-18, and the publish job proves px-24 when it publishes the post. A claim that concludes a milestone from its parts, such as px-10, which concludes the first three posts, px-4, from the three posts, is proved by the plan's reader when the plan is written. The four facts of the contradiction are statements in English, which are no piece of work.

The file writes the plan of each goal as the work reaches it, and runs each machine where the work is done, so the log reads as the project's history. The planner of the projects writes every claim with the key `planner`. Ana and Ben each sign their own judgements with a key of their own, `ana` and `ben`, by lines `praxis sign`, and the feed validator, the site's check, the publish job, and the plan's reader are the four machines.

- **Revised.** px-3, the default theme, and px-6, the launch step that needs it, are set aside, and px-39, the company's theme, with px-42, the launch step that needs it, correct them.
- **The NOT.** px-47 states that the launch day, px-43, Ana's leave, px-44, the review of each post by its author in the week before it is published, px-45, and the publication of the three posts on the launch day, px-46, cannot all be true, and the plan's reader is assigned it.

The store has one named view, `default`. It has the goals px-1, px-27, and px-48 and sets px-3 and px-6 aside. It trusts the two people's keys and the four machines' keys, and assigns each machine its claims. It does not trust the planner's key: a claim that the planner writes is signed and is an intent of what should be true. The view therefore shows where the work stands: a claim has an `accept` there only from Ana, from Ben, or from a machine.

## The machines

Four machines prove the tracker's claims, and none asks a model. Each proves a claim when its statements, each by its whole text with its line of English, are the statements of a claim that the machine's source gives, and exits 1 on any other claim.

- `reader`, the plan's reader, gives three steps that conclude a milestone from its parts, px-10, px-14, and px-38, and the NOT px-47 of the four facts. A claim with one premise more or fewer, or with another conclusion, is another claim, and the reader exits 1 on it.
- `feed-check`, the feed validator, gives px-11, the statement that the feed is well-formed XML.
- `site-check`, the site's check, gives px-13, the statement that the home page has a title. It is assigned px-12 as well, the statement that the home page links to the feed, and exits 1 on it, since the check found no such link.
- `publish`, the publish job, gives px-24, the step from Ben's approval of 'Why we write claims' to the published post.

## The second project

[`examples/tracker-2/claims`](../examples/tracker-2/claims) is a second store in the same vocabulary: Mira and Tom release version 2.0 of a command-line tool, `tally`, px-1, and publish its migration guide, px-18. The planner of the release writes every claim with the key `planner`, and Mira and Tom each sign their own judgements with the keys `mira` and `tom`. Two benchmarks are each assigned the speed of 2.0, px-4: the benchmark on Mira's laptop and the benchmark in CI. A step that built the macOS binaries without their notarization, px-11, is set aside, and px-16, which needs the notarization, corrects it. The store's one named view, `default`, has the goals px-1 and px-18 and sets px-11 aside, and it trusts the keys of Mira, Tom, and the four machines and not the planner's key, as the tracker's does. The approach draws it unchanged, since it reads the vocabulary and not the store's name.

Its four machines read a claim as the tracker's do, by the whole text of each statement. `tests`, the test suite, gives the steps px-9 and px-22, and `release`, the release job, gives the step px-10. `bench-laptop`, the benchmark on Mira's laptop, gives px-4, the statement that `tally` 2.0 sums the file in under 4 seconds. `bench-ci`, the benchmark in CI, gives one statement, the 4.3 seconds that it measured, which the store does not hold, so it exits 1 on px-4.

## In the web interface

The page `approach` is this example's own: its source is [`examples/tracker/approach.rs`](../examples/tracker/approach.rs) with its sheet `approach.css`, beside the file `claims`, and no program of Praxis contains it. In [the examples' application](23-web-interface.md#the-examples-application), the tracker and its second project open on [the approach](23-web-interface.md#the-approach), which draws each piece of work once, by its name, under the goal that needs it and in the lane of its state: what waits on other work, what waits for a person, what is ready to work, and what is done. Each goal has the count of its statements that are done, a line joins each statement that waits to each statement that it waits on, and the statements of a contradiction are joined under the sign ⊥. Under the approach is [the hood](23-web-interface.md#the-hood), which states the view's facts in SPEC's words: each claim as accepted, derived, not accepted, contested, set aside, or in a contradiction, each claim set aside and each goal in its row, and each `sign` with its key and its exit. The queries `*`, `accepted`, `contradiction`, and `work-left` in the search box list the claims in each of those states. The page states nothing that the view does not determine: no state of a claim beyond those, and no order of claims but the log's and the order of derivation. The docs' index links to each published store.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. The check builds neither store, and no test reads a store's claims or its named views.
