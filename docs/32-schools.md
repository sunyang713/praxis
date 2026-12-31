# The schools

The schools is an example store that maps the debate over free will and moral responsibility in bare sentences of English, with no formula and no solver. Each of five schools of the debate is a key that writes the school's own theses, 23 sentences among the five. A student's key writes 37 more sentences, each the conclusion of a step, and writes the 42 steps and the 19 NOTs. One machine of the example's folder, `rules-of-inference`, reads the sentences of one claim by their forms and proves a step only where the step is one use of one rule: a syllogism, a conditional proof, a hypothetical syllogism, modus ponens, or modus tollens. It proves a NOT of a sentence with its denial, and a NOT of a conditional sentence with its first part and the denial of its second part. Trusting a school's key adopts the school's theses, and the view then accepts what the proved steps conclude from them, so the whole of a school's position is computed from the theses that the school wrote. A school denies a thesis of another school with a `sign` of exit 1, and a NOT forces each of those denials: the school's own view accepts every other sentence of a NOT over the thesis. A smaller second text, `schools-2`, maps the debate over personal identity in the same forms, and [the examples' application](23-web-interface.md#the-examples-application) opens both on [the terrain](23-web-interface.md#the-terrain), a page made for them.

## The sentences

A sentence of the store speaks of possible acts: an act is what an agent does in a possible situation, and the actual acts are those of the actual world. Each statement is one sentence of one of seven forms, and [the machine](#the-rules) knows a sentence by its whole text. No statement has a formula after it.

| Form | Example | Its denial |
|---|---|---|
| Every member of a kind has a property | "Every free act is avoidable." | "Some free act is not avoidable." |
| No member of a kind has a property | "No determined act is free." | "Some determined act is free." |
| Some member of a kind has a property | "Some actual act is free." | "No actual act is free." |
| Some member of a kind lacks a property | "Some free act is not avoidable." | "Every free act is avoidable." |
| One named thing has a property | "The act of Frankfurt's case is responsible." | "The act of Frankfurt's case is not responsible." |
| One named thing lacks a property | "The act of Frankfurt's case is not avoidable." | "The act of Frankfurt's case is avoidable." |
| A conditional sentence, whose two parts are sentences of the six forms above | "If every free act is avoidable, then every responsible act is avoidable." | None that the machine forms |

The denial of a sentence is the sentence of the same two terms that is true exactly when the first is false, and the machine forms it from the sentence's form alone. A kind is an adjective before the noun `act`, as in "free act", and a property is an adjective, so one adjective is the kind of one sentence and the property of another. An adjective is lowercase letters with hyphens between its parts, and the machine reads no meaning in it. The next table gives the meaning that the schools argue about.

| Adjective | An act is so when |
|---|---|
| `actual` | It is done in the actual world |
| `determined` | The state of the world before its agent was born, with the laws of nature, entails it |
| `pre-settled` | Whether it happens was settled before its agent was born, by facts that the agent has no choice about |
| `avoidable` | Its agent could have done otherwise |
| `free` | Its agent does it freely, with the control that moral responsibility requires |
| `responsible` | Its agent is morally responsible for it, and deserves blame or praise for it |
| `self-sourced` | Its agent is its ultimate source, and nothing beyond the agent's control is sufficient for it |
| `agent-caused` | Its agent causes it as a substance, and not by earlier events alone |
| `self-governed` | It issues from its agent's own mechanism, which responds to reasons |
| `agent-settled` | The agent's own reasons settle whether it happens, so it is no matter of luck |
| `folk-free` | It is free in the sense that ordinary thought has in mind |

Three thought experiments each name one act, and a sentence of one named thing begins with "The act of" and the name.

| Name | The act |
|---|---|
| `Frankfurt's case` | A bystander stands ready to make the agent act just so and never has to intervene, since the agent acts on the agent's own |
| `the manipulation case` | Neuroscientists covertly arrange the agent's reasons, and the agent acts on those reasons |
| `the ordinary case` | An agent whom no one manipulated acts on the agent's own reasons, in a world where determinism is true |

## The rules

`rules-of-inference` is a Python script, [`examples/schools/machines/rules-of-inference`](../examples/schools/machines/rules-of-inference), that reads the premises and the conclusion of one claim and nothing else of the store. It imports the standard library alone and asks no model and no solver. It proves a claim that is one use of one rule of the table, and its trace on standard error names the rule.

| Rule | Premises | Conclusion | An example of the store |
|---|---|---|---|
| A syllogism | Two sentences that share a middle term | A sentence of their two other terms | px-64, Camestres: from "Every free act is avoidable." and "No determined act is avoidable.", "No determined act is free." |
| A syllogism whose minor term names one thing | A sentence of a kind and a sentence of the named thing | A sentence of the named thing | px-78, Barbara: from "Every self-governed act is responsible." and "The act of the ordinary case is self-governed.", "The act of the ordinary case is responsible." |
| A syllogism whose middle term names one thing | Two sentences of the named thing | A sentence that some member of a kind has or lacks a property | px-68, Felapton: from "The act of Frankfurt's case is not avoidable." and "The act of Frankfurt's case is responsible.", "Some responsible act is not avoidable." |
| A syllogism with a stated member | Two sentences that share a middle term, and a third that states a member of a kind | A sentence that some member of a kind has or lacks a property | px-99, Fesapo: from "No determined act is responsible.", "Every responsible act is free.", and "Some actual act is responsible.", "Some free act is not determined." |
| A conditional proof | One or two sentences | A conditional sentence whose second part follows by a syllogism from the premises with its first part | px-66, by Barbara: from "Every responsible act is free.", "If every free act is avoidable, then every responsible act is avoidable." |
| A hypothetical syllogism | Two conditional sentences, of which one ends with the sentence that the other begins with | The conditional sentence of the two outer sentences | px-87: from "If every actual act is determined, then no actual act is free." and "If no actual act is free, then no actual act is responsible.", "If every actual act is determined, then no actual act is responsible." |
| Modus ponens | A conditional sentence and its first part | Its second part | px-67: from "If every free act is avoidable, then every responsible act is avoidable." and "Every free act is avoidable.", "Every responsible act is avoidable." |
| Modus tollens | A conditional sentence and the denial of its second part | The denial of its first part | px-69: from "If every free act is avoidable, then every responsible act is avoidable." and "Some responsible act is not avoidable.", "Some free act is not avoidable." |
| A NOT of a sentence with its denial | The two sentences | None | px-110: "No determined act is free." and "Some determined act is free." |
| A NOT of a conditional sentence | The conditional sentence, its first part, and the denial of its second part | None | px-114: "If the act of the ordinary case is responsible, then the act of the manipulation case is responsible.", "The act of the ordinary case is responsible.", and "The act of the manipulation case is not responsible." |

A syllogism has one of the 24 moods that traditional logic names. Fifteen moods hold whatever exists: Barbara, Celarent, Darii, Ferio, Cesare, Camestres, Festino, Baroco, Disamis, Datisi, Bocardo, Ferison, Calemes, Dimatis, and Fresison. Nine moods hold only where a kind has a member: Barbari, Celaront, Cesaro, Camestros, and Calemos need a member of the minor term, Darapti, Felapton, and Fesapo a member of the middle term, and Bamalip a member of the major term. The machine proves one of the nine only where a third premise states that member, or where the term names one thing. A third premise states a member of a kind when it says that some member of a kind has a property and the kind's adjective is one of its two terms, when it says that some member of that kind lacks a property, or when it says that one named thing has the adjective. The store uses eight moods: Barbara, Celarent, Darii, Camestres, and Ferison; Darapti and Felapton with a middle term that names one act, which traditional logic calls the expository syllogism; and Fesapo with a third premise.

A conditional proof concludes a conditional sentence from sentences that the view accepts. The machine proves it where the premises, with the first part of the conditional sentence added to them, give the second part by one syllogism. px-66 has the one premise "Every responsible act is free.", and that premise with "Every free act is avoidable." gives "Every responsible act is avoidable." by Barbara. [SPEC](../SPEC.md#claims-with-premises) states the rule that such a step rests on: premises with a further sentence imply a conclusion exactly when the premises imply the conditional sentence of the two. Each premise of each step of the store is a thesis of a school or the conclusion of another step, so no step rests on a supposition, and a view accepts a conditional sentence while it accepts neither of its parts.

A conditional sentence is the part of an argument that two schools share. The hard determinist and the libertarian schools both accept px-47, "If every actual act is determined, then no actual act is responsible." The first affirms its first part and concludes by modus ponens that no actual act is free or responsible. The second holds the denial of its second part, px-21, and concludes by modus tollens that some actual act is not determined.

The machine exits 1 on every other claim: a statement without premises, a claim with a sentence of another form, a claim whose sentences have two nouns, a syllogism with a premise that its mood does not use, and a NOT of two sentences of which neither is the denial of the other. "Every free act is avoidable." and "No free act is avoidable." are such a pair, since both are true where no act is free.

## The statements

[`examples/schools/claims`](../examples/schools/claims) is the whole store: one file of `praxis` commands, which a reader with `praxis` and `python3` installed runs line by line in a copy of the folder `examples/schools`. A school writes a thesis with `praxis claim --key`, and each further school that holds the thesis writes the same sentence with its own key, which adds that key's `sign` of exit 0 to the one claim.

| Claim | Thesis | Written and held by | Denied by |
|---|---|---|---|
| px-1 | Every responsible act is free. | All five schools | None |
| px-2 | Every determined act is pre-settled. | The hard determinist, libertarian, compatibilist, and hard incompatibilist schools | None |
| px-3 | No pre-settled act is avoidable. | The hard determinist and libertarian schools | The compatibilist school |
| px-4 | Some determined act is avoidable. | The compatibilist school | The hard determinist and libertarian schools |
| px-5 | Every free act is avoidable. | The hard determinist and libertarian schools | The compatibilist, hard incompatibilist, and revisionist schools |
| px-6 | The act of Frankfurt's case is not avoidable. | All five schools | None |
| px-7 | The act of Frankfurt's case is responsible. | The compatibilist, hard incompatibilist, and revisionist schools | The hard determinist and libertarian schools |
| px-8 | No pre-settled act is self-sourced. | The libertarian, compatibilist, and hard incompatibilist schools | None |
| px-9 | Every free act is self-sourced. | The hard incompatibilist school | The compatibilist and revisionist schools |
| px-10 | Every free act is folk-free. | The libertarian and compatibilist schools | The revisionist school |
| px-11 | Every folk-free act is self-sourced. | The libertarian and revisionist schools | The compatibilist school |
| px-12 | Every self-sourced act is agent-caused. | The libertarian, hard incompatibilist, and revisionist schools | None |
| px-13 | No actual act is agent-caused. | The hard incompatibilist and revisionist schools | The libertarian school |
| px-14 | Every self-governed act is responsible. | The compatibilist and revisionist schools | The hard determinist, libertarian, and hard incompatibilist schools |
| px-15 | The act of the ordinary case is self-governed. | All five schools | None |
| px-16 | The act of the ordinary case is determined. | The compatibilist and revisionist schools | None |
| px-17 | Some actual act is self-governed. | The compatibilist and revisionist schools | None |
| px-18 | The act of the manipulation case is not responsible. | All five schools | None |
| px-19 | If the act of the ordinary case is responsible, then the act of the manipulation case is responsible. | The hard determinist, libertarian, and hard incompatibilist schools | The compatibilist and revisionist schools |
| px-20 | Every actual act is determined. | The hard determinist school | The libertarian school |
| px-21 | Some actual act is responsible. | The libertarian school | The hard determinist and hard incompatibilist schools |
| px-22 | Every free act is agent-settled. | The libertarian and compatibilist schools | None |
| px-23 | Every agent-settled act is determined. | The compatibilist school | The libertarian school |

px-1 is the control condition, px-3 the transfer principle of the consequence argument, px-5 the leeway condition, px-9 the source condition, px-14 the thesis that self-government suffices, px-19 the thesis that no difference that matters lies between the two cases, and px-20 determinism. The student's key writes each other statement, and each of them is the conclusion of one or more steps.

| Claim | Sentence | Concluded by |
|---|---|---|
| px-24 | If no pre-settled act is avoidable, then no determined act is avoidable. | px-61 |
| px-25 | No determined act is avoidable. | px-62 |
| px-26 | Some pre-settled act is avoidable. | px-63 |
| px-27 | No determined act is free. | px-64, px-73 |
| px-28 | No determined act is responsible. | px-65 |
| px-29 | If every free act is avoidable, then every responsible act is avoidable. | px-66 |
| px-30 | Every responsible act is avoidable. | px-67 |
| px-31 | Some responsible act is not avoidable. | px-68 |
| px-32 | Some free act is not avoidable. | px-69 |
| px-33 | The act of Frankfurt's case is not responsible. | px-70 |
| px-34 | No determined act is self-sourced. | px-71 |
| px-35 | If every free act is self-sourced, then no determined act is free. | px-72 |
| px-36 | Some free act is not self-sourced. | px-74, px-98 |
| px-37 | If every folk-free act is self-sourced, then every free act is self-sourced. | px-75 |
| px-38 | Some folk-free act is not self-sourced. | px-77 |
| px-39 | The act of the ordinary case is responsible. | px-78 |
| px-40 | Some determined act is responsible. | px-79 |
| px-41 | Some determined act is free. | px-80 |
| px-42 | Some actual act is free. | px-82 |
| px-43 | The act of the ordinary case is not responsible. | px-83 |
| px-44 | Some self-governed act is not responsible. | px-84 |
| px-45 | If every actual act is determined, then no actual act is free. | px-85 |
| px-46 | If no actual act is free, then no actual act is responsible. | px-86 |
| px-47 | If every actual act is determined, then no actual act is responsible. | px-87 |
| px-48 | No actual act is free. | px-88, px-93 |
| px-49 | No actual act is responsible. | px-89 |
| px-50 | Some actual act is not determined. | px-90 |
| px-51 | Every free act is agent-caused. | px-91 |
| px-52 | If no actual act is agent-caused, then no actual act is free. | px-92 |
| px-53 | Some actual act is agent-caused. | px-94 |
| px-54 | No actual act is self-sourced. | px-95 |
| px-55 | No actual act is folk-free. | px-96 |
| px-56 | Some free act is not folk-free. | px-97 |
| px-57 | Some free act is not determined. | px-99 |
| px-58 | If every agent-settled act is determined, then every free act is determined. | px-100 |
| px-59 | Every free act is determined. | px-101 |
| px-60 | Some agent-settled act is not determined. | px-102 |

Two theses are also conclusions: px-76 concludes px-9, and px-81 concludes px-21. px-27, px-36, and px-48 each have two steps, which are two proofs from the theses of different schools.

## The steps

Each step is one use of one rule on at most three premises: 8 steps have one premise, 33 have two, and px-99 has three.

| Claim | Argument | Premises | Conclusion | Rule |
|---|---|---|---|---|
| px-61 | The consequence argument | px-2 | px-24 | A conditional proof by Celarent |
| px-62 | The consequence argument | px-24, px-3 | px-25 | Modus ponens |
| px-63 | The consequence argument | px-24, px-4 | px-26 | Modus tollens |
| px-64 | Incompatibilism by leeway | px-5, px-25 | px-27 | Camestres |
| px-65 | Incompatibilism by leeway | px-1, px-27 | px-28 | Camestres |
| px-66 | Frankfurt's case | px-1 | px-29 | A conditional proof by Barbara |
| px-67 | Frankfurt's case | px-29, px-5 | px-30 | Modus ponens |
| px-68 | Frankfurt's case | px-6, px-7 | px-31 | Felapton, whose middle term names one act |
| px-69 | Frankfurt's case | px-29, px-31 | px-32 | Modus tollens |
| px-70 | Frankfurt's case | px-30, px-6 | px-33 | Camestres, whose minor term names one act |
| px-71 | The source argument | px-8, px-2 | px-34 | Celarent |
| px-72 | The source argument | px-34 | px-35 | A conditional proof by Camestres |
| px-73 | The source argument | px-35, px-9 | px-27 | Modus ponens |
| px-74 | The source argument | px-35, px-41 | px-36 | Modus tollens |
| px-75 | Ordinary thought | px-10 | px-37 | A conditional proof by Barbara |
| px-76 | Ordinary thought | px-37, px-11 | px-9 | Modus ponens |
| px-77 | Ordinary thought | px-37, px-36 | px-38 | Modus tollens |
| px-78 | Self-government | px-14, px-15 | px-39 | Barbara, whose minor term names one act |
| px-79 | Self-government | px-16, px-39 | px-40 | Darapti, whose middle term names one act |
| px-80 | Self-government | px-1, px-40 | px-41 | Darii |
| px-81 | Self-government | px-14, px-17 | px-21 | Darii |
| px-82 | Self-government | px-1, px-21 | px-42 | Darii |
| px-83 | The manipulation argument | px-19, px-18 | px-43 | Modus tollens |
| px-84 | The manipulation argument | px-15, px-43 | px-44 | Felapton, whose middle term names one act |
| px-85 | Determinism | px-27 | px-45 | A conditional proof by Celarent |
| px-86 | Determinism | px-1 | px-46 | A conditional proof by Camestres |
| px-87 | Determinism | px-45, px-46 | px-47 | A hypothetical syllogism |
| px-88 | Determinism | px-45, px-20 | px-48 | Modus ponens |
| px-89 | Determinism | px-46, px-48 | px-49 | Modus ponens |
| px-90 | Determinism | px-47, px-21 | px-50 | Modus tollens |
| px-91 | Agent causation | px-9, px-12 | px-51 | Barbara |
| px-92 | Agent causation | px-51 | px-52 | A conditional proof by Camestres |
| px-93 | Agent causation | px-52, px-13 | px-48 | Modus ponens |
| px-94 | Agent causation | px-52, px-42 | px-53 | Modus tollens |
| px-95 | The revision | px-12, px-13 | px-54 | Camestres |
| px-96 | The revision | px-11, px-54 | px-55 | Camestres |
| px-97 | The revision | px-55, px-42 | px-56 | Ferison |
| px-98 | The revision | px-54, px-42 | px-36 | Ferison |
| px-99 | The Mind argument | px-28, px-1, px-21 | px-57 | Fesapo, with px-21 as the member of its middle term |
| px-100 | The Mind argument | px-22 | px-58 | A conditional proof by Barbara |
| px-101 | The Mind argument | px-58, px-23 | px-59 | Modus ponens |
| px-102 | The Mind argument | px-58, px-57 | px-60 | Modus tollens |

Seven arguments have a conditional sentence that a step concludes from sentences that both sides accept, and the sides part at it: one side holds its first part and takes modus ponens, and the other holds the denial of its second part and takes modus tollens. The manipulation argument has the conditional thesis px-19 in that place.

- The consequence argument: from px-2, the conditional sentence px-24. The hard determinist and libertarian schools hold the transfer principle px-3 and conclude px-25, and the compatibilist school holds px-4 and concludes px-26, the denial of px-3.
- Incompatibilism by leeway: from px-25 and the leeway condition px-5, px-27, that no determined act is free, and from px-27 and the control condition px-1, px-28.
- Frankfurt's case: from px-1, the conditional sentence px-29. The schools that hold the leeway condition conclude px-30, the principle of alternative possibilities, and then px-33 of the case. The schools that hold px-7 conclude px-31 from the case and then px-32, the denial of the leeway condition.
- The source argument: from px-8 and px-2, px-34, and from px-34 the conditional sentence px-35. The schools that accept the source condition px-9 conclude px-27 without the leeway condition, and the compatibilist school concludes px-36, the denial of px-9.
- Ordinary thought: from px-10, the conditional sentence px-37. The libertarian school holds px-11 and concludes the source condition px-9, and the compatibilist school concludes px-38, the denial of px-11.
- Self-government: from px-14 and the ordinary case, px-39, px-40, and px-41, that some determined act is free. From px-14 and px-17, px-21, that some actual act is responsible, and px-42.
- The manipulation argument: from the conditional thesis px-19 and px-18, px-43, and from px-43 and px-15, px-44, the denial of px-14.
- Determinism: from px-27 and from px-1, the conditional sentences px-45 and px-46, and from the two, px-47. The hard determinist school holds px-20 and concludes px-48 and px-49, and the libertarian school holds px-21 and concludes px-50, the denial of px-20.
- Agent causation: from px-9 and px-12, px-51, and from px-51 the conditional sentence px-52. The hard incompatibilist school holds px-13 and concludes px-48, and the libertarian school concludes px-53, the denial of px-13.
- The revision: from px-12 and px-13, px-54, that no actual act is self-sourced, and from px-54 and px-11, px-55. With px-42, that some actual act is free, px-56 and px-36 follow, the denials of px-10 and of px-9.
- The Mind argument, named for the journal in which its first versions appeared: from px-22, the conditional sentence px-58. The compatibilist school holds px-23 and concludes px-59, that every free act is determined. The libertarian school concludes px-57 by px-99 and then px-60, the denial of px-23.

## The NOTs

Each NOT joins a sentence with its denial, and px-114 joins a conditional sentence with its first part and the denial of its second part.

| Claim | Sentences that cannot all be true |
|---|---|
| px-103 | px-3 and px-26: the transfer principle |
| px-104 | px-25 and px-4: whether a determined act is avoidable |
| px-105 | px-30 and px-31: the principle of alternative possibilities |
| px-106 | px-5 and px-32: the leeway condition |
| px-107 | px-7 and px-33: whether the act of Frankfurt's case is responsible |
| px-108 | px-9 and px-36: the source condition |
| px-109 | px-11 and px-38: what ordinary thought requires |
| px-110 | px-27 and px-41: whether a determined act is free |
| px-111 | px-28 and px-40: whether a determined act is responsible |
| px-112 | px-14 and px-44: whether self-government suffices |
| px-113 | px-39 and px-43: whether the act of the ordinary case is responsible |
| px-114 | px-19, px-39, and px-18: whether the two cases differ |
| px-115 | px-20 and px-50: determinism |
| px-116 | px-48 and px-42: whether an actual act is free |
| px-117 | px-49 and px-21: whether an actual act is responsible |
| px-118 | px-13 and px-53: agent causation |
| px-119 | px-10 and px-56: whether free will is what ordinary thought takes it to be |
| px-120 | px-59 and px-57: whether a free act is determined |
| px-121 | px-23 and px-60: whether an agent settles only a determined act |

## The schools

Each school is a key that a line `praxis key` of the file makes, and the school's key writes each thesis that the school holds. No machine decides which school holds or denies a thesis: a `sign` records it, and the key of the `sign` is the school. A school's key signs exit 1 on a thesis by a line `praxis sign` of the file, and the last column gives, for each denial, the NOT over the thesis and the other sentences of that NOT, which the school's own view accepts.

| School | Theses | Denials |
|---|---|---|
| The hard determinist school | px-1, px-2, px-3, px-5, px-6, px-15, px-18, px-19, px-20 | px-4, by px-104 with px-25; px-7, by px-107 with px-33; px-14, by px-112 with px-44; px-21, by px-117 with px-49 |
| The libertarian school | px-1, px-2, px-3, px-5, px-6, px-8, px-10, px-11, px-12, px-15, px-18, px-19, px-21, px-22 | px-4, by px-104 with px-25; px-7, by px-107 with px-33; px-13, by px-118 with px-53; px-14, by px-112 with px-44; px-20, by px-115 with px-50; px-23, by px-121 with px-60 |
| The compatibilist school | px-1, px-2, px-4, px-6, px-7, px-8, px-10, px-14, px-15, px-16, px-17, px-18, px-22, px-23 | px-3, by px-103 with px-26; px-5, by px-106 with px-32; px-9, by px-108 with px-36; px-11, by px-109 with px-38; px-19, by px-114 with px-39 and px-18 |
| The hard incompatibilist school | px-1, px-2, px-6, px-7, px-8, px-9, px-12, px-13, px-15, px-18, px-19 | px-5, by px-106 with px-32; px-14, by px-112 with px-44; px-21, by px-117 with px-49 |
| The revisionist school | px-1, px-6, px-7, px-11, px-12, px-13, px-14, px-15, px-16, px-17, px-18 | px-5, by px-106 with px-32; px-9, by px-108 with px-36; px-10, by px-119 with px-56; px-19, by px-114 with px-39 and px-18 |

- The hard determinist school holds determinism, the two theses of the consequence argument, and the leeway condition, so steps conclude that no determined act is free, px-27, that no actual act is free, px-48, and that no actual act is responsible, px-49.
- The libertarian school holds the same theses of incompatibilism and px-21, that some actual act is responsible, so it concludes px-50, that some actual act is not determined. It holds that free will is what ordinary thought takes it to be and that ordinary thought requires a self-sourced act, so the source condition follows for it, and with px-12 it concludes px-53, that some actual act is agent-caused.
- The compatibilist school holds that some determined act is avoidable, that the act of Frankfurt's case is responsible, and that self-government suffices, so it concludes from the ordinary case that some determined act is responsible and free, px-40 and px-41, and from px-17 that some actual act is, px-21 and px-42. It holds the two theses of the Mind argument and concludes px-59, that every free act is determined.
- The hard incompatibilist school holds the source condition with px-2 and px-8, so px-27 follows for it without the leeway condition, which it denies. It holds px-12 and px-13, so px-48 and px-49 follow for it whether determinism is true or not: no step under them in its view has px-20 as a premise.
- The revisionist school holds that self-government suffices and that ordinary thought requires a self-sourced act, which no actual act is, px-54. It concludes that some actual act is free, px-42, that no actual act is folk-free, px-55, and that some free act is not folk-free, px-56.

The schools are positions of the map, each set of theses chosen so that the school's characteristic conclusions follow by the steps above; the page attributes none of them to a philosopher.

[A test](#the-tests) reads three properties of each school in the built store. A named view that trusts the school's key and the machine's key alone accepts the school's theses and the conclusions of the steps whose premises it accepts, and it reads no contradiction: such a view accepts 23 statements for the hard determinist school, 38 for the libertarian school, 32 for the compatibilist school, 29 for the hard incompatibilist school, and 24 for the revisionist school. That view accepts every other sentence of a NOT over each thesis that the school denies, and does not accept the thesis. The school's key signs exit 1 on no other claim. Since that view reads no contradiction, each step whose conclusion a NOT refutes there has a premise that the view does not accept. Followed by hand through the tables of this page, each such premise is a thesis that the school denies or the conclusion of a step with such a premise.

### The named views

The store has two named views, `default` and `compatibilism`. The goals of each are px-21, that some actual act is responsible, and px-41, that some determined act is free, the two questions of the debate. The named view `default` trusts the key of each of the five schools and the machine's key, and names each, so the trust row and the terrain name every school. It does not trust the student's key, so a statement that the student writes is accepted there only when a step that the machine proved concludes it from accepted premises. At the end of the log it accepts each of the 60 statements and reads each of the 19 NOTs as a contradiction, with 38 statements among them. The named view `compatibilism` trusts the compatibilist school's key and the machine's key alone and names every key, so it shows the debate from one school's ground: it accepts 32 statements and reads no contradiction.

## What the store does not state

A reader follows each step and each NOT from its sentences. In eight places the store states less than the debate does, or a step is larger than the others.

- The meaning of an adjective. No statement says what `pre-settled` or `responsible` means, and the machine reads the letters alone. The fixity of the past and the fixity of the laws of nature are part of the meaning of `pre-settled`, and no statement states either.
- That a named act exists. px-68, px-79, and px-84 conclude that some act of a kind has or lacks a property from two sentences of one named act. The name of the act is the member of the kind, and no statement says that the act of a case is one of the possible acts.
- A member in a third premise. px-99 is the one step of three premises, since Fesapo holds only where its middle term has a member, and px-21 states the member.
- The syllogism under a conditional proof. A conditional proof is one claim, and a reader who follows it reads a syllogism of three sentences of which two are the two parts of its conclusion.
- A kind of two adjectives. A kind is one adjective, so no sentence speaks of the acts that are neither determined nor agent-caused. The luck objection to such acts is therefore no step of the store, and px-12 is the thesis that the libertarian and hard incompatibilist schools draw from it.
- The step from one case to every case. px-19 is a conditional thesis, which three schools write and no step concludes. The manipulation argument refutes px-14 with it, and no step concludes from a case that no determined act is responsible.
- The denial of a conditional sentence. The machine forms no such denial, so the two schools that deny px-19 have the NOT px-114 of three sentences in its place.
- A denial. A `sign` of exit 1 is a school's judgement of a thesis, and no claim states it. Each of the 22 has a NOT over its thesis.

## The second text

[`examples/schools-2/claims`](../examples/schools-2/claims) maps the debate over personal identity in the same seven forms, with the noun `case` in place of `act`: a case is a later person taken with an earlier person. Its machine is a copy of `rules-of-inference`, byte for byte. Three schools write 12 theses, and the student's key writes 12 more sentences, 12 steps, and 8 NOTs.

| Adjective | A case is so when |
|---|---|
| `identity-preserving` | The later person is the earlier person |
| `mind-preserving` | The later person is psychologically continuous with the earlier |
| `organism-preserving` | The two are one living human organism |
| `branching` | A second later person is psychologically continuous with the same earlier person |
| `value-preserving` | What matters in survival is preserved |

A sentence of one named case begins with "The case of" and the name: `the transplant`, in which the cerebrum that carries a person's psychology moves into another body; `the fetus`, a later person taken with the earlier fetus, which had no mental life; and `Lefty`, the left one of the two persons of the fission case, in which each half of a person's brain carries the person's psychology into a body of its own.

| Claim | Thesis | Written and held by | Denied by |
|---|---|---|---|
| px-1 | The case of the transplant is not organism-preserving. | All three schools | None |
| px-2 | The case of the transplant is identity-preserving. | The psychological school and the school that identity is not what matters | The animalist school |
| px-3 | Every identity-preserving case is organism-preserving. | The animalist school | The psychological school and the school that identity is not what matters |
| px-4 | The case of the fetus is organism-preserving. | All three schools | None |
| px-5 | The case of the fetus is not mind-preserving. | All three schools | None |
| px-6 | Every organism-preserving case is identity-preserving. | The animalist school | The psychological school and the school that identity is not what matters |
| px-7 | Every identity-preserving case is mind-preserving. | The psychological school and the school that identity is not what matters | The animalist school |
| px-8 | The case of Lefty is mind-preserving. | The psychological school and the school that identity is not what matters | None |
| px-9 | The case of Lefty is branching. | The psychological school and the school that identity is not what matters | None |
| px-10 | No branching case is identity-preserving. | The psychological school and the school that identity is not what matters | None |
| px-11 | Every mind-preserving case is value-preserving. | The school that identity is not what matters | The psychological school |
| px-12 | Every value-preserving case is identity-preserving. | The psychological school | The school that identity is not what matters |

px-3 and px-6 are the two halves of the biological criterion, px-7 and px-10 are two halves of the psychological criterion, and px-12 is the thesis that identity is what matters in survival.

| Claim | Sentence | Concluded by | From | Rule |
|---|---|---|---|---|
| px-13 | Some identity-preserving case is not organism-preserving. | px-25 | px-1, px-2 | Felapton, whose middle term names one case |
| px-14 | The case of the transplant is not identity-preserving. | px-26 | px-3, px-1 | Camestres, whose minor term names one case |
| px-15 | The case of the fetus is identity-preserving. | px-27 | px-6, px-4 | Barbara, whose minor term names one case |
| px-16 | Some identity-preserving case is not mind-preserving. | px-28 | px-5, px-15 | Felapton, whose middle term names one case |
| px-17 | The case of the fetus is not identity-preserving. | px-29 | px-7, px-5 | Camestres, whose minor term names one case |
| px-18 | Some organism-preserving case is not identity-preserving. | px-30 | px-17, px-4 | Felapton, whose middle term names one case |
| px-19 | The case of Lefty is not identity-preserving. | px-31 | px-10, px-9 | Celarent, whose minor term names one case |
| px-20 | If every mind-preserving case is value-preserving, then the case of Lefty is value-preserving. | px-32 | px-8 | A conditional proof by Barbara |
| px-21 | The case of Lefty is value-preserving. | px-33 | px-20, px-11 | Modus ponens |
| px-22 | Some value-preserving case is not identity-preserving. | px-34 | px-19, px-21 | Felapton, whose middle term names one case |
| px-23 | The case of Lefty is not value-preserving. | px-35 | px-12, px-19 | Camestres, whose minor term names one case |
| px-24 | Some mind-preserving case is not value-preserving. | px-36 | px-20, px-23 | Modus tollens |

Its NOTs each join a sentence with its denial: px-37 of px-3 and px-13, px-38 of px-2 and px-14, px-39 of px-7 and px-16, px-40 of px-15 and px-17, px-41 of px-6 and px-18, px-42 of px-12 and px-22, px-43 of px-21 and px-23, and px-44 of px-11 and px-24. Its goals are px-12, that identity is what matters, and px-13, that a person can survive without the person's organism.

| School | Theses | Denials |
|---|---|---|
| The psychological school | px-1, px-2, px-4, px-5, px-7, px-8, px-9, px-10, px-12 | px-3, by px-37 with px-13; px-6, by px-41 with px-18; px-11, by px-44 with px-24 |
| The animalist school | px-1, px-3, px-4, px-5, px-6 | px-2, by px-38 with px-14; px-7, by px-39 with px-16 |
| The school that identity is not what matters | px-1, px-2, px-4, px-5, px-7, px-8, px-9, px-10, px-11 | px-3, by px-37 with px-13; px-6, by px-41 with px-18; px-12, by px-42 with px-22 |

The conditional sentence px-20 is the part of the fission argument that two schools share. The school that identity is not what matters holds px-11 and concludes by modus ponens that the case of Lefty is value-preserving, and then px-22, the denial of px-12. The psychological school holds px-12, concludes px-23 from it, and concludes by modus tollens px-24, the denial of px-11.

Its one named view, `default`, trusts the keys of the three schools and the machine's key and not the student's key. At the end of the log's 83 actions it accepts each of the 24 statements and reads each of the 8 NOTs as a contradiction. A named view that trusts one school's key and the machine's key reads no contradiction, and it accepts 16 statements for the psychological school, 8 for the animalist school, and 16 for the school that identity is not what matters, which [the same test](#the-tests) reads.

## Building the stores

One rule of the root `Makefile` runs each file `claims` in a copy of its folder and then runs `praxis verify` on the store. No step asks a model or a solver, and no step fetches a package: the machine is a Python script that imports the standard library alone, and the build runs it with `python3`. A line `praxis key NAME` of a file makes a key of the store's own in the store's folder, under `.praxis/keys/`, and a line `praxis claim --key NAME` or `praxis sign --key NAME` then takes the key by its NAME. `praxis view machine machines/rules-of-inference` makes the machine's key, and `praxis work` with the query of the claims with premises has the machine sign its exit on each step and each NOT. <a href="../../logs/schools.txt">The log of the schools</a> and <a href="../../logs/schools-2.txt">the log of the second text</a> are the texts that `praxis log` prints for the two built stores; `make site` writes them into the site, and no file of the tree contains them.

## In the web interface

The page `terrain` is this example's own: its source is [`examples/schools/terrain.rs`](../examples/schools/terrain.rs) with its sheet `terrain.css`, beside the file `claims`, and no program of Praxis contains it. The folder of each text has a file [`render`](23-web-interface.md#the-render-file) that names the page, so [the examples' application](23-web-interface.md#the-examples-application), with which `make site` writes the site, opens each on [the terrain](23-web-interface.md#the-terrain). The page reads the text of no statement: it takes each sentence that it shows from the view's reading of the claim. Each school stands at a corner of the map, the student who wrote the conclusions, the steps, and the NOTs is a chip at the map's top-left corner and stands at no corner, and each statement lies toward the schools whose ground holds it, nearer the centre the more schools stand on it. Pressing a school's name trusts it or stops trusting it, and the ticks on the statements that its ground holds darken or fade with it. A zigzag joins two sentences that the machine proved cannot both be true, and the NOT of three sentences is three zigzags. The zigzag of the claim of the action at the position, and of the claim in focus, is heavy, and it is solid and red where the view accepts each sentence of its NOT. Each other zigzag is 1 px wide, so the map shows the contradictions of one claim heavily at a time. A ring 2 px wide marks the statement of the action at the position, and a ring 1 px wide marks each premise of its steps. The notes at the left of the map give [the account of a step](#the-account-of-a-step). [The hood](23-web-interface.md#the-hood) is under both, and the shell's pane says why the claim in focus is accepted.

### The account of a step

The notes say what the action at the position did. With a claim in focus, they say the same of the claim in focus. The page returns seven parts, from the top.

1. The position, as "Step 96 of 240". The log of the schools has 240 actions: the 59 with which the five schools write and sign their theses, the 37 with which the student writes the sentences that the steps conclude, the 61 that write the steps and the NOTs, the 61 `sign` actions of the machine, and the 22 `sign` actions of exit 1 with which a school denies a thesis.
2. The kind of the claim and the key of the action, as "A statement that the hard determinist school wrote, denied by the compatibilist school:". A claim without premises is "A statement", a claim with premises and a conclusion is "A step", and a claim with premises and no conclusion is "A NOT". The key has the name that the view's file gives it. The first action on a claim reads "written by". A later `sign` on a statement reads "held by" for exit 0 and "denied by" for exit 1. A `sign` of a key of a `machine` line of the view's file reads "proved by" for exit 0 and "not proved by" for exit 1, and a `sign` of another key on a claim with premises reads "signed by" or "refused by". With a claim in focus, the line names each key that signed the claim in the log at the position, in the same words.
3. The sentences of the claim, each whole, and each a button that puts its statement in focus. Before each sentence is the glyph of its statement's state at the position: ✓ for accepted, ○ for not accepted, ⊥ for a contradiction, ⊖ for set aside, ± for contested, and · for a statement that the log does not hold at the position. A statement is its one sentence. Where no trusted key signed exit 0 on the statement and a step in the log at the position concludes it, the premises of one such step follow under the words "which a step concludes from": the first step that the view accepts with each of its premises, or else the first that the view accepts, or else the first of the log. A step is its premises under "From" and its conclusion under "it follows that". A NOT is its premises under "These cannot all be true:".
4. One line that says what the view answers about the claim at the position.
5. With an accepted claim in focus, a line that counts the other statements that would stop being accepted if the claim were set aside. The probe of that change gives the count.
6. A button for each step that concludes the statement and for each NOT that names it, and a button for each goal of the view with the view's answer to it.
7. The legend: twelve marks, each drawn as the map draws it, with two to four words. The shell draws the legend in [the legend's panel](23-web-interface.md#the-legend), and two sentences after it stay in the notes and say what a tick points to and what a press does.

The line of the fourth part is one of these, with the names, the counts, and the sentences of the store in the places of the examples. For a statement the page takes the first row of the table that holds.

| The claim | What the view answers at the position | The line |
|---|---|---|
| A statement | It is in the view's contradiction | "A contradiction: this view accepts the statement and “Some determined act is free.”, and a NOT that the rules of inference proved says that the two cannot both be true." |
| A statement | It is accepted, and one trusted key signed exit 0 on it and another exit 1 | "Contested: the hard determinist school and the libertarian school hold the statement and the compatibilist school denies it, and this view trusts each of those keys." |
| A statement | It is accepted, and a trusted key signed exit 0 on it | "Accepted: the hard determinist school holds the statement, and this view trusts that key." |
| A statement | It is accepted, and no trusted key signed exit 0 on it | "Follows: this view accepts every premise of a step that the rules of inference proved, and the step concludes the statement." |
| A statement | It is not accepted, and it is the one premise that is not accepted of an accepted NOT | "Refuted: this view accepts “Some actual act is responsible.”, and a NOT that the rules of inference proved says that the two cannot both be true." |
| A statement | It is not accepted, and a trusted key signed exit 1 on it | "Denied: the hard determinist school and the libertarian school deny the statement, and no key that this view trusts holds it." |
| A statement | It is not accepted, and an accepted step concludes it | "Not accepted: a step that the rules of inference proved concludes the statement, and this view does not accept 1 of the step's 2 premises." |
| A statement | It is not accepted, and a step that is not accepted concludes it | "Not accepted: a step concludes the statement, and no key that this view trusts has proved the step." |
| A statement | It is not accepted, and no step concludes it | "Not accepted: the student signed the statement, and this view does not trust that key." |
| A step | It is accepted, and each of its premises is accepted | "The rules of inference proved the step, and this view accepts all 2 premises, so it accepts the conclusion." |
| A step | It is accepted, and a premise is not accepted | "The rules of inference proved the step. The conclusion follows once this view accepts every premise: here it does not accept 1 of the 2, which the compatibilist school denies." |
| A step | It is not accepted | "Stated, not yet proved: no key that this view trusts has signed the step." |
| A NOT | It is accepted, and each of its two premises is accepted | "A contradiction: this view accepts both sentences, and they cannot both be true." |
| A NOT | It is accepted, and one of its two premises is not accepted | "Refuted: this view accepts the other sentence, so “No determined act is avoidable.” cannot be true here." |
| A NOT | It is accepted, and neither of its two premises is accepted | "No contradiction here: this view accepts neither sentence." |
| A NOT | It is accepted, and each of its three premises is accepted | "A contradiction: this view accepts all 3 sentences, and they cannot all be true." |
| A NOT | It is accepted, and one of its three premises is not accepted | "Refuted: this view accepts the other 2 sentences, so “If the act of the ordinary case is responsible, then the act of the manipulation case is responsible.” cannot be true here." |
| A NOT | It is not accepted | "Stated, not yet proved: no key that this view trusts has signed the NOT." |

The page has a line as well for each case that the table leaves out: a claim that is set aside, a claim that the log does not hold at the position, a step whose conclusion is set aside, a NOT of one premise, a NOT of three premises of which two or more are not accepted, and a step or a NOT on which a trusted key signed exit 1. The line of a step names a school that denies a premise only where a trusted key signed exit 1 on a premise that the view does not accept.

The page takes each line from the core's view at the position: the claim's premises and its conclusion, the `sign` actions on it and their keys, and the sets of the accepted claims, the contested claims, the claims in a contradiction, and the claims set aside. It reads no sentence to choose a line and reads no name out of a statement. "Refuted" says that the view accepts a NOT and each of its premises but one, "denied" says that a trusted key signed exit 1, and "follows" says that the view accepts a step and each of its premises.

### Reading the store on the page

The page opens in the log's order, and the choice of the order beside the timeline gives the order of derivation, which puts the actions on one claim together, each premise before the claims that rest on it, and a conclusion directly before the first step that concludes it, so each position is a state that a log can have. The lines below follow from the order of derivation and from the words of the page's source. In that order and in the named view `default`, the consequence argument reads as follows.

- At the action that writes px-3, the transfer principle, the notes say "A statement, written by the hard determinist school:" and "Accepted: the hard determinist school holds the statement, and this view trusts that key."
- At the `sign` of exit 1 of the compatibilist school on px-3, the notes say "A statement that the hard determinist school wrote, denied by the compatibilist school:" and "Contested: the hard determinist school and the libertarian school hold the statement and the compatibilist school denies it, and this view trusts each of those keys."
- At the action that writes px-25, the notes say "A statement, written by the student:" and "Not accepted: the student signed the statement, and this view does not trust that key."
- At the `sign` of the machine on px-62, the notes list px-24 and px-3 under "From" and px-25 under "it follows that", and say "The rules of inference proved the step, and this view accepts all 2 premises, so it accepts the conclusion." The map draws a line from each of the two premises to the place of px-25.
- At the `sign` of the machine on the NOT px-104, the notes list px-25 and px-4 under "These cannot all be true:" and say "A contradiction: this view accepts both sentences, and they cannot both be true." The zigzag between px-25 and px-4 is solid, red, and 3 px wide.

In the named view `compatibilism`, which trusts the compatibilist school and the machine alone, the same actions read otherwise. At the `sign` of the machine on px-62 the notes say "The rules of inference proved the step. The conclusion follows once this view accepts every premise: here it does not accept 1 of the 2, which the compatibilist school denies." At its `sign` on the NOT px-104 they say "Refuted: this view accepts the other sentence, so “No determined act is avoidable.” cannot be true here."

A check of an earlier revision of this example had the examples' application print the scene of the terrain at the end of the log. In the named view `default` the scene held five schools, each trusted, the student's chip, a mark for each of the 60 statements, and a fault line for each of the 19 NOTs, each a contradiction; in the named view `compatibilism` it held one trusted school and no contradiction. The tree keeps no test of a page's scene, and no browser has drawn the page on this store.

## The tests

`make site` builds each of the two stores from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. Two tests of `machines-tests/tests/schools.rs` read the example:

- `the_rules_of_inference_prove_one_use_of_one_rule_and_no_other_claim` runs the machine on 13 claims that it proves, one or more of each rule of [the rules](#the-rules), and on 11 that it does not prove: a syllogism of no mood, Fesapo without its third premise, a syllogism with a premise that its mood does not use, a conditional sentence whose first part its syllogism does not use, the first part of a conditional sentence from its second part, the denial of its second part from the denial of its first, a NOT of two sentences of which neither is the denial of the other, a NOT of one sentence, a claim whose sentences have two nouns, a claim with a sentence of another form, and a statement without premises. It reads that the machine of the second text has the same bytes.
- `each_file_claims_maps_a_debate_and_the_rules_of_inference_prove_each_step` runs each file `claims` in a copy of its folder and runs `praxis verify` on the store. It reads the statements of the store in their order, that the named view `default` accepts every claim, and that the statements in a contradiction there are the premises of the NOTs. For each school it reads the three properties that [the schools](#the-schools) states, in a named view that trusts the school's key and the machine's key alone.
