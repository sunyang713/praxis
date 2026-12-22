# Machine cases

This folder holds cases for the machines that ask a model, `entails` and `solver`, each with the answer the machine should give, so that two versions of a machine, such as a machine before and after a change to its prompt, are compared on the same claims. A model's answer can differ from run to run, so the runner runs each case several times and counts the right answers. The commit gate does not run the cases, since each run asks a model.

```mermaid
flowchart LR
  C["a case: proved/*.txt or not-proved/*.txt"]
  X["context.awk: the case's context"]
  M["each machine named in MACHINES, N times"]
  T["a table: right answers of N, per case and machine"]
  C --> X --> M --> T
```

A case is a file of statements, one a line. Each line is a premise, a line that begins with `conclusion: ` is the conclusion, and a line that begins with `#` says where the case comes from. A case with no conclusion is a NOT, which a machine proves when its premises cannot all be true. The folder gives the expected answer: a machine is right on a case in `proved/` when it exits 0, and on a case in `not-proved/` when it exits 1; any other exit gives nothing to sign and counts as no sign.

```sh
make -C machines/eval run MACHINES="target/release/entails target/release/solver" N=5
make -C machines/eval context CASE=proved/paging.txt
make -C machines/eval trace CASE=proved/paging.txt MACHINE=target/release/entails
```

The first command prints one row a case and one column a machine; `CASES` names a subset of the cases. The second prints the context, the bytes a machine reads on standard input, of one case. The third runs one machine once on one case and prints the machine's trace and exit.

| Cases | What they measure |
|---|---|
| `paging`, `every-deploy-rollback`, `weekdays-saturday`, `stages-one-pipeline`, and the other NOTs in `proved/` | Conflicts planted in the sample's documents |
| `stages` in `not-proved/` | A conflict planted in the sample's documents that its statements do not state |
| `hook-*` in `not-proved/` | A rule and its exception, which a page means together, from the git page's setup and hook sections |
| `*-gives-*` | Implications that are true, in `proved/`, and that are not, in `not-proved/` |
| `paging-among-*`, `every-deploy-among-27`, `no-conflict-among-26` | One NOT of many premises, as one NOT of a new claim and a whole store is: a planted conflict among 6 to 24 consistent statements, and the same statements with no conflict |

## Documents

The sample's documents are the inputs of a check of a whole document, which ingests the document and reads which contradictions come up. Beside each document, a `.txt` file lists the propositions that the document states, one a line, and `make -C sample ingest` writes the propositions of `deploy-policy.txt`.

| Document | Planted | Propositions | The machines' reading on 2026-12-09 |
|---|---|---|---|
| `sample/deploy-policy.md` | A conflict of two | Deploys run only on weekdays; the payments service was deployed on a Saturday | Proved by `entails` and `solver` |
| `sample/deploy-policy.md` | A conflict of three, with no conflict of two | Every deploy needs two approvals; a rollback is a deploy; a rollback needs no approval | Found by the search |
| `sample/deploy-policy.md` and `sample/on-call-handbook.md` | A conflict across documents | Paged within five minutes; never paged sooner than ten minutes | Proved by both machines since `12a9ec1` |
| `sample/deploy-policy.md` and `sample/on-call-handbook.md` | A conflict that the statements do not state | Three stages; four stages | Not proved, since no statement says that the release train and the deploys are one pipeline |
| `sample/on-call-handbook.md` | A proposition with no conflict | Each on-call shift lasts one week | Proved in no NOT |
| `sample/deploy-policy-2.md`, a revision of `sample/deploy-policy.md` | Propositions that the later version drops | The Saturday deploy, its reason, and the page within five minutes | No longer follow; the page within twelve minutes and "never sooner than ten" do not conflict |
