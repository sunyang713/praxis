# Two machines on one claim

Any machine may run on any claim. When a second machine runs on the claims that a first machine ran on, each claim on which the two return different exits is contested in the view of an agent that trusts both machines' keys: one trusted key signed exit 0 on the claim and another signed exit 1. The skill `praxis-ingest` runs two machines, `solver` on each NOT of its search and `entails` on the NOT that the search finds, and `solver` on each NOT of a pair that `entails` proves, where a NOT is a claim with premises and no conclusion, which states that its premises are not all true. The two machines fail in different ways. The query `contested` lists each claim on which they disagree.

```mermaid
flowchart LR
  accTitle: One NOT, two machines, contested
  N{{"NOT {a, b}<br/>contested"}}:::contested
  E[["entails: a model reads the statements"]]
  S[["solver: a model translates, z3 decides"]]
  N ---|proved, exit 0| E
  N ---|not proved, exit 1| S
  classDef contested fill:#fff3cd,stroke:#b58900,color:#000
```

The hexagon is the NOT, and each line is a `sign` that counts, labeled proved or not proved. Yellow, labeled "contested", is a claim that one machine with a trusted key proved and another did not. The diagram is drawn by hand.

## The two machines

| Machine | Proves a NOT by | Fails by |
|---|---|---|
| `entails` | Asking a model whether the premises can all be true together | How the model reads the words, which can differ from one run to the next |
| `solver` | Asking a model to translate each statement into SMT-LIB, then asking z3, which Praxis links into the machine, whether the translation can be satisfied | A translation that loses or adds a meaning |

`solver`'s trace lists `z3`'s unsat core, the premises that cannot all be true together. Zhou et al. found that, where a model translates statements for a solver, "contradictory hypotheses are usually due to language model translation mistakes" [1]. For that reason, `solver` exits 1, and so proves nothing, when `z3` reports an error before its result and when the translation contains a different number of assertions than the claim has statements. When `z3` answers `unknown` or reaches its limit of 30 seconds, `solver` reaches no certain answer and exits 1, and the trace's first line names `z3`'s answer.

A third machine, `smt-decides`, asks no model. It reads statements that are already SMT-LIB and gives z3 those statements as written, so its proof rests on no translation, and it does not prove a claim in English, on which it exits 1. [SMT-LIB statements](35-smt-lib.md) gives the text that it reads.

## Reading where they disagree

List the contested claims in a named view that trusts both machines' keys, such as the named view `compare` that [Comparing a machine with another](#comparing-a-machine-with-another) makes:

```sh
praxis query --view compare contested
```

A contested NOT is accepted, because a trusted key signed exit 0 on it, so its premises are in a contradiction once they are all accepted. SPEC says "Two counting `sign` actions on a claim, one of exit 0 and one of exit 1, make it contested, and nothing resolves it." Read the traces of the two runs, which `praxis work` prints on its standard error: each trace contains the model's reasons for its machine's exit. Then set a premise or the NOT aside, as [Giving up a claim](18-giving-up-a-claim.md) describes, or stop trusting the key of one of the two machines in your named view.

## Where they disagreed

On the two documents of the sample's run, the deploy policy and an on-call handbook, the two machines ran on the NOTs of 91 pairs and returned the same exit on every one. `solver` left nothing to sign once, on a check of the search, and returned an exit on its second run. The two machines disagreed on the two NOTs of three claims that [the search](16-search.md) found. On the first, `entails` proved that the approval rule, the rule that a rollback is a deploy, and the rule that a rollback needs no approval cannot all be true, but `solver` did not prove it, because `z3` satisfies all three rules in a world where no rollback occurs.

Both machines also missed a conflict planted in the handbook: paging "within five minutes" and "never sooner than ten minutes" after a failed deploy. Each machine read the two rules as true together in a world where no deploy fails. For that reason, both machines' prompts now state that a rule for a kind of case applies to the cases of that kind that occur, so rules that no such case could satisfy together cannot all be true. With that sentence alone, `entails` also proved the NOT of "every deploy needs two approvals" and "a rollback needs no approval", because `entails` took a rollback to be a deploy, a fact that neither premise states. For that reason, the prompts also state that a machine uses only the facts that the premises state. With both sentences, both machines prove the planted conflict, `entails` proves both NOTs of three claims, and neither machine proves the NOT of the approval rule and the rollback rule.

A page that states a rule in one place and the conditions under which it does not apply in another then produced NOTs that the page does not mean: on the setup section of an earlier version of the git page, `entails` proved 4 of 7 NOTs, each of a rule of the page's hook and a condition stated elsewhere on the page under which the hook does nothing. So `entails`' prompt also states that a rule stated without a word such as every, all, each, always, or never admits an exception, and that only a rule is an exception: a premise that states a rule for the cases of another rule's kind that meet a condition the other rule does not name governs those cases. With that sentence, `entails` proved none of the 7, and a case stated as a fact still conflicts with a rule, as the Saturday deploy does with "deploys to production run only on weekdays". "Every deploy to production must be approved by two engineers" admits no exception, so the NOT of three stays. `solver`'s prompt does not contain the sentence: in each wording tried, the model restricted the wrong rule in its translation, and `solver` proved the NOT of three in at most 3 of 5 runs, where without the sentence it proved it in 5 of 5.

## Comparing a machine with another

Compare two machines on the claims that the first ran on: add both to one named view, trust both keys and assign the second machine there, run the work on each of those claims with `praxis work`, and list the contested claims there:

```sh
praxis view machine --view compare <the first machine's program>
praxis view machine --view compare <the second machine's program>
praxis view trust --view compare <the first machine's key> <the second machine's key>
praxis view assign --view compare <the second machine's key> '<a query of the claims that the first ran on>'
praxis work --view compare <claim>
praxis query --view compare contested
```

`praxis work` runs the second machine on a claim that is already accepted, since a claim that one machine proved still needs a run of each other assigned machine. A changed machine is a different machine, since a program is identified by the hash of its bytes and each hash has a key of its own, so [Machines](05-machines.md) compares a changed machine with the earlier one the same way.

A build of `entails` that asks Claude Opus in place of Claude Haiku, with the same prompt and the same effort, ran this way on 113 claims of the run and returned the same exit as the Haiku build on 112. The one claim on which the two builds differed is the NOT of "Acme's release train has three stages" and "Acme's deploys move through four stages". The Opus build did not prove it, because Opus read the release train and the deploys as two pipelines, which the words never state to be one.

---

[1] [Zhou et al., "Don't Trust: Verify – Grounding LLM Quantitative Reasoning with Autoformalization"](https://arxiv.org/abs/2403.18120) (ICLR 2024, p. 4)
