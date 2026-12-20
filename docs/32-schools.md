# The schools

The schools is an example store that maps the debate over free will and moral responsibility. Its 47 statements are written in SMT-LIB over one vocabulary of possible cases. Its 23 arguments are claims with premises that z3 proved valid, and its 12 NOTs are sets of positions that z3 proved cannot all be true. Five schools of the debate are five keys: each signs the statements that its school holds and the premises that its school denies. Trusting a school's key adopts the school's premises, and the view then accepts what follows from them by the valid arguments, so the whole of a school's position is computed from the premises that it signed. Each school alone is consistent, and any two collide at the NOTs whose positions their grounds hold. A smaller second text, `schools-2`, maps the debate over personal identity in the same form, and [the web interface](23-web-interface.md#the-terrain) opens both on the terrain, a view made for them.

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

Compatibilism, px-15, asserts `(exists ((c Case)) (and (determined c) (free c)))`: some possible determined act is done freely. Incompatibilism, px-14, asserts that no determined act is done freely, and the NOT px-74 of the two holds, as z3 proves. [`examples/schools/claims`](../examples/schools/claims) is the whole store as text, each statement with its formula.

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

Each school is a key that a line `key` of the store's text makes. A school's key signs a run of the machine `assent` on each statement that the school holds, and a run of the machine `dissent` on each premise that the school denies. `assent` proves every statement and `dissent` proves none, and each exits 77 on a claim with premises, so neither machine decides anything: a `sign` of either records which school holds or denies a statement, and the key of the sign is the school. The logician's key signs every claim and every proof of `smt-decides`, the z3 solver.

| School | Holds | Denies | What follows from what it holds |
|---|---|---|---|
| The hard determinist school | px-1, px-3, px-4, px-5, px-8, px-10, px-13, px-21, px-22, px-23 | px-11, px-25 | px-6, px-9, px-14, px-16, px-37, px-39 |
| The libertarian school | px-3, px-4, px-5, px-8, px-10, px-13, px-18, px-19, px-21, px-22, px-23, px-27, px-28, px-31, px-33, px-36, px-41, px-44 | px-1, px-11, px-25, px-30, px-46 | px-2, px-6, px-9, px-14, px-16, px-29, px-34, px-38, px-40 |
| The compatibilist school | px-3, px-4, px-7, px-10, px-11, px-13, px-21, px-22, px-24, px-25, px-26, px-30, px-31, px-42 | px-5, px-8, px-23 | px-12, px-15, px-17, px-32, px-36, px-38 |
| The hard incompatibilist school | px-3, px-4, px-5, px-10, px-11, px-13, px-18, px-19, px-20, px-21, px-22, px-23, px-24, px-26, px-27, px-28, px-31, px-33, px-35, px-41 | px-8, px-25, px-30, px-46 | px-6, px-12, px-14, px-16, px-29, px-37, px-39, px-43 |
| The revisionist school | px-3, px-4, px-10, px-11, px-13, px-20, px-21, px-22, px-24, px-25, px-26, px-35, px-41 | px-23, px-44 | px-12, px-15, px-17, px-36, px-38, px-43, px-45 |

- The hard determinist school holds determinism, the premises of the consequence argument, and the leeway condition, so free will is incompatible with determinism, and no one has free will or is morally responsible.
- The libertarian school holds the same incompatibilism and that someone is morally responsible, so some free act is not determined and determinism is false. It holds the premises of the luck objection, so by the agent-causal argument some actual act is caused by its agent as a substance, and it denies that every undetermined act is a matter of luck.
- The compatibilist school denies the transfer principle and the leeway condition, holds that the agent of Frankfurt's case is morally responsible, and holds that reasons-responsiveness suffices, so moral responsibility and free will are compatible with determinism and someone is morally responsible. It holds the premises of the Mind argument, so free will is incompatible with indeterminism, and it denies the manipulation argument's premise of no difference.
- The hard incompatibilist school holds the source condition, the manipulation argument, and the luck objection, and that no actual act is caused by its agent as a substance, so no one has free will or is morally responsible, whether determinism is true or not.
- The revisionist school holds that reasons-responsiveness suffices and that free will as ordinary thought conceives it requires ultimate sourcehood, which no actual agent has, so someone has free will, and free will is not what ordinary thought takes it to be.

The schools are positions of the map, each set of premises chosen so that the school's characteristic theses follow by the arguments above; the page attributes none of them to a philosopher.

### Where the schools collide

The view's file trusts every school, the logician, z3, and both machines of the schools, so the store opens with 11 contradictions, the NOTs px-71 to px-81. px-82 is no contradiction there, for no school holds px-46, from which px-47 follows. Under the view's file, eight premises are contested, each held by one trusted school and denied by another: px-1, px-5, px-8, px-11, px-23, px-25, px-30, and px-44. The table lists the contradictions of each trust of one school, of two, and of all, with the logician, z3, and both machines trusted. Two schools together can accept what neither holds alone: under the hard determinist and compatibilist schools, px-40 follows from px-14, which the first school's ground holds, and px-38, which the second's holds, and px-64 then concludes px-2 against px-1.

