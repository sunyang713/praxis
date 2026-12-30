# A what-if

A what-if shows what would be derived if a claim were accepted, or what would be lost if a claim were set aside, in a named view of its own, while the named view that you rely on reads the store as before. A named view is a file that names your choices: the keys that you trust, the claims that you set aside, your goals, and your assigned machines. The what-if key is a key that you keep for a what-if, the private key named `what-if` in the store's folder, which `praxis key what-if` makes. You sign exit 0 on the claim with it, by `praxis sign --key what-if <claim> 0`, and trust it only in a second named view, `what-if`, so its `sign` counts there and nowhere else.

## A what-if on a new claim

To see what would be derived if a new claim were accepted, make the what-if key once, write the claim with the what-if key, which signs exit 0 on it, create the named view `what-if`, make the claims to read there its goals, and run the work in that named view:

```sh
praxis key what-if
praxis claim --key what-if "Each node serves 8,000 requests a second"
praxis view trust --view what-if what-if <each key that your own named view trusts>
praxis view machine --view what-if <the program of a machine of your own named view>
praxis view assign --view what-if <the key of an assigned machine of your own named view> '<the machine's query there>'
praxis view goal --view what-if <each claim to read under the what-if>
praxis work --view what-if
praxis diff --with what-if
```

- `praxis key what-if` makes the what-if key in the store's folder, the file `.praxis/keys/what-if`, and prints the key. Run it once for the store: every later what-if signs with the same key.
- `praxis claim --key what-if` writes the claim by signing exit 0 on it with the what-if key. For a claim that is already in the store, `praxis sign --key what-if <the claim> 0` signs the same exit. Your own named view does not trust the what-if key, so the `sign` does not count there.
- `praxis view trust --view what-if` creates the named view `what-if`, which trusts the what-if key, named after `--view what-if` by the name `what-if` of its private key, and the keys named. A new named view trusts no key, so name each key of a `trust` line of your own named view, your key and your machines' keys among them.
- `praxis view machine --view what-if` adds a machine to `what-if` by its program's file; run it once for each machine of your own named view. The store's folder has one private key for each program's hash, so a machine has in `what-if` the key that it has in your own named view.
- `praxis view assign --view what-if` assigns to `what-if` a machine that `praxis work --view what-if` runs, named by its key, with the query that selects the machine's claims; run it once for each assigned machine of your own named view, with the query of the machine's `assign` line there. A named view that assigns no machine has no work left.
- `praxis view goal --view what-if` makes goals of the claims whose acceptance you want to read, such as the claims with premises that name the claim.
- `praxis work --view what-if` runs the assigned machines of `what-if` on the claims that its goals need.
- `praxis diff --with what-if` prints what is worse once your own named view also has the trust and the claims set aside of `what-if`, such as a contradiction that the what-if would lead to.
- `praxis query --view what-if accepted` lists what is accepted in the what-if.

## A what-if on a correction

A correction is a new claim and the setting aside of the old one, as [Corrections](08-revisions.md) describes. To read what a correction would cost, make it in the named view `what-if`: write the new claim with the what-if key, which signs exit 0 on it, write again each claim with premises that named the old claim with the new claim in its place, with your key, `me`, and set the old claim aside in `what-if` alone, with the named view `what-if` made as the section above makes it. Your key signs exit 0 on the claim with premises, so that claim is accepted in your own named view and in `what-if`, which trusts your key, before any machine runs. A machine that does not prove the claim leaves it contested, and still accepted, in each view that trusts your key and the machine's key. In [the fleet sample](24-fleet.md), "The fleet has 10 nodes" corrects px-1, "The fleet has 100 nodes":

```sh
praxis claim --key what-if "The fleet has 10 nodes"
praxis claim --key me --premise <the new claim> --premise px-2 --premise px-3 --conclusion px-4
praxis view aside --view what-if px-1
praxis view goal --view what-if px-4
praxis work --view what-if
praxis diff --with what-if
```

`praxis view aside --view what-if` changes the named view `what-if` and writes nothing to the store, so your own named view still reads px-1 as accepted. `praxis diff --with what-if` prints each claim that is no longer accepted with px-1 set aside, with px-1 as its cause and with its provenance, and each claim newly in a contradiction. To make the correction in your own named view, run `praxis view aside px-1`.

## What stays in the log

Each `sign` that `praxis work --view what-if` writes stays in the log, on its exact claim, and counts in the view of any agent that trusts the key of the machine that ran. The what-if key's own `sign` counts only in a named view that trusts the what-if key. The skill `praxis-what-if` takes the same steps for a model's session, and asks you before it sets a claim aside in `what-if`.
