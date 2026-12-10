# A what-if

A what-if is a reading of what would follow if a claim were accepted, in a tag of its own, while the tag that you rely on reads the store as before. A tag is a named set of the machines and the keys you trust. SPEC says "Realizing and a what-if are the same work read in two sets of machines": you assign the what-if machine, which proves every claim it runs on, to each claim that the what-if is about, and only a second tag trusts the what-if machine.

## A what-if on a new claim

To read what a new claim would lead to, write the claim, assign the what-if machine to it, make the tag `what-if`, and run the machines in that tag:

```sh
praxis claim "Each node serves 8,000 requests a second"
praxis assign <the claim> $PREFIX/libexec/praxis/what-if
praxis trust --tag what-if $PREFIX/libexec/praxis/what-if <each machine of your own tag>
praxis work --tag what-if
praxis diff --with what-if
```

- `praxis assign` assigns the what-if machine to the claim. Your own tag leaves the what-if machine out, so your own tag reads no such assignment.
- `praxis trust --tag what-if` makes the tag `what-if`, which trusts your key, the machine that asks you, the what-if machine, and the machines named.
- `praxis work --tag what-if` runs the what-if machine on the claim, then each machine on each claim that the claim's accept makes ready.
- `praxis diff --with what-if` prints what your own tag reads worse once it also trusts what `what-if` trusts, such as a contradiction that the what-if leads to.
- `praxis query --tag what-if accepted` lists what is accepted in the what-if.

## A what-if on a revision

A revision counts in each tag that trusts the key that signed the revision, so a what-if's revision signed with your own key would be a candidate in the tag you rely on. SPEC says "A revision or an assignment made for the what-if is signed by a key kept for the what-if and trusted only where the what-if machine is trusted, so a reconciliation without that key reads none of it." Make that key once, as an SSH key in a file of its own beside your tags in `~/.config/praxis/`, so that its private half stays out of every project folder, and name the file with `--key` on each action that you write for the what-if:

```sh
mkdir -p ~/.config/praxis
ssh-keygen -q -t ed25519 -N "" -C "praxis what-if" -f ~/.config/praxis/what-if-key
praxis revise --key ~/.config/praxis/what-if-key "The fleet has 10 nodes" --revises px-1
praxis assign --key ~/.config/praxis/what-if-key <the revision> $PREFIX/libexec/praxis/what-if
praxis trust --tag what-if ~/.config/praxis/what-if-key.pub $PREFIX/libexec/praxis/what-if <each machine of your own tag>
praxis work --tag what-if
praxis diff --with what-if
```

```text
Capacity is 100,000
  no longer follows
  cause: The fleet has 10 nodes
  provenance: The fleet has 100 nodes (accepted by 09049738) · px-3 (accepted by 09049738)
```

The diff is the what-if's result. Your own tag leaves the what-if's key out, so your own tag reads the what-if's revision as one more claim that is not accepted, and the claim that the revision would revise stays current and accepted.

In the tag `what-if`, the assignments of the revised claim apply to the revision too, so `praxis work --tag what-if` runs each of them on the revision. If your own machine is among them, it asks you at the terminal.

## What stays in the log

Each `sign` that `praxis work --tag what-if` writes for a machine other than the what-if machine stays in the log, on its exact claim, and counts in any tag that trusts that machine and your key.
