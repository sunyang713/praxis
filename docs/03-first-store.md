# A first store

A machine is a program that runs on a claim, a statement in a store, and proves the claim (exit 0) or does not (exit 1). A shell script of one line that checks sums is a complete machine. In an empty directory, write the machine, three claims, and an assignment of each claim to the machine, then run the work and read the result:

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

`praxis work` prints a line for each run, with the first eight digits of the machine's hash:

```text
px-1 7778955c: proved
px-2 7778955c: not proved
px-3 7778955c: no sign, exit 2
```

```mermaid
flowchart LR
  accTitle: The first store after the work
  px1["px-1: 2 + 2 = 4"]:::accepted
  px2["px-2: 2 + 2 = 5"]:::notaccepted
  px3["px-3: The sky is green<br/>unsigned"]:::notaccepted
  sum[["sum"]]
  px1 ---|proved| sum
  px2 ---|not proved| sum
  px3 ---|unsigned| sum
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The diagram is the store after the work, drawn by a test from the store that the commands of this page make, so the diagram changes only when the store does. Green is accepted and gray is not accepted. Each line joins a claim to the machine `sum` and names what the run gave: proved, not proved, or unsigned, which is an assignment with no `sign`, since `sum` exited 2 on px-3. [The diagrams](README.md#the-diagrams) gives the legend of every diagram in these pages.

## What each command did

Each `praxis` command writes actions to the store's log, changes your tag, or reads the store. `cat` and `chmod` write a file outside any store. The store is the folder `.praxis` that the first `praxis claim` makes, and an action is one entry of the store's log, signed by your SSH key. Your tag is the named set of the machines and the keys that you trust, kept outside the store.

| Command | Writes | Result |
|---|---|---|
| `cat > sum` and `chmod +x sum` | The file `sum`, outside any store | A machine: `cat` writes the script, and `chmod +x` makes the script executable |
| `praxis claim --store . "2 + 2 = 4"` | A `claim` action | The store `.praxis/` in the directory, and the claim px-1, the store's number for the claim; every later command finds this store the way git finds `.git` |
| `praxis claim`, twice more | Two `claim` actions | px-2 and px-3 |
| `praxis assign`, three times | Three `assign` actions | `sum` is to run on each claim |
| `praxis trust sum` | The tag `default`, outside the store | The tag trusts `sum`, your key, and your own machine, the machine that asks you |
| `praxis work` | Two `sign` actions | `sum` proves px-1, does not prove px-2, and exits 2 on px-3, so nothing is signed for px-3 |
| `praxis query accepted` | Nothing | `px-1 [accepted] 2 + 2 = 4` |

## The machine

A machine reads a claim's context on standard input: a record that holds the claim's statement and the statement's length in bytes. The context of the claim "2 + 2 = 4" is two lines:

```text
statement 9
2 + 2 = 4
```

`sum` reads the statement from the second line. It exits 0 when it proves the claim, 1 when it does not, and 2 when the statement is no sum. An exit other than 0 or 1 gives nothing to sign, so px-3 has no `sign` from `sum`, and the assignment of px-3 stays unsigned. [SPEC's section on machines](../SPEC.md#a-machine) states the whole contract.

## The store in the terminal

Run `praxis tui` to open the same store in the terminal. The left pane lists the claims with how each reads, and the right pane shows the claim under the cursor in full. After `praxis work`, the screen shows the three claims, here cut to twelve of the screen's lines and narrowed to fit:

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

px-1 reads accepted: `sum` proved it, and your tag trusts both `sum` and the key that signed the exit. px-2 has no word beside it, because `sum` did not prove it and the list gives no word to a claim that is only not accepted. px-3 reads ready, the word for a claim whose assignment has no `sign` and whose premises are all accepted, so the next `praxis work` runs `sum` on px-3 again. The history lines are the actions that name the claim, each by the first digits of the action's id. Your own store shows other ids, because an action's id is the hash of the action's lines, which hold the id of the key that signs the action, and your key differs from the key that made this screen.

The line above the last names the query, here `current`, and the last line names the tag and the action at which the store is read. Ten keys serve a first use of the terminal interface, and `?` lists every key:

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

On the machines' side, each line is a machine by the first digits of its hash, with its claims and its `sign` actions. `yours` marks your own machine; `bytes` marks a machine whose bytes the store holds; and `trusted` marks a machine that the tag trusts.
