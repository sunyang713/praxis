# The fleet sample

[`sample/Makefile`](../sample/Makefile) writes a fleet into an empty store, changes the fleet's size, and lets the diff show what the change broke. [A change in the fleet](11-change.md) walks through the same change in SPEC's words, with a calculator in place of the sample's model.

## The store

The `store` target writes nine claims, and the store numbers them in the order it takes them:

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

The target assigns two machines and makes a tag that trusts both:

| Machine | Assigned to | Does |
|---|---|---|
| The what-if machine | px-1, px-2, px-3, px-6, and px-7 | Reads nothing and proves |
| `follows` | px-5 and px-9 | Asks a model whether a claim's premises give its conclusion, and proves the claim when the model says yes |

No machine is assigned to px-4 or px-8. Each is accepted only when it follows.

The what-if machine proves everything, so the claims the tag reads as accepted are supposed rather than known. `follows` needs Claude Code's `claude` on `PATH`.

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
| The first `praxis work` | Runs both machines, after which the query reads all nine claims as accepted when `follows` proves px-5 and px-9 |
| `make change` | Revises px-1 to "The fleet has 10 nodes", which builds px-5 again with the revision |
| The second `praxis work` | Runs `follows` on the claim built again, and `follows` does not prove it |
| `praxis diff` | Lists px-4 and px-8 as no longer following, and names the revision as the cause |

The `<revise action>` argument is the id of that revision's `revise` action, which the history of px-10 shows in `praxis tui --store /tmp/fleet`.

`follows` asks a model about px-5 and px-9, so its exits are not fixed: where the model gives another answer, the readings above differ.
