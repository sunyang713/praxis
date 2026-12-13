# A what-if

A what-if shows what would be derived if a claim were accepted, in a named view of its own, while the named view that you rely on shows the store as before. A named view is a name for a set of machines and keys that you trust. SPEC says "Realizing and a what-if are the same work read in two sets of machines": you assign the what-if machine, which proves every claim it runs on, to each claim that the what-if is about, and you trust the what-if machine only in a second named view.

## A what-if on a new claim

To see what would be derived if a new claim were accepted, write the claim, assign the what-if machine to it, create the named view `what-if`, and run the machines in that named view:

```sh
praxis claim "Each node serves 8,000 requests a second"
praxis assign <the claim> $PREFIX/libexec/praxis/what-if
praxis trust --view what-if $PREFIX/libexec/praxis/what-if <each machine of your own named view>
praxis work --view what-if
praxis diff --with what-if
```

- `praxis assign` assigns the what-if machine to the claim. Your own named view does not trust the what-if machine, so your own view shows no such assignment.
- `praxis trust --view what-if` creates the named view `what-if`, which trusts your key, the machine that asks you, the what-if machine, and the machines named.
- `praxis work --view what-if` runs the what-if machine on the claim, then each machine on each claim that becomes ready once the claim is accepted.
- `praxis diff --with what-if` prints what is worse in your own view once you also trust what `what-if` trusts, such as a contradiction that the what-if would lead to.
- `praxis query --view what-if accepted` lists what is accepted in the what-if.

## A what-if on a revision

A revision counts in the view of each agent that trusts the key that signed the revision, so a what-if's revision signed with your own key would be a candidate in the named view you rely on. SPEC says "A revision or an assignment made for the what-if is signed by a key kept for the what-if and trusted only where the what-if machine is trusted, so a view without that key reads none of it." Create that key once, as an SSH key in a file of its own beside your named views in `~/.config/praxis/`, so that its private half stays out of every project folder, and name the file with `--key` on each action that you write for the what-if:

```sh
mkdir -p ~/.config/praxis
ssh-keygen -q -t ed25519 -N "" -C "praxis what-if" -f ~/.config/praxis/what-if-key
praxis claim --key ~/.config/praxis/what-if-key "The fleet has 10 nodes"
praxis revise --key ~/.config/praxis/what-if-key <the revision> --revises px-1
praxis assign --key ~/.config/praxis/what-if-key <the revision> $PREFIX/libexec/praxis/what-if
praxis trust --view what-if ~/.config/praxis/what-if-key.pub $PREFIX/libexec/praxis/what-if <each machine of your own named view>
praxis work --view what-if
praxis diff --with what-if
```

```text
Capacity is 100,000
  no longer derived
  cause: The fleet has 10 nodes
  provenance: The fleet has 100 nodes (accepted by 09049738) · px-3 (accepted by 09049738)
```

The diff is the what-if's result. Your own named view does not trust the what-if's key, so your own view shows the what-if's revision as one more claim that is not accepted, and the claim that the revision would revise stays current and accepted.

In the named view `what-if`, the assignments of the revised claim apply to the revision too, so `praxis work --view what-if` runs each of them on the revision. If your own machine is among them, it asks you at the terminal. The what-if's revision propagates to the claims that name the revised claim, under the what-if's key, as [Revisions](08-revisions.md#the-work-a-revision-starts) describes. `propagate-claim` and `propagate-revise` pass `--key` and `--view` to each command they run, so the claims and the `revise` actions they write are the what-if key's, and they read in the named view `what-if`, where the what-if key's `revise` counts:

```sh
$PREFIX/libexec/praxis/propagate-claim --key ~/.config/praxis/what-if-key --view what-if
$PREFIX/libexec/praxis/propagate-revise --key ~/.config/praxis/what-if-key --view what-if
praxis work --view what-if
```

## What stays in the log

Each `sign` that `praxis work --view what-if` writes for a machine other than the what-if machine stays in the log, on its exact claim, and counts in the view of any agent that trusts that machine and your key.
