# The schools

The schools is an example store that maps the debate over free will and moral responsibility. Its statements are written in SMT-LIB over one vocabulary of possible cases. Its arguments are claims with premises, its NOTs are sets of positions that cannot all be true, and the z3 solver is assigned each argument and each NOT. Five schools of the debate are five keys: each signs the statements that its school holds and the premises that its school denies. Trusting a school's key adopts the school's premises, and the view then accepts what follows from them by the valid arguments, so the whole of a school's position is computed from the premises that it signed. A smaller second text, `schools-2`, maps the debate over personal identity in the same form, and [the examples' application](23-web-interface.md#the-examples-application) opens both on [the terrain](23-web-interface.md#the-terrain), a page made for them.

## The vocabulary

A statement speaks of possible cases: a case is a possible situation in which an agent acts, and the actual cases are those of the actual world. Each symbol of the table is a predicate of cases, and each statement declares the symbols that it uses with the same declaration, so `smt-decides` reads the statements of a claim as one problem, by [the declarations that statements share](35-smt-lib.md#declarations-that-statements-share).

| Symbol | A case satisfies it when |
|---|---|
| `actual` | The case is actual |
| `determined` | Its act is entailed by the state of the world before its agent was born, together with the laws of nature |
| `past-fixed`, `laws-fixed` | Its agent has no choice about the state of the world before the agent was born, and about the laws of nature |
| `otherwise` | Its agent could have done otherwise |
| `free` | Its agent acts freely, with the control that moral responsibility requires |
| `responsible` | Its agent is morally responsible for the act, and deserves blame or praise for it |
| `source` | Its agent is the ultimate source of the act |
| `responsive` | Its act issues from the agent's own reasons-responsive mechanism |
| `manipulated` | Others covertly manipulated its agent |
| `lucky` | Whether its act happens is a matter of luck: nothing about the agent settles it |
| `agent-caused` | Its agent causes the act as a substance, and not by earlier events alone |
| `folk-free` | Its act is free in the sense that ordinary thought has in mind |

The sort is `Case`, and `frankfurt-case` and `manipulation-case` are two constants of it, the cases of two thought experiments. A thesis of the debate is a quantified statement over cases. Determinism, px-1, is this statement:

```smt2
; Determinism is true: every actual act is entailed by the state of the world before its agent was born, together with the laws of nature.
(declare-sort Case 0)
(declare-fun actual (Case) Bool)
(declare-fun determined (Case) Bool)
(assert (forall ((c Case)) (=> (actual c) (determined c))))
```

Compatibilism, px-15, asserts `(exists ((c Case)) (and (determined c) (free c)))`: some possible determined act is done freely. Incompatibilism, px-14, asserts that no determined act is done freely, and px-74 is the NOT of the two. [`examples/schools/claims`](../examples/schools/claims) is the whole example: one file of `praxis` commands, each statement with its formula. A reader with `praxis` installed runs the file line by line in an empty folder, since the example has no machine of its own.

## The statements

| Claim | Statement |
|---|---|
| px-1 | Determinism is true: every actual act is entailed by the state of the world before its agent was born, together with the laws of nature. |
| px-2 | Determinism is false: some actual act is not entailed by the state of the world before its agent was born, together with the laws of nature. |
| px-3 | The fixity of the past: no agent has any choice about the state of the world before the agent was born. |
| px-4 | The fixity of the laws: no agent has any choice about the laws of nature. |
| px-5 | The transfer principle: an agent who has no choice about the past or the laws has no choice about an act that they entail, and so could not have done otherwise. |
| px-6 | No agent whose act is determined could have done otherwise. |
| px-7 | Some agent whose act is determined could have done otherwise: the ability to do otherwise survives determinism. |
| px-8 | The leeway condition: an agent acts freely only if the agent could have done otherwise. |
| px-9 | The principle of alternative possibilities: an agent is morally responsible for an act only if the agent could have done otherwise. |
| px-10 | In Frankfurt's case, the agent could not have done otherwise: a bystander stood ready to make the agent act just so, and never had to intervene. |
| px-11 | In Frankfurt's case, the agent is morally responsible for the act, which the agent did on the agent's own and for the agent's own reasons. |
| px-12 | The principle of alternative possibilities is false: some agent is morally responsible for an act though the agent could not have done otherwise. |
| px-13 | The control condition: an agent is morally responsible for an act only if the agent did it freely. |
| px-14 | Free will is incompatible with determinism: no determined act is done freely. |
| px-15 | Free will is compatible with determinism: some determined act is done freely. |
| px-16 | Moral responsibility is incompatible with determinism: no agent is morally responsible for a determined act. |
| px-17 | Moral responsibility is compatible with determinism: some agent is morally responsible for a determined act. |
| px-18 | The source condition: an agent acts freely only if the agent is the ultimate source of the act, with nothing beyond the agent's control sufficient for it. |
| px-19 | No agent is the ultimate source of a determined act, for the past before the agent was born and the laws of nature suffice for it. |
| px-20 | No actual agent is the ultimate source of an act. |
| px-21 | In the manipulation case, neuroscientists covertly manipulate an agent so that the agent's act is determined and issues from the agent's reasons-responsive mechanism. |
| px-22 | In the manipulation case, the agent is not morally responsible for the act. |
| px-23 | No difference that matters to moral responsibility lies between the manipulated agent and an agent whose act is determined in the ordinary way: if the manipulated agent, whose act is determined and issues from a reasons-responsive mechanism, is not morally responsible, no agent is morally responsible for a determined act. |
| px-24 | Some possible act is determined and issues from its agent's own reasons-responsive mechanism, which no one manipulated. |
| px-25 | Reasons-responsiveness suffices: an agent whose act issues from the agent's own reasons-responsive mechanism, which no one manipulated, is morally responsible for the act. |
| px-26 | Some actual act issues from its agent's own reasons-responsive mechanism, which no one manipulated. |
| px-27 | An act that is neither determined nor caused by its agent as a substance is a matter of luck: nothing about the agent settles that it happens. |
| px-28 | No agent is morally responsible for an act that is a matter of luck. |
| px-29 | No agent is morally responsible for an act that is neither determined nor caused by the agent as a substance. |
| px-30 | Every act that is not determined is a matter of luck: given the whole past and the laws, it might not have happened, and nothing about the agent settles that it does. |
| px-31 | No agent acts freely in doing what is a matter of luck. |
| px-32 | Free will is incompatible with indeterminism: no act that is not determined is done freely. |
| px-33 | An act that its agent causes as a substance is not a matter of luck: the agent settles that it happens. |
| px-34 | Some actual act is caused by its agent as a substance, and not by earlier events alone. |
| px-35 | No actual act is caused by its agent as a substance. |
| px-36 | Someone is morally responsible: some actual act is one its agent is morally responsible for. |
| px-37 | No one is morally responsible for anything: no actual act is one its agent is morally responsible for. |
| px-38 | Someone has free will: some actual act is done freely. |
| px-39 | No one has free will: no actual act is done freely. |
| px-40 | Libertarian free will is actual: some actual act is done freely and is not determined. |
| px-41 | Free will as ordinary thought conceives it requires that the agent be the ultimate source of the act. |
| px-42 | Free will as ordinary thought conceives it does not require ultimate sourcehood: some act free in the ordinary sense has an agent who is not its ultimate source. |
| px-43 | No actual act is free in the sense that ordinary thought has in mind. |
| px-44 | Free will is what ordinary thought takes it to be: every act done freely is free in the ordinary sense. |
| px-45 | Free will is not what ordinary thought takes it to be: some actual act is done freely without being free in the ordinary sense. |
| px-46 | No agent is the ultimate source of any act, for no one can be the cause of oneself. |
| px-47 | Moral responsibility is impossible: in no possible case is an agent morally responsible for an act. |

## The arguments

z3 proves an argument valid when no case satisfies its premises and fails its conclusion. Validity says nothing of whether the premises are true, which is each school's to sign. A school that rejects the conclusion of a valid argument must deny one of its premises, and the last column names each school that signs a denial of one.

| Claim | Argument | Premises | Conclusion | A premise denied by |
|---|---|---|---|---|
| px-48 | The consequence argument | px-3, px-4, px-5 | px-6 | The compatibilist school, px-5 |
| px-49 | From the consequence argument to incompatibilism, by the leeway condition | px-6, px-8 | px-14 | The compatibilist and hard incompatibilist schools, px-8 |
| px-50 | From the leeway and control conditions to the principle of alternative possibilities | px-8, px-13 | px-9 | The compatibilist and hard incompatibilist schools, px-8 |
| px-51 | The Frankfurt-style argument | px-10, px-11 | px-12 | The hard determinist and libertarian schools, px-11 |
| px-52 | The sourcehood argument | px-18, px-19 | px-14 | None |
| px-53 | From incompatibilism about free will to incompatibilism about moral responsibility | px-13, px-14 | px-16 | None |
| px-54 | The manipulation argument | px-21, px-22, px-23 | px-16 | The compatibilist and revisionist schools, px-23 |
| px-55 | The compatibilist argument from reasons-responsiveness | px-24, px-25 | px-17 | The hard determinist, libertarian, and hard incompatibilist schools, px-25 |
| px-56 | From moral responsibility to free will under determinism | px-13, px-17 | px-15 | None |
| px-57 | The luck objection | px-27, px-28 | px-29 | None |
| px-58 | The Mind argument, named for the journal in which its first versions appeared | px-30, px-31 | px-32 | The libertarian and hard incompatibilist schools, px-30 |
| px-59 | That someone is morally responsible, from reasons-responsiveness | px-25, px-26 | px-36 | The hard determinist, libertarian, and hard incompatibilist schools, px-25 |
| px-60 | That someone has free will, by the control condition | px-13, px-36 | px-38 | None |
| px-61 | Hard determinism: that no one has free will | px-1, px-14 | px-39 | The libertarian school, px-1 |
| px-62 | That no one is morally responsible, by the control condition | px-13, px-39 | px-37 | None |
| px-63 | The libertarian argument: free will that is not determined | px-14, px-38 | px-40 | None |
| px-64 | That determinism is false | px-40 | px-2 | None |
| px-65 | The agent-causal argument | px-16, px-29, px-36 | px-34 | None |
| px-66 | The hard incompatibilist's dilemma about moral responsibility | px-16, px-29, px-35 | px-37 | None |
| px-67 | The hard incompatibilist's dilemma about free will | px-14, px-27, px-31, px-35 | px-39 | None |
| px-68 | The revisionist's diagnosis | px-20, px-41 | px-43 | None |
| px-69 | The revisionist's argument | px-38, px-43 | px-45 | None |
| px-70 | The Basic Argument | px-13, px-18, px-46 | px-47 | The libertarian and hard incompatibilist schools, px-46 |

The consequence argument, the Frankfurt-style argument, the manipulation argument, the luck objection, and the Mind argument are the named arguments of the literature, each here in one valid form over the vocabulary. In px-48 the transfer principle applies to acts that the past and the laws entail, and in px-54 the premise of no difference carries the argument from the manipulated agent to every determined one. The Basic Argument is valid and sound in no school's view: no school holds px-46.

## The NOTs

| Claim | Positions that cannot both be true |
|---|---|
| px-71 | px-1 and px-2: determinism |
| px-72 | px-6 and px-7: the ability to do otherwise under determinism |
| px-73 | px-9 and px-12: the principle of alternative possibilities |
| px-74 | px-14 and px-15: whether free will is compatible with determinism |
| px-75 | px-16 and px-17: whether moral responsibility is compatible with determinism |
| px-76 | px-36 and px-37: whether anyone is morally responsible |
| px-77 | px-38 and px-39: whether anyone has free will |
| px-78 | px-32 and px-40: whether free will survives indeterminism |
| px-79 | px-34 and px-35: agent causation |
| px-80 | px-41 and px-42: what ordinary thought takes free will to require |
| px-81 | px-44 and px-45: whether free will is what ordinary thought takes it to be |
| px-82 | px-36 and px-47: whether moral responsibility is possible |

## The schools

A student of philosophy writes every claim with the key `student`. Each school is a key that a line `praxis key` of the file makes. A school's key signs exit 0 on each statement that the school holds, and exit 1 on each premise that the school denies, by a line `praxis sign` of the file. No machine decides which school holds or denies a statement: a `sign` records it, and the key of the `sign` is the school. The machine `smt-decides`, the z3 solver, is assigned each argument and each NOT, and its own key signs its exit on each.

| School | Holds | Denies |
|---|---|---|
| The hard determinist school | px-1, px-3, px-4, px-5, px-8, px-10, px-13, px-21, px-22, px-23 | px-11, px-25 |
| The libertarian school | px-3, px-4, px-5, px-8, px-10, px-13, px-18, px-19, px-21, px-22, px-23, px-27, px-28, px-31, px-33, px-36, px-41, px-44 | px-1, px-11, px-25, px-30, px-46 |
| The compatibilist school | px-3, px-4, px-7, px-10, px-11, px-13, px-21, px-22, px-24, px-25, px-26, px-30, px-31, px-42 | px-5, px-8, px-23 |
| The hard incompatibilist school | px-3, px-4, px-5, px-10, px-11, px-13, px-18, px-19, px-20, px-21, px-22, px-23, px-24, px-26, px-27, px-28, px-31, px-33, px-35, px-41 | px-8, px-25, px-30, px-46 |
| The revisionist school | px-3, px-4, px-10, px-11, px-13, px-20, px-21, px-22, px-24, px-25, px-26, px-35, px-41 | px-23, px-44 |

- The hard determinist school holds determinism, the premises of the consequence argument, and the leeway condition, so free will is incompatible with determinism, and no one has free will or is morally responsible.
- The libertarian school holds the same incompatibilism and that someone is morally responsible, so some free act is not determined and determinism is false. It holds the premises of the luck objection, so by the agent-causal argument some actual act is caused by its agent as a substance, and it denies that every undetermined act is a matter of luck.
- The compatibilist school denies the transfer principle and the leeway condition, holds that the agent of Frankfurt's case is morally responsible, and holds that reasons-responsiveness suffices, so moral responsibility and free will are compatible with determinism and someone is morally responsible. It holds the premises of the Mind argument, so free will is incompatible with indeterminism, and it denies the manipulation argument's premise of no difference.
- The hard incompatibilist school holds the source condition, the manipulation argument, and the luck objection, and that no actual act is caused by its agent as a substance, so no one has free will or is morally responsible, whether determinism is true or not.
- The revisionist school holds that reasons-responsiveness suffices and that free will as ordinary thought conceives it requires ultimate sourcehood, which no actual agent has, so someone has free will, and free will is not what ordinary thought takes it to be.

The schools are positions of the map, each set of premises chosen so that the school's characteristic theses follow by the arguments above; the page attributes none of them to a philosopher.

### The named views

The store has two named views, `default` and `compatibilism`. The goals of each are px-36, that someone is morally responsible, and px-15, that free will is compatible with determinism, the two questions of the debate. The named view `default` trusts the key of each of the five schools and the z3 solver's key, and names each, so the trust row and the terrain name every school. It does not trust the student's key, so a statement that the student writes is accepted there only when a school signs exit 0 on it or when an argument that z3 proved concludes it from accepted premises. The named view `compatibilism` trusts the compatibilist school's key and the z3 solver's key alone, so it shows the debate from one school's ground: a statement has an `accept` there only from the compatibilist school, and a claim with premises only from the z3 solver.

## The second text

[`examples/schools-2/claims`](../examples/schools-2/claims) maps the debate over personal identity in the same vocabulary of cases: a case is a later person and an earlier person, and its predicates are `same`, that the later person is the earlier; `continuous`, that the later is psychologically continuous with the earlier; `branching`, that the continuity branches into two later persons; `organism`, that the two are one living human organism; and `matters`, that what matters in survival is preserved. Its constants are the cases of three thought experiments: `transplant-case`, `fetus-case`, and `fission-left` and `fission-right`, the two persons of the fission case.

| Claim | Statement |
|---|---|
| px-1 | The psychological criterion: a later person is an earlier person exactly when the later is psychologically continuous with the earlier and the continuity does not branch. |
| px-2 | The biological criterion: a later person is an earlier person exactly when the two are one living human organism. |
| px-3 | In every actual case, a later person is psychologically continuous with an earlier one, without branching, exactly when the two are one organism, so the two criteria part only in imagined cases. |
| px-4 | In the transplant case, the cerebrum that carries a person's psychology moves into another body: the later person is psychologically continuous with the earlier, without branching, and is not the same organism. |
| px-5 | In the transplant case, the later person is the earlier person. |
| px-6 | A person can survive without the person's organism: in some possible case, a later person is an earlier one and not the same organism. |
| px-7 | In the fetus case, a later person is the same organism as an earlier fetus that had no mental life, and is not psychologically continuous with it. |
| px-8 | In the fetus case, the later person is the earlier fetus: each of us was once a fetus. |
| px-9 | A person can persist without psychological continuity: in some possible case, a later person is an earlier one and not psychologically continuous with it. |
| px-10 | In the fission case, each half of a person's brain carries the person's psychology into a body of its own: each of the two later persons is psychologically continuous with the earlier, and the continuity branches. |
| px-11 | In the fission case, the earlier person is the left person exactly when the earlier person is the right person, for nothing favours either. |
| px-12 | In the fission case, the earlier person is not both later persons, for the two later persons are two. |
| px-13 | In the fission case, the earlier person is neither later person. |
| px-14 | In the fission case, what matters in survival is preserved for the left person. |
| px-15 | Identity is not what matters in survival: in some possible case, what matters is preserved and the later person is not the earlier. |
| px-16 | Identity is what matters in survival: what matters is preserved only where the later person is the earlier. |
| px-17 | What matters in survival is psychological continuity, whether or not it branches. |

Its arguments are the transplant argument, px-18, from px-4 and px-5 to px-6; the fetus argument, px-19, from px-7 and px-8 to px-9; the fission argument, px-20, from px-11 and px-12 to px-13; the argument that identity is not what matters, px-21, from px-13 and px-14 to px-15; px-22, from px-10 and px-17 to px-14; and px-23, from px-1 and px-10 to px-13. Its NOTs are px-24 of px-2 and px-6, px-25 of px-1 and px-9, and px-26 of px-15 and px-16. Its goals are px-16 and px-6.

| School | Holds | Denies |
|---|---|---|
| The psychological school | px-1, px-3, px-4, px-5, px-7, px-10, px-11, px-12, px-16 | px-8 |
| The animalist school | px-2, px-3, px-4, px-7, px-8, px-10 | px-5 |
| The school that identity is not what matters | px-1, px-3, px-4, px-5, px-7, px-10, px-11, px-12, px-17 | px-8, px-16 |

A student of philosophy writes every claim of the second text with the key `student`. Its one named view, `default`, has the goals px-16 and px-6. It trusts the keys of the three schools and the z3 solver's key and not the student's key, so it shows the debate as the three schools and z3 decide it: a statement has an `accept` there only from a school.

## Building the stores

One rule of the root `Makefile` runs each file `claims` and then runs `praxis verify` on the store, and no step asks a model. A line `praxis key NAME` of a file makes a key of the store's own in the store's folder, under `.praxis/keys/`, and a line `praxis sign --key NAME` then takes the key by its NAME. <a href="../../logs/schools.txt">The log of the schools</a> and <a href="../../logs/schools-2.txt">the log of the second text</a> are the texts that `praxis log` prints for the two built stores; `make site` writes them into the site, and no file of the tree contains them.

## In the web interface

The page `terrain` is this example's own: its source is [`examples/schools/terrain.rs`](../examples/schools/terrain.rs) with its sheet `terrain.css`, beside the file `claims`, and no program of Praxis contains it. Both texts declare the sort `Case` and the predicate `actual`, so [the examples' application](23-web-interface.md#the-examples-application), with which `make site` writes the site, opens each on [the terrain](23-web-interface.md#the-terrain). Each school stands at a corner of the map, the student who wrote the statements is a chip at the map's top-left corner and stands at no corner, and each statement lies toward the schools whose ground holds it, nearer the centre the more schools stand on it. Pressing a school's name trusts it or stops trusting it, and the ticks on the statements that its ground holds darken or fade with it. A zigzag joins two positions that z3 proved cannot both be true. The zigzag of the claim of the action at the position, and of the claim in focus, is heavy, and it is solid and red where the view accepts both positions. Each other zigzag is 1 px wide, so the map shows the contradictions of one claim heavily at a time. A ring 2 px wide marks the statement of the action at the position, and a ring 1 px wide marks each premise of its arguments. The notes at the left of the map give [the account of a step](#the-account-of-a-step). [The hood](23-web-interface.md#the-hood) is under both, and the shell's pane says why the claim in focus is accepted.

### The account of a step

The notes say what the action at the position did. With a claim in focus, they say the same of the claim in focus. They have seven parts, from the top.

1. The position, as "Step 96 of 208". The log of the schools has 208 actions: the 82 that write the claims, the 35 `sign` actions of the z3 solver, and the 91 `sign` actions of the five schools.
2. The kind of the claim and the key of the action, as "A statement that the student wrote, denied by the compatibilist school:". A claim without premises is "A statement", a claim with premises and a conclusion is "An argument", and a claim with premises and no conclusion is "A NOT". The key has the name that the view's file gives it. The first action on a claim reads "written by". A later `sign` on a statement reads "held by" for exit 0 and "denied by" for exit 1. A `sign` of a key of a `machine` line of the view's file reads "proved by" for exit 0 and "not proved by" for exit 1, and a `sign` of another key on a claim with premises reads "signed by" or "refused by". With a claim in focus, the line names each key that signed the claim in the log at the position, in the same words.
3. The sentences of the claim, each whole, and each a button that puts its statement in focus. Before each sentence is the glyph of its statement's state at the position: ✓ for accepted, ○ for not accepted, ⊥ for a contradiction, ⊖ for set aside, ± for contested, and · for a statement that the log does not hold at the position. A statement is its one sentence. Where no trusted key signed exit 0 on the statement and an argument in the log at the position concludes it, the premises of one such argument follow under the words "which an argument concludes from": the first argument that the view accepts with each of its premises, or else the first that the view accepts, or else the first of the log. An argument is its premises under "From" and its conclusion under "it follows that". A NOT is its premises under "These cannot all be true:".
4. One line that says what the view answers about the claim at the position.
5. With an accepted claim in focus, a line that counts the other statements that would stop being accepted if the claim were set aside. The probe of that change gives the count.
6. A button for each argument that concludes the statement and for each NOT that names it, and a button for each goal of the view with the view's answer to it.
7. The legend: twelve marks, each drawn as the map draws it, with two to four words, and two sentences that say what a tick points to and what a press does.

The line of the fourth part is one of these, with the names, the counts, and the sentences of the store in the places of the examples. For a statement the page takes the first row of the table that holds.

| The claim | What the view answers at the position | The line |
|---|---|---|
| A statement | It is in the view's contradiction | "A contradiction: this view accepts the statement and “Free will is compatible with determinism: some determined act is done freely.”, and a NOT that the z3 solver proved says that the two cannot both be true." |
| A statement | It is accepted, and one trusted key signed exit 0 on it and another exit 1 | "Contested: the hard determinist school and the libertarian school hold the statement and the compatibilist school denies it, and this view trusts each of those keys." |
| A statement | It is accepted, and a trusted key signed exit 0 on it | "Accepted: the hard determinist school holds the statement, and this view trusts that key." |
| A statement | It is accepted, and no trusted key signed exit 0 on it | "Follows: this view accepts every premise of an argument that the z3 solver proved, and the argument concludes the statement." |
| A statement | It is not accepted, and it is the one premise that is not accepted of an accepted NOT | "Refuted: this view accepts “Someone is morally responsible: some actual act is one its agent is morally responsible for.”, and a NOT that the z3 solver proved says that the two cannot both be true." |
| A statement | It is not accepted, and a trusted key signed exit 1 on it | "Denied: the libertarian school and the hard incompatibilist school deny the statement, and no key that this view trusts holds it." |
| A statement | It is not accepted, and an accepted argument concludes it | "Not accepted: an argument that the z3 solver proved concludes the statement, and this view does not accept 1 of the argument's 2 premises." |
| A statement | It is not accepted, and an argument that is not accepted concludes it | "Not accepted: an argument concludes the statement, and no key that this view trusts has proved the argument." |
| A statement | It is not accepted, and no argument concludes it | "Not accepted: the student signed the statement, and this view does not trust that key." |
| An argument | It is accepted, and each of its premises is accepted | "The z3 solver proved the argument, and this view accepts all 3 premises, so it accepts the conclusion." |
| An argument | It is accepted, and a premise is not accepted | "The z3 solver proved the argument. The conclusion follows once this view accepts every premise: here it does not accept 1 of the 3, which the compatibilist school denies." |
| An argument | It is not accepted | "Stated, not yet proved: no key that this view trusts has signed the argument." |
| A NOT | It is accepted, and each of its two premises is accepted | "A contradiction: this view accepts both sentences, and they cannot both be true." |
| A NOT | It is accepted, and one of its two premises is not accepted | "Refuted: this view accepts the other sentence, so “No agent whose act is determined could have done otherwise.” cannot be true here." |
| A NOT | It is accepted, and neither of its two premises is accepted | "No contradiction here: this view accepts neither sentence." |
| A NOT | It is not accepted | "Stated, not yet proved: no key that this view trusts has signed the NOT." |

The page has a line as well for each case that the table leaves out: a claim that is set aside, a claim that the log does not hold at the position, an argument whose conclusion is set aside or is not in the log at the position, a NOT of one premise or of three or more, and an argument or a NOT on which a trusted key signed exit 1. The line of an argument names a school that denies a premise only where a trusted key signed exit 1 on a premise that the view does not accept.

The page takes each line from the core's view at the position: the claim's premises and its conclusion, the `sign` actions on it and their keys, and the sets of the accepted claims, the contested claims, the claims in a contradiction, and the claims set aside. It reads no sentence to choose a line and reads no name out of a statement. "Refuted" says that the view accepts a NOT and each of its premises but one, "denied" says that a trusted key signed exit 1, and "follows" says that the view accepts an argument and each of its premises.

### Reading the store on the page

The page opens in the order of derivation, which puts the actions on one claim together, each premise before the claims that rest on it, and a conclusion directly before the first argument that concludes it, so each position is a state that a log can have. In the earlier order of derivation, which put an argument before its conclusion, and in the named view `default`, the consequence argument reads as follows.

- At the action that writes px-3, the fixity of the past, the notes say "A statement, written by the student:" and "Not accepted: the student signed the statement, and this view does not trust that key." At the next action the notes say "A statement that the student wrote, held by the hard determinist school:" and "Accepted: the hard determinist school holds the statement, and this view trusts that key."
- At the `sign` of the compatibilist school on px-5, the transfer principle, the notes say "A statement that the student wrote, denied by the compatibilist school:" and "Contested: the hard determinist school and the libertarian school hold the statement and the compatibilist school denies it, and this view trusts each of those keys."
- At the `sign` of the z3 solver on px-48, the notes list px-3, px-4, and px-5 under "From" and px-6 under "it follows that", and say "The z3 solver proved the argument, and this view accepts all 3 premises, so the conclusion follows. At this position the log does not hold the conclusion's sentence yet." The map draws a line from each of the three premises to the place of px-6.
- At the action that writes px-6, the notes list the three premises under "which an argument concludes from" and say "Follows: this view accepts every premise of an argument that the z3 solver proved, and the argument concludes the statement."
- At the `sign` of the z3 solver on the NOT px-72, the notes list px-6 and px-7 under "These cannot all be true:" and say "A contradiction: this view accepts both sentences, and they cannot both be true." The zigzag between px-6 and px-7 is solid, red, and 3 px wide, and each other zigzag is 1 px wide.

In the named view `compatibilism`, which trusts the compatibilist school and the z3 solver alone, the same actions read otherwise. At the `sign` of the z3 solver on px-48 the notes say "The z3 solver proved the argument. The conclusion follows once this view accepts every premise: here it does not accept 1 of the 3, which the compatibilist school denies." At its `sign` on the NOT px-72 they say "Refuted: this view accepts the other sentence, so “No agent whose act is determined could have done otherwise.” cannot be true here." That view's file names the student, the compatibilist school, and the z3 solver alone, so the page calls each of the other four schools "an unnamed key" there.

At the end of the log, the named view `default` accepts 45 of the 47 statements and reads eleven contradictions, px-71 to px-81. It accepts neither px-46, which two trusted schools deny and no school holds, nor px-47, which the NOT px-82 refutes.

No browser has drawn the account yet, and no test reads the page's scene.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. The check builds neither store, and no test reads a store's claims or its named views.
