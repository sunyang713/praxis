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
px-1 7778955c: accepted
px-2 7778955c: rejected
px-3 7778955c: no verdict, exit 2
```

## What each command did

Each command writes actions to the log, changes the reader's tag, or reads:

| Command | Writes | Result |
|---|---|---|
| `cat > sum` and `chmod +x sum` | The file `sum`, outside any store | A machine: `cat` writes the script, and `chmod +x` lets the system run it |
| `praxis claim --store . "2 + 2 = 4"` | A `claim` action | `.praxis/` in the directory, and the claim px-1; every later command finds this store the way git finds `.git` |
| `praxis claim`, twice more | Two `claim` actions | px-2 and px-3 |
| `praxis assign`, three times | Three `assign` actions | `sum` is to judge each claim |
| `praxis trust sum` | The tag `default`, outside the store | The tag trusts `sum` and the key in `~/.ssh` |
| `praxis work` | Two `sign` actions | `sum` accepts px-1 and rejects px-2, and gives no verdict on px-3, so nothing is signed for px-3 |
| `praxis query accepted` | Nothing | `px-1 [accepted] 2 + 2 = 4` |

## The machine

The machine reads the statement from the second line of its context. The context of the claim "2 + 2 = 4" is two lines:

```text
statement 9
2 + 2 = 4
```

The machine exits 0 to accept, 1 to reject, and 2 for a statement that is no sum, which leaves the assignment of px-3 unsigned. [SPEC's section on machines](../SPEC.md#a-machine) states the whole contract.
