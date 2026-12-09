# A what-if

A what-if supposes a claim and reads what follows, without the supposition entering the reading an agent relies on. SPEC says "Realizing and a what-if are the same work read in two sets of machines": the what-if machine is assigned to each supposed claim, and only a second tag trusts it.

## Supposing a new claim

The what-if machine proves the supposed claim, and `praxis work` with the second tag runs the machines on what the supposition leads to:

```sh
praxis claim "Each node serves 8,000 requests a second"
praxis assign <the claim> $PREFIX/libexec/praxis/what-if
praxis trust --tag supposed $PREFIX/libexec/praxis/what-if <each machine of your own tag>
praxis work --tag supposed
praxis diff --with supposed
```

| Command | Does |
|---|---|
| `praxis assign` | Assigns the what-if machine; your own tag does not trust it, so your own tag reads no assignment |
| `praxis trust --tag supposed` | Makes the tag `supposed`, which trusts your key, the machine that asks you, the what-if machine, and the machines named |
| `praxis work --tag supposed` | Runs the what-if machine on the supposed claim, then each machine whose claim is now ready |
| `praxis diff --with supposed` | Prints what your own tag reads worse once it also trusts what `supposed` trusts, such as a contradiction the supposition leads to |
| `praxis query --tag supposed accepted` | Lists what is accepted under the supposition |

## Supposing a revision

A revision counts by the key that signed it, so a supposed revision signed with your own key would be a candidate in the tag you rely on. SPEC says "A revision or an assignment made for the what-if is signed by a key kept for the what-if and trusted only where the what-if machine is trusted, so a reconciliation without that key reads none of it." The key is an SSH key in a file of its own, and `--key` names it on each supposed action:

```sh
ssh-keygen -t ed25519 -N "" -f supposing
praxis revise --key supposing "The fleet has 10 nodes" --revises px-1
praxis assign --key supposing <the revision> $PREFIX/libexec/praxis/what-if
praxis trust --tag supposed supposing.pub $PREFIX/libexec/praxis/what-if <each machine of your own tag>
praxis work --tag supposed
praxis diff --with supposed
```

```text
Capacity is 100,000
  no longer follows
  cause: The fleet has 10 nodes
  provenance: The fleet has 100 nodes (accepted by 09049738) · px-3 (accepted by 09049738)
```

The diff is the what-if's result. Your own tag reads the supposed claim as one more claim that is not accepted, and reads no revision: the claim it would revise stays current and accepted.

The machines assigned to the revised claim are assigned to its revision too, so `praxis work` with the tag `supposed` runs them on the supposed claim, and a machine that asks a person asks you.

## What stands afterward

Every `sign` a what-if gains from a machine other than the what-if machine stands on its exact claim, and counts in any tag that trusts that machine and your key.
