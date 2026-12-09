# The fleet sample

The targets of [`sample/Makefile`](../sample/Makefile) write a fleet's claims into an empty store and then change the fleet's size, and `praxis diff` shows what the change broke. A store is a folder `.praxis` that holds claims and a log of the actions written to the store, and a claim is a statement in a store. [A change in the fleet](11-change.md) follows the same change in SPEC's words, with a calculator in place of the model that the sample asks.

## The store

The `store` target writes nine claims, which the store numbers px-1 to px-9 in the order that the store takes them in:

| Claim | Statement, or premises and conclusion |
|---|---|
| px-1 | The fleet has 100 nodes |
| px-2 | Each node of the fleet has a capacity of 1,000 requests a second |
| px-3 | The fleet's capacity is the sum of the capacities of its nodes |
| px-4 | The fleet's capacity is 100,000 requests a second |
| px-5 | px-1, px-2, and px-3 give px-4 |
| px-6 | The fleet's peak load is 60,000 requests a second |
| px-7 | A fleet serves any load that does not exceed its capacity |
| px-8 | The fleet serves its peak load |
| px-9 | px-4, px-6, and px-7 give px-8 |

The target then assigns two machines, programs that run on a claim and prove the claim or do not, and makes a tag, a named set of the machines and the keys you trust, that trusts both machines:

| Machine | Assigned to | Does |
|---|---|---|
| The what-if machine | px-1, px-2, px-3, px-6, and px-7 | Reads nothing and proves every claim it runs on |
| `entails` | px-5 and px-9 | Asks a model whether a claim's premises give its conclusion, and proves the claim when the model says yes |

No machine is assigned to px-4 or px-8, so each of the two is accepted only when it follows, as the conclusion of an accepted claim whose premises are all accepted: px-4 from px-5, and px-8 from px-9.

The what-if machine proves every claim it runs on, so the tag accepts px-1, px-2, px-3, px-6, and px-7 without any check of a fleet. `entails` asks the model through Claude Code's `claude` command, which `entails` finds on `PATH`.

## The run

```sh
make -C sample store STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis query --store /tmp/fleet --tag fleet accepted
make -C sample change STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis diff --store /tmp/fleet --tag fleet <revise action>
```

| Step | Does |
|---|---|
| `make store` | Writes the nine claims, the seven assignments, and the tag |
| The first `praxis work` | Runs both machines. When `entails` proves px-5 and px-9, the query reads all nine claims as accepted |
| `make change` | Writes "The fleet has 10 nodes" as px-10, a revision of px-1, and builds px-5 again with px-10 in the place of px-1 |
| The second `praxis work` | Runs the what-if machine on px-10, and `entails` on the claim built again, which `entails` does not prove |
| `praxis diff` | Lists px-4 and px-8 as no longer following, and names the revision as the cause |

For `<revise action>`, give the id of the `revise` action that wrote px-10. The history of px-10 in `praxis tui --store /tmp/fleet` shows the id.

`entails` asks a model about px-5 and px-9, and a model can answer one claim differently on two runs. Where the model answers otherwise, the readings differ from those in the table.
