# Prior art

Each part of Praxis's design uses a result from logic, from provenance, from the theory of distributed systems, or from a standard such as POSIX. [SPEC](../SPEC.md) cites each result where the design uses the result.

```mermaid
flowchart LR
  accTitle: Each part of the design and the result that it uses
  horn[/"Horn clauses, from logic programming"/] -->|gives| claims[/"The graph of claims"/]
  tms[/"Justifications, from truth maintenance"/] -->|gives| claims
  claims -->|is monotone, so gives| view[/"A view that needs no coordination"/]
  calm[/"The CALM theorem, from monotonic logic"/] -->|gives| view
  hash[/"Content addressing"/] -->|gives| change[/"A change to a claim as a new claim"/]
  prov[/"wasRevisionOf, from W3C PROV"/] -->|gives| change
  posix[/"The exit values of POSIX test"/] -->|gives| code[/"A machine's exit code"/]
  ssh[/"ssh-keygen -Y sign"/] -->|gives| signature[/"An action's signature"/]
  turing[/"Turing on termination"/] -->|gives| limit[/"A run's time limit"/]
  detectors[/"Failure detectors and partial synchrony"/] -->|gives| lease[/"The lease"/]
  fencing[/"Fencing tokens"/] -->|gives| lease
```

Each parallelogram on the left is a result from another field, and each arrow, labeled "gives", points to the part of Praxis's design that uses the result. The graph of claims is built of AND and OR alone, so the graph also gives a view that needs no coordination. The diagram is drawn by hand.

## Logic programming and truth maintenance

A claim, Praxis's one unit of knowledge and of work, either has a statement or names other claims as its premises and at most one claim as its conclusion. A claim with premises has the shape of a Horn clause, the rule of Prolog and Datalog. The premises of one claim form an AND, and several claims with the same conclusion form an OR. A claim with premises and no conclusion is a constraint, as `:- a, b.` is in Datalog, and Praxis calls such a claim a NOT.

Prolog takes a rule as given, but Praxis takes a claim with premises as a claim to prove. A machine, a program that runs on a claim and proves the claim or does not, proves a claim with premises before the claim gives its conclusion. The proof is needed because a claim with premises can be untrue: a claim with premises that counted with no proof would let any agent have any conclusion derived.

Truth maintenance systems have the same structure. [Doyle's truth maintenance system](https://dspace.mit.edu/handle/1721.1/5733) serves reasoning programs that must "revise their beliefs when discoveries contradict these assumptions", and the system serves them "by recording and maintaining the reasons for program beliefs". [Lecture notes on the field](https://cis.temple.edu/~giorgio/cis587/readings/tms.html) say "A justification node has inputs from sentence nodes, its premises or justifiers, and has output to a sentence node, its conclusion or justificand." A claim with premises stands where that field says "justification", and a `sign` of exit 0 that counts in the agent's view stands where that field has a belief at the base.

## Monotonic logic

Praxis reads a store, the folder `.praxis` that contains claims and a log of the actions written to the store, with no coordination among the agents that write to the store: the people, LLM sessions, and scripts that sign the actions with their keys. Accepted is built of AND and OR alone, so a new `sign` that counts never makes an accepted claim not accepted, and no view depends on the order in which machines ran or in which actions were written.

The CALM theorem, in [Hellerstein and Alvaro's statement](https://arxiv.org/abs/1901.01930), gives the general form: "the programs that have consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic". The order of the `sign` actions changes when an answer is known and how much work it costs, and never what the answer is.

## Content addressing and provenance

A claim is named by its content, so a change to a claim is a new claim. An entry, a claim or an action, is its bytes, and its id is the SHA-256 of those bytes, with no header added. A statement that git already names by the SHA-256 of its bytes keeps that name. A commit's claim is the bytes that git hashes for the commit, which begin with the header that [Pro Git](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) describes as the object's type, "a space followed by the size in bytes of the content", and "a final null byte", so in a repository that uses SHA-256 the claim's id is the commit's hash.

A `revise` action, the entry of a store's log that records a revision, names a revision and each claim it revises, after `wasRevisionOf` in [W3C's PROV data model](https://www.w3.org/TR/prov-dm/#concept-revision), where "A revision is a derivation for which the resulting entity is a revised version of some original." The earlier claim keeps its `sign` actions, so a `sign` of exit 0 on a claim about commit A stays true of commit A.

## Exit codes, signatures, and termination

A machine's exit codes and an action's signature use existing standards, and a run's time limit comes from Turing's result on termination.

A machine's exit codes are those of `test`, for which [POSIX](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/test.html) states "The following exit values shall be returned": 0, "expression evaluated to true"; 1, "expression evaluated to false or expression was missing"; and more than 1, "An error occurred". An exit above 1 gives nothing to sign.

[Turing's "On Computable Numbers"](https://doi.org/10.1112/plms/s2-42.1.230) implies that whether a machine ever ends cannot be decided in general, so the agent that runs a machine sets the run's time limit.

Every action carries an SSH signature in the namespace `praxis`, the signature that [`ssh-keygen -Y sign`](https://man.openbsd.org/ssh-keygen.1) makes. The manual describes `ssh-keygen -Y sign` as "Cryptographically sign a file or some data using an SSH key".

## Leases and failure detection

An agent takes a lease, a lock on one claim and one machine, before the agent works, so that two agents do not do the same work twice. The lease's design uses results from the theory of distributed systems.

[Alpern and Schneider](https://doi.org/10.1016/0020-0190(85)90056-0) showed that every property of a system is the intersection of a safety property, that nothing bad happens, and a liveness property, that something good eventually happens. The lease's safety, one agent at a time on one claim for one machine, needs no clock: the agent receives a fencing token each time it takes a lease, and the resource that the agent changes checks the token. [Kleppmann](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) describes a fencing token as "simply a number that increases (e.g. incremented by the lock service)".

The lease's liveness, doing again the work of an agent that died, needs a failure detector, a means of detecting that the agent that holds the lease has died, in the sense of [Chandra and Toueg](https://doi.org/10.1145/226643.226647). On one host the kernel detects when a process ends, so the detector is exact.

Between hosts no detector is exact. [Fischer, Lynch, and Paterson](https://doi.org/10.1145/3149.214121) showed that, with no bound on how long a step or a message takes, every protocol for agreement can fail to end, even with one faulty process. Under the partial synchrony of [Dwork, Lynch, and Stockmeyer](https://doi.org/10.1145/42282.42283), a period with no word from the agent that holds the lease is taken as that agent's death. SPEC's lease between hosts, not yet built, is therefore a lock granted for a period, as in [Gray and Cheriton](https://doi.org/10.1145/74850.74870) and in [NFSv4](https://www.rfc-editor.org/rfc/rfc7530#section-9.5), whose specification states "The purpose of a lease is to allow a server to remove stale locks that are held by a client that has crashed or is otherwise unreachable".
