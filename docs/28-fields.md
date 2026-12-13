# The fields Praxis draws on

Praxis takes one part from each of several fields, and none of the fields contains Praxis whole. A claim is a proposition, as in logic, and a machine's run proves the claim, as a program proves its type. The accepted claims are a least fixpoint, as in logic programming, and each claim keeps its reasons, as in truth maintenance. An agent's loops are feedback loops, as in cybernetics. A signed action is a statement that a key says, as in the logic of authentication, and the log is a journal from which every state is derived, as in double-entry bookkeeping. This page names each field, the part that Praxis takes from it, and its sources. Each quotation below was read on the page that it cites. [Prior art](27-prior-art.md) gives the results from engineering that the design uses.

```mermaid
flowchart LR
  accTitle: Each field and the part of Praxis that it gives
  types[/"logic and type theory"/] -->|"a proof is a program"| machine[/"a machine proves a claim"/]
  lp[/"logic programming"/] -->|"the least fixpoint"| accepted[/"what is accepted"/]
  tms[/"truth maintenance"/] -->|"reasons and nogoods"| derived[/"derived claims and NOTs"/]
  cyb[/"cybernetics"/] -->|"feedback"| loops[/"the four loops"/]
  acts[/"speech acts"/] -->|"directions of fit"| loops
  trust[/"authentication logic"/] -->|"a key says"| view[/"each agent's view"/]
  data[/"provenance and replication"/] -->|"why, and union"| log[/"the log"/]
  books[/"bookkeeping"/] -->|"a journal of entries"| log
```

Each parallelogram on the left is a field, and each on the right is a part of Praxis. Each arrow is labeled with what the field gives. The diagram is drawn by hand.

## Logic and type theory

