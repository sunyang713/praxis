# A first store

A machine is a program with a key of its own. The program runs on a claim, a statement in a store, and proves the claim (exit 0) or does not (exit 1), and the machine's key signs the exit. A shell script of one line that checks sums is a complete program. In an empty directory, write the program, make a store and a key, write three claims, add the machine and trust its key, make the claims your goals and assign the machine the claims that are sums, then run the work and read the result:

```sh
cat > sum <<'EOF'
#!/usr/bin/env sh
sed -n 2p | { read -r a plus b equals c; test "$plus$equals" = '+=' || exit 1; test "$(expr "$a" + "$b")" -eq "$c"; }
EOF
chmod +x sum
praxis init
praxis key me
praxis claim --key me "2 + 2 = 4"
praxis claim --key me "2 + 2 = 5"
praxis claim --key me "The sky is green"
praxis view machine sum
praxis view trust sum
praxis view goal px-1 px-2 px-3
praxis view assign sum '(match " + ")'
praxis work
praxis query accepted
```

`praxis work` prints a line for each run, with the first eight digits of the machine's key, which differ in each store, since `praxis view machine` makes the key at random:

```text
px-1 3199e834: proved
px-2 3199e834: not proved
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
  classDef accepted fill:#d4edda,stroke:#2e7d32,color:#000
  classDef notaccepted fill:#e2e3e5,stroke:#6c757d,color:#000
```

The diagram is the store after the work, drawn from the store that the commands of this page make. Green is accepted and gray is not accepted. Each line connects a claim to the machine `sum` and is labeled with the exit that a `sign` records, proved or not proved. No line reaches px-3: the query of `sum` does not select it, so `sum` did not run on it. [The diagrams](README.md#the-diagrams) states the legend of every diagram in these pages.

## What each command did

Each `praxis` command writes actions to the store's log, changes your named view, or reads the store. `cat` and `chmod` write a file outside any store. The store is the folder `.praxis` that `praxis init` makes, and an action is one entry of the store's log, signed with a key. Your named view is a file in the store's folder, in `.praxis/views/`, that names your choices: the keys that you trust, the claims that you set aside, your goals, and your assigned machines.

| Command | Writes | Result |
|---|---|---|
| `cat > sum` and `chmod +x sum` | The file `sum`, outside any store | A machine: `cat` writes the script, and `chmod +x` makes the script executable |
| `praxis init` | The store `.praxis/` in the directory | Every later command finds this store the way git finds `.git` |
| `praxis key me` | The private key `.praxis/keys/me` | Your key, which the command prints as 64 hexadecimal digits |
| `praxis claim --key me "2 + 2 = 4"` | A `sign` action of exit 0, signed with your key | The claim px-1, the store's number for the claim |
| `praxis claim`, twice more | Two `sign` actions | px-2 and px-3 |
| `praxis view machine sum` | The named view `default`, in `.praxis/views/`, the program's bytes under `.praxis/machines/`, and the machine's private key under `.praxis/keys/` | The machine `sum`, whose key the line `machine KEY HASH` gives |
| `praxis view trust sum` | The named view `default` | You trust the key of `sum` in `default`, and no other key: the command takes the program's path in the place of the machine's key |
| `praxis view goal px-1 px-2 px-3` | The named view `default` | The three claims are your goals, the claims that you want accepted |
| `praxis view assign sum '(match " + ")'` | The named view `default` | `sum` is your assigned machine, and `praxis work` runs it on the claims that its query selects: the claims whose text contains ` + ` |
| `praxis work` | Two `sign` actions, and a lock file for each run in `.praxis/lease/` | `sum` proves px-1 and does not prove px-2, and does not run on px-3, which its query does not select |
| `praxis query accepted` | Nothing | `px-1 [accepted] 2 + 2 = 4` |

## The machine

A machine reads a claim's context on standard input: a record that contains the claim's statement and the statement's length in bytes. The context of the claim "2 + 2 = 4" is two lines:

```text
statement 9
2 + 2 = 4
```

`sum` reads the statement from the second line. It exits 0 when it proves the claim and 1 when it does not, and it does not prove a statement that is not a sum. `praxis work` records the exit code 0 in a `sign` of exit 0 and any other exit code in a `sign` of exit 1. The query of the machine's `assign` line therefore keeps `sum` to the claims of the form that it checks: run on px-3, `sum` would sign exit 1 on it. [SPEC's section on machines](../SPEC.md#machines) states the whole contract.

## The work left

`praxis work` runs each assigned machine once on each claim that your goals need, that the machine's query selects, and that you do not set aside. After the work, the key of `sum` has a `sign` on each of the two sums, so `praxis query work-left` lists nothing, and `praxis work` run again runs nothing. A claim that no machine proved needs a change that the work cannot make, such as a division into premises, or a different claim.

Writing a claim signs exit 0 on it with your key, so the three claims are also accepted in a named view that trusts your key, which `praxis view trust me` adds, since the command takes a key by the name that `praxis key` gave it. To state your own judgement of a claim that another key wrote, run `praxis sign --key me <claim> 0` where you judge the claim true, or `praxis sign --key me <claim> 1` where you judge it not proved: the command signs that exit on the claim with your key and runs no machine.

## The store in the terminal

Run `praxis tui` to open the same store in the terminal. The left pane lists the claims, each with its state, and the right pane shows the claim under the cursor in full. [The terminal interface](22-terminal-interface.md) describes every pane and key.
