# Prior art

Each part of Praxis's design takes a result from logic, from provenance, or from the theory of distributed systems, and [SPEC](../SPEC.md) cites each result where the design uses it.

| Part of the design | Takes from |
|---|---|
| The graph of claims | The rules of logic programming |
| A reading that needs no coordination | Monotonic logic |
| A change to a claim as a new claim | Content addressing and provenance |
| A machine's exit code | `test` |
| The lease | The theory of failure detectors |

## Logic programming and truth maintenance

A claim with premises has the shape of a Horn clause, the rule of Prolog and Datalog. The premises of one claim are an AND, the claims with one conclusion are an OR, and a claim with premises and no conclusion is a constraint, as `:- a, b.` is in Datalog, which Praxis calls a NOT.

Praxis departs from Prolog in what a rule needs before it counts: a claim with premises gives its conclusion only once a machine proves it, since a claim with premises can be untrue, and one that needed no machine's proof would let any agent make any conclusion follow.

Truth maintenance systems keep the same structure. [Doyle's truth maintenance system](https://dspace.mit.edu/handle/1721.1/5733) serves reasoning programs that must "revise their beliefs when discoveries contradict these assumptions", and it does so "by recording and maintaining the reasons for program beliefs". [Lecture notes on the field](https://cis.temple.edu/~giorgio/cis587/readings/tms.html) say "A justification node has inputs from sentence nodes, its premises or justifiers, and has output to a sentence node, its conclusion or justificand." A claim with premises stands where that field says "justification", and the beliefs at the base are accepts.

## Monotonic logic

A reading of a store needs no coordination among the agents that write to the store. `accepted` is built of AND and OR alone, and adding an accept never removes one, so no reading depends on the order in which machines ran or in which actions arrived.

The CALM theorem, in [Hellerstein and Alvaro's statement](https://arxiv.org/abs/1901.01930), gives the general form: "the programs that have consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic". The order of the `sign` actions changes when a reading arrives and what work is spent, and never what the reading is.

## Content addressing and provenance

A claim is named by its content, so a change to a claim is a new claim. Every entry, a claim or an action, takes the form of a git object, whose header [Pro Git](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) describes as the object's type, "a space followed by the size in bytes of the content", and "a final null byte"; an entry's id is the SHA-256 of that form.

A `revise` action names a revision and each claim it revises, after `wasRevisionOf` in [W3C's PROV data model](https://www.w3.org/TR/prov-dm/#concept-revision), where "A revision is a derivation for which the resulting entity is a revised version of some original." The earlier claim keeps its `sign` actions, so an accept of a claim about commit A stays true of commit A.

## Exit codes, signatures, and termination

A machine's contract and an action's signature come from existing standards.

A machine's exit codes are those of `test`, for which [POSIX](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/test.html) states "The following exit values shall be returned": 0, "expression evaluated to true"; 1, "expression evaluated to false or expression was missing"; and more than 1, "An error occurred". Praxis reads more than 1 as nothing to sign.

Whether a machine ever ends cannot be decided in general, a consequence of [Turing's "On Computable Numbers"](https://doi.org/10.1112/plms/s2-42.1.230), so the agent that runs a machine sets its time limit.

Every action carries an SSH signature in the namespace `praxis`, made as [`ssh-keygen -Y sign`](https://man.openbsd.org/ssh-keygen.1) makes one, which the manual describes as "Cryptographically sign a file or some data using an SSH key".

## Leases and failure detection

An agent takes a lease on a claim and a machine before it works, so that two agents do not do the same work twice, and the lease's design follows the theory of distributed systems.

[Alpern and Schneider](https://doi.org/10.1016/0020-0190(85)90056-0) showed that every property of a system is the intersection of a safety property, that nothing bad happens, and a liveness property, that something good eventually happens. The lease's safety, one agent at a time on one claim for one machine, needs no clock: each taking of a lease carries a fencing token, which [Kleppmann](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) describes as "simply a number that increases (e.g. incremented by the lock service)", and the resource the agent changes checks the token.

The lease's liveness, doing again the work of an agent that died, needs a failure detector, in the sense of [Chandra and Toueg](https://doi.org/10.1145/226643.226647). On one host the kernel sees a process end, so the detector is exact.

Between hosts no detector is exact: with no bound on how long a step or a message takes, [Fischer, Lynch, and Paterson](https://doi.org/10.1145/3149.214121) showed that every protocol for agreement can fail to end, even with one faulty process. Under the partial synchrony of [Dwork, Lynch, and Stockmeyer](https://doi.org/10.1145/42282.42283), a period with no word from the agent that holds the lease stands for that agent's death. So SPEC's lease between hosts, which is not yet built, is a lock granted for a period, as in [Gray and Cheriton](https://doi.org/10.1145/74850.74870) and in [NFSv4](https://www.rfc-editor.org/rfc/rfc7530#section-9.5): "The purpose of a lease is to allow a server to remove stale locks that are held by a client that has crashed or is otherwise unreachable".
