# A first store

A machine is a program that runs on a claim, a statement in a store, and proves the claim (exit 0) or does not (exit 1). A shell script of one line that checks sums is a complete machine. In an empty directory, write the machine and three claims, trust the machine, make the claims your goals and assign the machine, then run the work and read the result:

```sh
cat > sum <<'EOF'
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 77; test "$(expr "$a" + "$b")" -eq "$c"; }
EOF
chmod +x sum
praxis claim --store . "2 + 2 = 4"
praxis claim "2 + 2 = 5"
praxis claim "The sky is green"
praxis view trust sum
praxis view goal px-1 px-2 px-3
praxis view assign sum
praxis work
praxis query accepted
```

`praxis work` prints a line for each run, with the first eight digits of the machine's hash:

```text
px-1 3199e834: proved
px-2 3199e834: not proved
px-3 3199e834: declined, exit 77: the machine does not check a claim of this form
```

```mermaid
flowchart LR
  accTitle: The first store after the work
  px1["px-1: 2 + 2 = 4"]:::accepted
  px2["px-2: 2 + 2 = 5"]:::notaccepted
  px3["px-3: The sky is green"]:::notaccepted
  sum[["sum"]]
  px1 ---|proved| sum
  px2 ---|not proved| sum
  px3 ---|declined| sum
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The diagram is the store after the work, drawn from the store that the commands of this page make. Green is accepted and gray is not accepted. Each line connects a claim to the machine `sum` and is labeled with the exit that a `sign` records: proved, not proved, or declined, the `sign` of exit 77 that `sum` gives a claim that is not a sum. [The diagrams](README.md#the-diagrams) states the legend of every diagram in these pages.

## What each command did

Each `praxis` command writes actions to the store's log, changes your named view, or reads the store. `cat` and `chmod` write a file outside any store. The store is the folder `.praxis` that the first `praxis claim` makes, and an action is one entry of the store's log, signed with your SSH key. Your named view is a file in the store's folder, in `.praxis/views/`, that names your choices: the machines and the keys that you trust, the claims that you set aside, your goals, and your assigned machines.

| Command | Writes | Result |
|---|---|---|
| `cat > sum` and `chmod +x sum` | The file `sum`, outside any store | A machine: `cat` writes the script, and `chmod +x` makes the script executable |
| `praxis claim --store . "2 + 2 = 4"` | A `claim` action | The store `.praxis/` in the directory, and the claim px-1, the store's number for the claim; every later command finds this store the way git finds `.git` |
| `praxis claim`, twice more | Two `claim` actions | px-2 and px-3 |
| `praxis view trust sum` | The named view `default`, in `.praxis/views/` | You trust `sum` and your key in `default`, and your key's id as a machine, which a `sign` of your own judgement names |
| `praxis view goal px-1 px-2 px-3` | The named view `default` | The three claims are your goals, the claims that you want accepted |
| `praxis view assign sum` | The named view `default`, and the machine's bytes under `.praxis/machines/` | `sum` is your assigned machine: the one machine that `praxis work` runs |
| `praxis work` | Three `sign` actions, and a lock file for each run in `.praxis/lease/` | `sum` proves px-1, does not prove px-2, and declines px-3 with exit 77 |
| `praxis query accepted` | Nothing | `px-1 [accepted] 2 + 2 = 4` |

## The machine

A machine reads a claim's context on standard input: a record that contains the claim's statement and the statement's length in bytes. The context of the claim "2 + 2 = 4" is two lines:

```text
statement 9
2 + 2 = 4
```

`sum` reads the statement from the second line. It exits 0 when it proves the claim, 1 when it does not, and 77 when the statement is not a sum, the code of a machine that does not check a claim of that form. `praxis work` records each of the three exits in a `sign`, so px-3 has a `sign` of exit 77 from `sum`, a decline, which accepts nothing and contests nothing. [SPEC's section on machines](../SPEC.md#machines) states the whole contract.

## The work left

`praxis work` runs each assigned machine once on each claim that your goals need and that you do not set aside. After the work, `sum` has a `sign` on each of the three claims under your key, so `praxis query work-left` lists nothing, and `praxis work` run again runs nothing. A claim that no machine proved needs a change that the work cannot make, such as a division into premises, or a different claim.

To state your own judgement of a claim, run `praxis sign px-3 0` where you judge the claim true, or `praxis sign px-3 1` where you judge it not proved: the command signs that exit on the claim with your key and runs no machine.

## The store in the terminal

Run `praxis tui` to open the same store in the terminal. The left pane lists the claims, each with its state, and the right pane shows the claim under the cursor in full. [The terminal interface](22-terminal-interface.md) describes every pane and key.