The Curry–Howard correspondence pairs logic with programming. Wadler states it: "for each proposition in the logic there is a corresponding type in the programming language—and vice versa", and "for each proof of a given proposition, there is a program of the corresponding type—and vice versa" ([Wadler, "Propositions as Types"](https://doi.org/10.1145/2699407), p. 1). Howard's notes of 1969, printed in 1980, prove the correspondence for implication: "Given any derivation of Γ → β in P(⊃) we can find a construction of Γ → β and conversely" ([Howard, "The Formulae-as-Types Notion of Construction"](https://www.cs.cmu.edu/~crary/819-f09/Howard80.pdf), p. 481). In Praxis, a claim is a proposition, and a machine that runs on the claim and exits 0 is the program that proves it.

Martin-Löf reads a proposition as a task: among the readings of a ∈ A, "A is a problem (task)" and "a is a method of solving the problem (doing the task) A" ([Martin-Löf, *Intuitionistic Type Theory*](https://archive-pml.github.io/martin-lof/pdfs/Bibliopolis-Book-retypeset-1984.pdf), p. 4). SPEC's first sentence about a claim, "a claim is a proposition and a task at once", is that reading.

A checker can decide whether a text is a proof of a statement, although no procedure decides whether every statement has a proof. Barendregt and Wiedijk write that "although provability is undecidable, being a proof of a given statement is decidable", and name the de Bruijn criterion for a system whose proofs "a small program" can check independently ([Barendregt and Wiedijk, "The challenge of computer mathematics"](https://doi.org/10.1098/rsta.2005.1650), preprint pp. 11–12). [Pollack](https://www.brics.dk/RS/97/18/BRICS-RS-97-18.pdf) adds the limit: a checker certifies that a proof is valid, and no checker certifies that a statement says what its author meant. So Praxis checks each run and signature, and each agent chooses the machines that it trusts to mean what their claims say.

## Logic programming and fixpoints

A claim with premises is a Horn clause, and a NOT is a goal clause, a clause with no conclusion ([SPEC's Horn clauses](../SPEC.md#horn-clauses)). Van Emden and Kowalski gave the meaning of such a program as a fixpoint: "the input-output relation which is the minimal fixpoint of a transformation associated with the program" ([van Emden and Kowalski, "The Semantics of Predicate Logic as a Programming Language"](https://doi.org/10.1145/321978.321991), p. 733). The accepted claims of a view are that least set: a claim is in it when a trusted machine proved it, or when it is the conclusion of a claim in the set whose premises are all in the set. Tarski's fixpoint theorem guarantees that such a least set exists for every increasing function on a complete lattice ([Tarski, "A lattice-theoretical fixpoint theorem and its applications"](https://doi.org/10.2140/pjm.1955.5.285), p. 286).

Argumentation theory has the same shape. Dung defines an argumentation framework as "a pair AF = ⟨AR, attacks⟩", and its grounded extension is "the least fixed point" of the framework's function ([Dung, "On the acceptability of arguments"](https://doi.org/10.1016/0004-3702(94)00041-X), pp. 326, 329). A NOT whose premises are all accepted corresponds to an attack that succeeds, and the view reads a contradiction.

## Truth maintenance

A truth maintenance system records the reason for each belief, so that a program can withdraw the belief when the reason fails ([Doyle's truth maintenance system](https://dspace.mit.edu/handle/1721.1/5733), as [Prior art](27-prior-art.md#logic-programming-and-truth-maintenance) quotes it). De Kleer's assumption-based system keeps, for each belief, the sets of assumptions under which it holds, and records each set that leads to a contradiction as a nogood ([de Kleer, "An Assumption-based TMS"](https://www.dekleer.org/Publications/An%20Assumption-Based%20TMS.pdf)). In Praxis, a claim with premises is the reason for its conclusion, a derived claim stops being derived when a premise is revised, and a NOT is a nogood: the claims that it names cannot all be accepted without a contradiction.

## Cybernetics and control

Wiener named the field in 1948 for the study of control and communication in the animal and the machine ([Wiener, *Cybernetics*](https://archive.org/details/norbert-wiener-cybernetics), introduction), and defined its central loop in 1954: "This control of a machine on the basis of its *actual* performance rather than its *expected* performance is known as *feedback*" ([Wiener, *The Human Use of Human Beings*](https://bob.cs.ucdavis.edu/assets/ecs188/weiner_humanuse.pdf), p. 24). A `sign` records a machine's actual exit on a claim, and what is accepted changes with the exits, never with what an agent expected.

Conant and Ashby proved that "any regulator that is maximally both successful and simple *must* be isomorphic with the system being regulated" ([Conant and Ashby, "Every good regulator of a system must be a model of that system"](http://pespmc1.vub.ac.be/books/Conant_Ashby.pdf), p. 89). A store is such a model: its claims state what is so, its machines report on the world, and its agents act where a claim is not accepted. Ashby's law of requisite variety bounds what the model can govern, "only variety in R can force down the variety due to D" ([Ashby, *An Introduction to Cybernetics*](http://pespmc1.vub.ac.be/books/IntroCyb.pdf), p. 207): a store governs only what its claims can state.

The four loops of Praxis have the form that control engineering gives a controller. Burns and his coauthors describe the loop at the center of Borg, Omega, and Kubernetes: "it compares a desired state … against the observed state …, and takes actions to converge the observed and desired states" ([Burns et al., "Borg, Omega, and Kubernetes"](https://doi.org/10.1145/2890784), *ACM Queue* printing, p. 82). SPEC's loop "takes what is wanted of the relation, less what is there, and writes the rest" ([Reconciliation: the four loops](../SPEC.md#reconciliation-the-four-loops)). The same loop appears in psychology as Miller, Galanter, and Pribram's Test-Operate-Test-Exit unit, which acts until what is wanted and what is there agree ([*Plans and the Structure of Behavior*](https://archive.org/details/plansstructureof00mill), chapter 2), and in quality control as Shewhart's three steps, specification, production, and inspection, drawn as a circle ([Shewhart, *Statistical Method from the Viewpoint of Quality Control*](http://hdl.handle.net/10263/6845), p. 45). [The four loops](15-four-loops.md) describes each loop of Praxis.

Pask's conversation theory gives the check that ingesting a document uses. An explanation is accepted "if, and only if, an explanation of P and Q can also be derived from the explanation of T", the "necessary cyclicity or 'getting back' property" ([Pask, "Conversational Techniques in the Study and Practice of Education"](https://doi.org/10.1111/j.2044-8279.1976.tb02981.x), p. 16). [Ingesting a document](10-ingest.md) proves both that the document gives each proposition and that the propositions give the document.

## Speech acts

Searle classifies an utterance by its direction of fit. A shopping list is meant "to get the world to match the words", and a detective's list of what the shopper bought is meant "to make the words match the world" ([Searle, "A Taxonomy of Illocutionary Acts"](https://conservancy.umn.edu/server/api/core/bitstreams/f1857cae-5ee1-453c-803e-4e11854b2bf6/content), p. 346). An assignment is the shopper's list, a request that a machine run on a claim, and a `sign` is the detective's list, a record of what the run found. The loop of work reconciles the two.

## Authentication and trust

Every action of a store is signed by a key, and a signature shows who asserts an action, not that the action is true. Abadi, Burrows, Lampson, and Plotkin write that "the key K says s when s is asserted in a message decrypted with K" ([Abadi et al., "A Calculus for Access Control in Distributed Systems"](https://doi.org/10.1145/155183.155225), p. 707), and Burrows, Abadi, and Needham's logic of authentication separates "P said X" from belief in X, which needs a premise that P has jurisdiction over X ([Burrows, Abadi, and Needham, "A Logic of Authentication"](https://doi.org/10.1145/74850.74852), p. 2). In Praxis, a `sign` counts for an agent only where the agent trusts both its key and its machine.

Blaze, Feigenbaum, and Lacy argue for "local control of trust relationships", which avoids "a globally known, monolithic hierarchy of "certifying authorities"" ([Blaze, Feigenbaum, and Lacy, "Decentralized Trust Management"](https://doi.org/10.1109/SECPRI.1996.502679), p. 165). Praxis has no authority above the agents: each agent's view is a function of the log and of the machines and keys that the agent trusts, and two agents can read one log differently.

## Provenance and replicated data

Green, Karvounarakis, and Tannen show that the provenance of a query's answer, why each answer holds, is one algebra over many kinds of database, and extend it "to datalog queries by considering semirings with fixed points" ([Green, Karvounarakis, and Tannen, "Provenance Semirings"](https://doi.org/10.1145/1265530.1265535), p. 1). An accepted claim's provenance in Praxis is the claims that derive it, down to the claims that a machine proved.

A store's log is a set of actions, and a merge of two stores is their union ([SPEC](../SPEC.md)). Shapiro and his coauthors define a conflict-free replicated data type by the property that "correct replicas that have delivered the same updates have equivalent state", which holds when the merge is "commutative", "idempotent", and "associative" ([Shapiro et al., "Conflict-free Replicated Data Types"](https://doi.org/10.1007/978-3-642-24550-3_29), p. 4). A union of sets has all three properties, so two agents that hold the same actions hold the same log.

## Bookkeeping and organizations

Pacioli's double entry, printed in 1494, keeps a journal of entries from which the ledger and every balance are derived, with each entry posted twice so that debit and credit agree ([Pacioli, *Summa de arithmetica*, in Geijsbeek's translation](https://archive.org/details/cu31924030162147), chapter 14). A store's log has the same role: the log records each action once, and every state of a claim is computed from the log, never stored beside it.

Polanyi describes science as many helpers who fit pieces of one puzzle "in sight of the others", each choosing the next step from what the others have placed ([Polanyi, "The Republic of Science"](https://sciencepolicy.colorado.edu/students/envs_5100/polanyi_1967.pdf), p. 1). Agents of Praxis coordinate the same way: each runs its own loops and its own strategies, and the store is all that they share.
