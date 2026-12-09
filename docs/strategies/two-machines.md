# Two machines on one claim

Any machine may be assigned to any claim, and a second machine assigned to the claims a first one ran on is compared with it where the two leave a claim contested. The plugin's skill `ingest` assigns two machines to each NOT, `entails` and `solver`, which fail in different ways, and `contested` lists where they disagree.

```mermaid
flowchart LR
  N(["NOT {a, b}"])
  E["entails: a model reads the statements"]
  S["solver: a model translates, z3 decides"]
  C["contested: an accept and a reject"]
  N --> E
  N --> S
  E -->|"exit 0"| C
  S -->|"exit 1"| C
```

## The two machines

| Machine | Proves a NOT by | Fails by |
|---|---|---|
| `entails` | Asking a model whether the premises can all be true together | The model's reading of the words, which a second run can give otherwise |
| `solver` | Asking a model to translate each statement into SMT-LIB, then asking `z3` whether the translation can be satisfied; its trace names the unsat core | A translation that loses or adds a meaning; a translation `z3` refuses gives nothing to sign |

Zhou et al. found that, where a model translates statements for a solver, "contradictory hypotheses are usually due to language model translation mistakes" [1], so `solver` signs nothing when `z3` reports an error before its result or when the translation holds another count of statements than the claim has.

## Reading where they disagree

```sh
praxis query --tag what-if contested
```

A contested NOT is accepted, since it has an accept, and its premises are in a contradiction once they are all accepted. SPEC says "Two counting `sign` actions on a claim, one of exit 0 and one of exit 1, make it contested, and nothing resolves it." The traces of the two runs, which `praxis work` printed, say why each machine answered as it did, and an agent decides from them: it revises a premise, or it stops trusting a machine in its tag.

## Where they disagreed

On the two documents of the sample's run, the deploy policy and an on-call handbook, the two machines ran on 91 NOTs of pairs and gave the same exit on every one; `solver` gave nothing to sign once, on a check of the search, and signed on its second run. They disagreed on the two NOTs of three that [the search](search.md) found: `entails` proved that the approval rule, the rule that a rollback is a deploy, and the rule that a rollback needs no approval cannot all hold, and `solver` did not, since `z3` satisfies all three where no rollback occurs.

Both machines also missed a conflict planted in the handbook: paging "within five minutes" and "never sooner than ten minutes" after a failed deploy. Each read the two rules as holding together where no deploy fails, so both machines' prompts state that a rule for a kind of case holds of cases of that kind that occur: rules that no such case could satisfy together cannot all hold. With that sentence alone, `entails` also proved the NOT of "every deploy needs two approvals" and "a rollback needs no approval", taking a rollback to be a deploy, which neither premise says; so the prompts also state that a machine uses no fact that no premise states. With both sentences, both machines prove the planted conflict, `entails` proves the NOT of three, and neither proves the pair.

## Comparing a machine with another

A machine's revision is compared with the earlier machine on the claims the earlier one ran on, as [A changed machine](../05-machines.md#a-changed-machine) shows. Two unrelated machines are compared the same way: a tag that trusts both, both assigned to the same claims, and `contested` read in that tag.

```sh
praxis trust --tag compare <first machine> <second machine>
praxis assign <claim> <second machine>
praxis work --tag compare
praxis query --tag compare contested
```

`entails` built to ask Claude Opus in place of Claude Haiku, with the same prompt and effort, ran this way on 113 claims of the run and gave the same exit on 112. On the one, the NOT of "Acme's release train has three stages" and "Acme's deploys move through four stages", Opus did not prove it, reading the release train and the deploys as two pipelines that the words do not say are one.

---

[1] [Zhou et al., "Don't Trust: Verify – Grounding LLM Quantitative Reasoning with Autoformalization"](https://arxiv.org/abs/2403.18120) (ICLR 2024, p. 4)
