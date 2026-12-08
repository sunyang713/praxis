# The fleet sample

[`sample/Makefile`](../sample/Makefile) writes the fleet of [A change in the fleet](change.md) into an empty store, changes the fleet's size, and lets the diff show what the change broke.

## The store

The store holds seven statements about the fleet's nodes, capacity, and peak load, and two claims with premises. The Makefile assigns two machines and makes a tag that trusts both:

| Machine | Assigned to | Does |
|---|---|---|
| The what-if machine | The seven statements | Reads nothing and accepts |
| `follows` | The two claims with premises | Asks a model whether a claim's premises give its conclusion |

The what-if machine accepts everything, so the claims the tag reads as accepted are supposed rather than known.

## The run

```sh
make -C sample store STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis query --store /tmp/fleet --tag fleet accepted
make -C sample change STORE=/tmp/fleet TAG=fleet
praxis work --store /tmp/fleet --tag fleet
praxis diff --store /tmp/fleet --tag fleet <revise action>
```

The `change` target revises "The fleet has 100 nodes" to "The fleet has 10 nodes". The revision builds the claim with premises about the fleet's capacity again, and `follows` rejects the new claim.

The diff lists "The fleet's capacity is 100,000 requests a second" and "The fleet serves its peak load" as no longer following, and it names the revision as the cause. The `<revise action>` argument is the id of that revision's `revise` action, which the history of px-10 shows in `praxis tui --store /tmp/fleet`.
