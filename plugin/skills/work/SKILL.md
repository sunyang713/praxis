---
name: work
description: Set up Praxis for a first session and run the machines on the claims assigned to them, so that claims are proved or not proved. Use at the start of a session that uses Praxis, after writing claims and assignments, when the person asks to check or prove what the store holds, or when a reply names a `praxis trust` command.
---

# The loop of work

An assignment asks that a machine run on a claim. Writing a claim and its assignment proves nothing: the machine runs only when an agent runs it, and `praxis work` is how. Each run's exit is signed with the person's key, exit 0 when the machine proved the claim and exit 1 when it did not, and a tag counts the sign when it trusts both the machine and the key.

## The first session

Each command below runs in a shell. The machines an install holds are files in the folder `libexec/praxis/` beside the `bin/` folder of the file that `realpath "$(command -v praxis)"` prints; below, `<entails>`, `<solver>`, `<oracle>`, and `<what-if>` are the paths of the files of those names there.

1. Check the key. Run `praxis query accepted`. Where it answers that `~/.ssh` holds no key, Praxis has no key to sign with: tell the person to run `ssh-keygen -t ed25519` in a terminal of their own, or `! ssh-keygen -t ed25519` in Claude Code, and stop until they have. Make no key in `~/.ssh` for the person.
2. Trust the starter machines in the person's own tag, `default`, and in the tag `what-if`:
   ```sh
   praxis trust <entails> <solver> <oracle>
   praxis trust --tag what-if <what-if> <entails> <solver> <oracle>
   ```
   Each prints the tag's machines and keys. A new tag starts with the person's key and the person's own machine, so the person's machine is the one machine of the output that is not a file above.
3. Run the work: `praxis work`, then `praxis work --tag what-if`.

| Machine | Proves |
|---|---|
| `entails` | a claim with premises, or a NOT, by asking a model about the statements alone |
| `solver` | the same claims, by translating the statements into logic for the solver `z3` |
| `oracle` | a claim with no premises, by asking a model whether it holds |
| `git-entails` | a claim with premises one of which is a commit, by reading that commit's files |
| `what-if` | every claim it runs on; only the tag `what-if` trusts it |

The tag `what-if` is for suppositions, and the person's own tag never trusts the what-if machine. A later install may hold machines with other bytes, which run on nothing until they are trusted and written as a revision of the earlier ones: `praxis revise --machine <file> --revises <the earlier machine's hash>`.

## Running

Run the work after each batch of writes in a session, so that what the session wrote is proved or not proved before the session reads it.

```sh
praxis work                      # the person's own tag
praxis work --tag what-if        # under the supposition
praxis work '(match "deploy")'   # only the claims a query selects
```

`praxis work` runs each trusted machine on each current claim assigned to it that has no sign from it and has every premise accepted. It prints one line per run, proved, not proved, or no sign, with the machine's trace, and it reads the store again after each run, so a claim that a run makes ready is run in the same pass. A claim whose premises are not all accepted waits; it runs once they are.

## The claims that wait for the person

The person's own machine asks the person, at the terminal `praxis work` runs in. A session has no terminal, so its run of that machine prints no sign. List the claims that wait for the person, with the person's machine's hash from step 2:

```sh
praxis query '(image (converse (minus assignment (union accept reject))) "<the person's machine>")'
```

Tell the person to run `praxis work` in a terminal of their own and answer each with `y` or `n`.

## After the work

Read what changed with `praxis diff <the store's last action before the work>`, or with the skill `read`. Report the claims proved, the claims not proved with their traces, and the claims that wait for the person. The work still to do is the current claims that no machine has proved or failed to prove: `praxis query '(minus (minus current accepted) (image (converse reject) (image reject *)))'`.
