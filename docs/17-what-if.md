# A what-if

A what-if shows what would be derived if a claim were accepted, or what would be lost if a claim were set aside, in a named view of its own, while the named view that you rely on reads the store as before. A named view is a file that names your choices: the machines and the keys that you trust, the claims that you set aside, your goals, and your assigned machines. The what-if machine, `$PREFIX/libexec/praxis/what-if`, reads nothing and proves every claim it runs on. You run it on the claim with `praxis work <claim> -- <what-if>`, and trust it only in a second named view, `what-if`, so its `sign` counts there and nowhere else.

## A what-if on a new claim

To see what would be derived if a new claim were accepted, write the claim, run the what-if machine on it, create the named view `what-if`, make the claims to read there its goals, and run the work in that named view:

```sh
praxis claim "Each node serves 8,000 requests a second"
praxis work <the claim> -- $PREFIX/libexec/praxis/what-if
praxis view trust --view what-if $PREFIX/libexec/praxis/what-if <each machine of your own named view>
praxis view assign --view what-if <each assigned machine of your own named view>
praxis view goal --view what-if <each claim to read under the what-if>
praxis work --view what-if
praxis diff --with what-if
```

- `praxis work <the claim> -- <what-if>` runs the what-if machine on the claim and signs its exit 0 with your key. Your own named view does not trust the what-if machine, so the `sign` does not count there.
- `praxis view trust --view what-if` creates the named view `what-if`, which trusts your key, your own machine, the what-if machine, and the machines named.
- `praxis view assign --view what-if` assigns to `what-if` the machines that `praxis work --view what-if` runs, each named by its file or its hash. A named view that assigns no machine has no work left.
- `praxis view goal --view what-if` makes goals of the claims whose acceptance you want to read, such as the claims with premises that name the claim.
- `praxis work --view what-if` runs the assigned machines of `what-if` on the claims that its goals need. Assign the what-if machine to no named view, so that it runs only on the claims that you name.
- `praxis diff --with what-if` prints what is worse once your own named view also has the trust and the claims set aside of `what-if`, such as a contradiction that the what-if would lead to.
- `praxis query --view what-if accepted` lists what is accepted in the what-if.

## A what-if on a correction

A correction is a new claim and the setting aside of the old one, as [Corrections](08-revisions.md) describes. To read what a correction would cost, make it in the named view `what-if`: write the new claim, write again each claim with premises that named the old claim with the new claim in its place, run the what-if machine on the new claim, and set the old claim aside in `what-if` alone, with the named view `what-if` made as the section above makes it. In [the fleet sample](24-fleet.md), "The fleet has 10 nodes" corrects px-1, "The fleet has 100 nodes":

```sh
praxis claim "The fleet has 10 nodes"
praxis claim --premise <the new claim> --premise px-2 --premise px-3 --conclusion px-4
praxis work <the new claim> -- $PREFIX/libexec/praxis/what-if
praxis view aside --view what-if px-1
praxis view goal --view what-if px-4
praxis work --view what-if
praxis diff --with what-if
```

`praxis view aside --view what-if` changes the named view `what-if` and writes nothing to the store, so your own named view still reads px-1 as accepted. `praxis diff --with what-if` prints each claim that is no longer accepted with px-1 set aside, with px-1 as its cause and with its provenance, and each claim newly in a contradiction. To make the correction in your own named view, run `praxis view aside px-1`.

## What stays in the log

Each `sign` that `praxis work --view what-if` writes for a machine other than the what-if machine stays in the log, on its exact claim, and counts in the view of any agent that trusts that machine and your key. The what-if machine's own `sign` counts only in a named view that trusts the what-if machine. The skill `praxis-what-if` takes the same steps for a model's session, and asks you before it sets a claim aside in `what-if`.