| Store | Schools trusted | Contradictions |
|---|---|---|
| `schools` | the hard determinist school | none |
| `schools` | the libertarian school | none |
| `schools` | the compatibilist school | none |
| `schools` | the hard incompatibilist school | none |
| `schools` | the revisionist school | none |
| `schools` | the hard determinist school, the libertarian school | px-71, px-76, px-77 |
| `schools` | the hard determinist school, the compatibilist school | px-71, px-72, px-73, px-74, px-75, px-76, px-77, px-78 |
| `schools` | the hard determinist school, the hard incompatibilist school | px-73 |
| `schools` | the hard determinist school, the revisionist school | px-71, px-73, px-74, px-75, px-76, px-77 |
| `schools` | the libertarian school, the compatibilist school | px-72, px-73, px-74, px-75, px-78, px-80 |
| `schools` | the libertarian school, the hard incompatibilist school | px-73, px-76, px-77, px-79, px-81 |
| `schools` | the libertarian school, the revisionist school | px-73, px-74, px-75, px-76, px-77, px-79, px-81 |
| `schools` | the compatibilist school, the hard incompatibilist school | px-72, px-74, px-75, px-76, px-77, px-78, px-79, px-80 |
| `schools` | the compatibilist school, the revisionist school | px-80 |
| `schools` | the hard incompatibilist school, the revisionist school | px-74, px-75, px-76, px-77, px-79 |
| `schools` | the hard determinist school, the libertarian school, the compatibilist school, the hard incompatibilist school, the revisionist school | px-71, px-72, px-73, px-74, px-75, px-76, px-77, px-78, px-79, px-80, px-81 |
| `schools-2` | the psychological school | none |
| `schools-2` | the animalist school | none |
| `schools-2` | the school that identity is not what matters | none |
| `schools-2` | the psychological school, the animalist school | px-24, px-25 |
| `schools-2` | the psychological school, the school that identity is not what matters | px-26 |
| `schools-2` | the animalist school, the school that identity is not what matters | px-24, px-25 |
| `schools-2` | the psychological school, the animalist school, the school that identity is not what matters | px-24, px-25, px-26 |

The hard determinist and hard incompatibilist schools agree that no one is free or morally responsible, and collide at px-73 alone: whether moral responsibility requires the ability to do otherwise. The compatibilist and revisionist schools agree on everything but the diagnosis of ordinary thought, px-80.

The view's goals are px-36, that someone is morally responsible, and px-15, that free will is compatible with determinism, the two questions of the debate.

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

| School | Holds | Denies | What follows from what it holds |
|---|---|---|---|
| The psychological school | px-1, px-3, px-4, px-5, px-7, px-10, px-11, px-12, px-16 | px-8 | px-6, px-13 |
| The animalist school | px-2, px-3, px-4, px-7, px-8, px-10 | px-5 | px-9 |
| The school that identity is not what matters | px-1, px-3, px-4, px-5, px-7, px-10, px-11, px-12, px-17 | px-8, px-16 | px-6, px-13, px-14, px-15 |

## Building the stores

`examples/make` builds each text with the store's view file beside it. A line `key NAME` of a text makes a key of the store's own in the store's folder `keys`, and a line `run` or `name` then takes the key by its NAME. The schools' log has 208 actions: a `claim` for each of its 82 claims, 35 signs of the z3 solver under the logician's key, and 91 signs of the five schools. The second text's has 63: 26 claims, 9 signs of the z3 solver, and 28 signs of its three schools. No step asks a model. The view's file names each machine and each key, so the trust row and the terrain name every school, and trusts each, with z3 and both machines of the schools.

## In the web interface

Both texts declare the sort `Case` and the predicate `actual`, so [the web interface](23-web-interface.md#the-terrain) opens each on the terrain. Each school stands at a corner of the map, and each statement lies toward the schools whose ground holds it, nearer the centre the more schools stand on it. Pressing a school's name trusts it or stops trusting it, and the ticks on the statements that its ground holds darken or fade with it. A zigzag between two positions that z3 proved cannot both be true turns into a red fault line where both are accepted. A statement in focus draws each argument that concludes it, broken at each premise that the view does not accept, and the paragraph under the map says which school holds the premise, which denies it, and what rests on the statement. [The hood](23-web-interface.md#the-hood) is under both, and the shell's pane says why the claim in focus is accepted.

## The tests

The tests of `machines-tests/tests/terrain.rs` build the schools, its second text, and the picnic with `examples/make`, and read them through `praxis wui --scene` and `praxis query`. They draw the schools at its first action, after its claims, after z3's proofs, and at its end; under the compatibilist school alone and under the hard determinist and libertarian schools together, against the core's accepted statements and contradictions under the same trust; each of its 23 arguments in focus, against the premises and the conclusion of the store; both texts, by their vocabulary; and each row of the table of collisions above, against the live fault lines of the scene. The test `the_machines_assent_and_dissent_prove_each_statement_and_none_and_skip_each_argument` in `machines-tests/tests/demos.rs` runs both machines of both texts on a statement and on a claim with premises.
