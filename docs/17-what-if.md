# A what-if

A what-if shows what would be derived if a claim were accepted, or what would be lost if a claim were set aside, in a named view of its own, while the named view that you rely on reads the store as before. A named view is a file that names your choices: the machines and the keys that you trust, the claims that you set aside, your goals, and your assigned machines. The what-if key is an SSH key that you keep for a what-if, `~/.praxis/what-if-key`. You sign exit 0 on the claim with it, by `praxis sign --key ~/.praxis/what-if-key <claim> 0`, and trust it only in a second named view, `what-if`, so its `sign` counts there and nowhere else.

## A what-if on a new claim

To see what would be derived if a new claim were accepted, make the what-if key once, write the claim, sign exit 0 on it with the what-if key, create the named view `what-if`, make the claims to read there its goals, and run the work in that named view:

```sh
mkdir -p ~/.praxis && ssh-keygen -q -t ed25519 -N '' -C 'praxis what-if' -f ~/.praxis/what-if-key
praxis claim "Each node serves 8,000 requests a second"
praxis sign --key ~/.praxis/what-if-key <the claim> 0
praxis query --key ~/.praxis/what-if-key --view what-if-key '(image accept "<the claim>")'
praxis view trust --view what-if ~/.praxis/what-if-key.pub <the what-if key's id> <each machine of your own named view>
praxis view assign --view what-if <each assigned machine of your own named view>
praxis view goal --view what-if <each claim to read under the what-if>
praxis work --view what-if
praxis diff --with what-if
```

- `ssh-keygen` makes the what-if key in `~/.praxis/`, the folder of Praxis's own files in your home. Run it once: every later what-if signs with the same key.
- `praxis sign --key ~/.praxis/what-if-key <the claim> 0` signs exit 0 on the claim with the what-if key. A `sign` names a machine, and this `sign` names the what-if key's id in the machine's place. Your own named view trusts neither the what-if key nor that id, so the `sign` does not count there.
- `praxis query --key ~/.praxis/what-if-key --view what-if-key` prints the word `machine` and the 64 digits of the what-if key's id. The named view `what-if-key` has no file, and a named view with no file trusts the key that the command names and that key's id.
- `praxis view trust --view what-if` creates the named view `what-if`, which trusts your key and your key's id, the what-if key by its public file, the what-if key's id, and the machines named.
- `praxis view assign --view what-if` assigns to `what-if` the machines that `praxis work --view what-if` runs, each named by its file or its hash. A named view that assigns no machine has no work left.
- `praxis view goal --view what-if` makes goals of the claims whose acceptance you want to read, such as the claims with premises that name the claim.
- `praxis work --view what-if` runs the assigned machines of `what-if` on the claims that its goals need.
- `praxis diff --with what-if` prints what is worse once your own named view also has the trust and the claims set aside of `what-if`, such as a contradiction that the what-if would lead to.
- `praxis query --view what-if accepted` lists what is accepted in the what-if.

## A what-if on a correction

A correction is a new claim and the setting aside of the old one, as [Corrections](08-revisions.md) describes. To read what a correction would cost, make it in the named view `what-if`: write the new claim, write again each claim with premises that named the old claim with the new claim in its place, sign exit 0 on the new claim with the what-if key, and set the old claim aside in `what-if` alone, with the named view `what-if` made as the section above makes it. In [the fleet sample](24-fleet.md), "The fleet has 10 nodes" corrects px-1, "The fleet has 100 nodes":

```sh
praxis claim "The fleet has 10 nodes"
praxis claim --premise <the new claim> --premise px-2 --premise px-3 --conclusion px-4
praxis sign --key ~/.praxis/what-if-key <the new claim> 0
praxis view aside --view what-if px-1
praxis view goal --view what-if px-4
praxis work --view what-if
praxis diff --with what-if
```

`praxis view aside --view what-if` changes the named view `what-if` and writes nothing to the store, so your own named view still reads px-1 as accepted. `praxis diff --with what-if` prints each claim that is no longer accepted with px-1 set aside, with px-1 as its cause and with its provenance, and each claim newly in a contradiction. To make the correction in your own named view, run `praxis view aside px-1`.

## What stays in the log

Each `sign` that `praxis work --view what-if` writes stays in the log, on its exact claim, and counts in the view of any agent that trusts its machine and your key. The what-if key's own `sign` counts only in a named view that trusts the what-if key and that key's id. The skill `praxis-what-if` takes the same steps for a model's session, and asks you before it sets a claim aside in `what-if`.
