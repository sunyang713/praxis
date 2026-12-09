# A first store

A shell script of one line that checks sums is a complete machine. Run in an empty directory, a session writes the machine, three claims, and an assignment of each claim to the machine, then does the work and reads the result:

```sh
cat > sum <<'EOF'
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 2; test "$(expr "$a" + "$b")" -eq "$c"; }
EOF
chmod +x sum
praxis claim --store . "2 + 2 = 4"
praxis claim "2 + 2 = 5"
praxis claim "The sky is green"
praxis assign px-1 sum
praxis assign px-2 sum
praxis assign px-3 sum
praxis trust sum
praxis work
praxis query accepted
```

`praxis work` prints a line for each assignment it worked, with the first eight digits of the machine's hash:

```text
px-1 7778955c: proved
px-2 7778955c: not proved
px-3 7778955c: no sign, exit 2
```

## What each command did

Each command writes actions to the log, changes the agent's tag, or reads:

| Command | Writes | Result |
|---|---|---|
| `cat > sum` and `chmod +x sum` | The file `sum`, outside any store | A machine: `cat` writes the script, and `chmod +x` lets the system run it |
| `praxis claim --store . "2 + 2 = 4"` | A `claim` action | `.praxis/` in the directory, and the claim px-1; every later command finds this store the way git finds `.git` |
| `praxis claim`, twice more | Two `claim` actions | px-2 and px-3 |
| `praxis assign`, three times | Three `assign` actions | `sum` is to run on each claim |
| `praxis trust sum` | The tag `default`, outside the store | The tag trusts `sum` and the key in `~/.ssh` |
| `praxis work` | Two `sign` actions | `sum` proves px-1, does not prove px-2, and exits 2 on px-3, so nothing is signed for px-3 |
| `praxis query accepted` | Nothing | `px-1 [accepted] 2 + 2 = 4` |

## The machine

The machine reads the statement from the second line of its context. The context of the claim "2 + 2 = 4" is two lines:

```text
statement 9
2 + 2 = 4
```

The machine exits 0 when it proves the claim, 1 when it does not, and 2 for a statement that is no sum, which leaves the assignment of px-3 unsigned. [SPEC's section on machines](../SPEC.md#a-machine) states the whole contract.

## The store in the terminal

`praxis tui` opens the same store in the terminal. The left pane lists the claims with how each reads, and the right pane shows the claim under the cursor in full. The screen below is cut to twelve of its lines and narrowed to fit:

```text
 Tab claims machines  r derivation conclusion premise assignment  o of  v flat outline …
 under each, its derivation              │
 px-1 2 + 2 = 4                  accepted│  px-1 2 + 2 = 4                       accepted
 px-2 2 + 2 = 5                          │  2 + 2 = 4
 px-3 The sky is green      ready        │
                                         │  assignment     7778955c  3 clai… bytes trusted accept
                                         │  sign           key df50f73c 7778955c  3 c… proved     counts
                                         │  history        2a8a01c0 claim    px-1 2 + 2 = 4
                                         │                 8086f465 assign   px-1 to 7778955c
                                         │                 7f9d80bd sign     px-1 7778955c proved
 current                                 │
 , . tag default  [ ] live 3a17da2a                                     1 of 3 · ? keys
```

px-1 reads accepted. px-2 has no word beside it: `sum` did not prove it, and the list has no word for a claim that is only not accepted. px-3 reads ready, since its assignment has no `sign` and `praxis work` would run it. The history lines are the actions that name the claim, each by the first digits of its id; the ids of your actions and of your key differ from these, since your key signs them.

The line above the last names the query, here `current`, and the last line names the tag and the action the store is read at. Ten keys are enough to start:

| Key | Does |
|---|---|
| `j`, `k` | Moves the cursor down and up |
| `Enter` | Goes in: the list becomes the claim and what it reaches, and `Esc` comes back out |
| `Tab` | Crosses to the machines, and back to the claims |
| `n` | Narrows the list to a named set, such as `unsigned` or `accepted` |
| `C` | Writes a new claim |
| `M` | Assigns a machine to the claim |
| `A` | Has you answer the claim yourself |
| `W` | Runs `praxis work` on the claims on screen |
| `?` | Lists every key |
| `q` | Quits |

On the machines' side, each line is a machine by the first digits of its hash, with its claims and its `sign` actions. `yours` marks your own machine, `bytes` a machine whose bytes the store holds, and `trusted` a machine the tag trusts.
