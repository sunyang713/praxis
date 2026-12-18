# Vectors

The files of this folder are claims and actions of Praxis with their exact bytes, in the encoding that SPEC.md defines in its sections "Encoding", "Actions", "Keys and signatures" and "Predecessors". A second implementation of Praxis checks its encoding against them. Each file other than this README and `key.pub` holds the bytes of one claim or one action, and the file's name is the SHA-256 of those bytes, which is the id of the claim or the action. The test `machines-tests/tests/vectors.rs` checks the files against the `praxis` command.

`key.pub` is the public half of an ed25519 key made for these files alone, and that key signs every action. The key's id, the SHA-256 of its SSH wire encoding, is `077a5d46eba4b45740f733f18844dd8ff77a21389b28c2b7dd41c0662fc0ee5a`. No repository holds the private half.

## Claims

A statement's file holds the statement's bytes, with no newline at the end. The numbers px-1 to px-8 give the order in which the store received the claims, and the tables use them in place of ids.

| Claim | File | What it is |
|---|---|---|
| px-1 | `7a75e690fa8f96b13f5c386f526abc1910d4be7edd5d03500ea0823f2d9fd403` | The statement "The fleet has 100 nodes" |
| px-2 | `9fbb92fd631770f14f874b424a1b699cb04bba0667f448a21573d41befd5e359` | The statement "Each node of the fleet has a capacity of 1,000 requests a second" |
| px-3 | `d319a15a6304c0bf4ef574d276362a27f3f0328c8358ba1f03a1acd84a9471be` | The statement "The fleet's capacity is the sum of the capacities of its nodes" |
| px-4 | `16e0bd9b2cd09a48c82fee7ae170f40e759f7d4455823e4326989459974bb63e` | The statement "The fleet's capacity is 100,000 requests a second" |
| px-5 | `db41c78b9cebfe2685c0a106326be54c91b0733f942b2e7196aac6398518ce00` | The statement "The fleet's capacity is 150,000 requests a second" |
| px-6 | `e7be7d780480f2fcc421e8ad711cf1dcf7703d592305461ad59698a4e68b3a04` | A claim with premises and a conclusion: {px-1, px-2, px-3} ⇒ px-4 |
| px-7 | `841710450191f87b0268e2560c7cccc6e36dc0abb71283a3a573fd5ced26de18` | A claim with premises and a conclusion: {px-1, px-2, px-3} ⇒ px-5 |
| px-8 | `ab08f065f6439233284704ca615b059929589d9f80ac01d6e0c01e4d8d01ea0f` | A NOT: {px-4, px-5} ⇒ |

## Actions

The actions are in log order. The first has no predecessor, and each later action names the action above it as its one predecessor.

| File | What it is |
|---|---|
| `e445bbdf57aece3216c24aaf06f93355fc145d15be8bbbf83be884f6bfc25c06` | The `claim` action of px-1, with no predecessor |
| `db2fc00b37bbc640e1f3d8bbcefe06cba50c455306aef0badbfa67185c8d286c` | The `claim` action of px-2, with one predecessor |
| `b58fedf604ff31a026e13c29f36a72b95a3a40ad5badf4ed9fc9882213b7e38c` | The `claim` action of px-3 |
| `438aae205d2a7cf6c2e54cb35fd38b4a68f1743519048078a9696391fed10492` | The `claim` action of px-4 |
| `e7738ea7fb4d2eeecbcc109391081fc63a8634adf6c855a56cfa33f7da35c237` | The `claim` action of px-5 |
| `ef0254a1439364eaadf8fae09c11cbedc13535e808f177420b4932d5b9704565` | The `claim` action of px-6 |
| `f95f283fdaf17951701c22e457d52140a3cd925ab2dbf07649ee0261c0ff9307` | The `claim` action of px-7 |
| `71dcd8d13e06baebdfd15d12f936ec24cfaa123470c078d07ac415fa111edd85` | The `claim` action of px-8 |
| `96fbe175c88f265ebe837b66e53357f1bee0a84b95811d3a57fbac4dfad2af5f` | A `sign` of exit 0: the calculator proved px-6 |
| `191cfc8cda6f22887873872067d802d909bf8554fbc22c1645078dc27f2120ea` | A `sign` of exit 1: the calculator did not prove px-7 |

The machine of both `sign` actions, `e0263707c14e9a0af0e2f8b3467588cf6aab1ec9c0d42235ca1187afb9fd6b37`, is the SHA-256 of the bytes of `sample/calculator` at commit 9f52027. The calculator exits 0 on px-6, because 100 nodes of 1,000 requests a second each make 100,000, and exits 1 on px-7.

## Verifying a signature

An action's `signature` line holds the bytes of an SSH signature in hexadecimal, and `ssh-keygen -Y verify` reads a signature in PEM armor. The script below verifies the signature of the action file named as its argument with the `key.pub` beside that file, in the namespace `praxis`, and writes its three working files into the current folder. To verify one action, save the script as `verify.sh` and run `sh verify.sh <action file>` in an empty folder. The script uses `sed`, `xxd`, `base64` and `ssh-keygen`.

```sh
sed 's/^/vectors /' "$(dirname "$1")/key.pub" > allowed_signers
sed '$d' "$1" > lines
printf '%s\n' '-----BEGIN SSH SIGNATURE-----' \
  "$(sed -n 's/^signature //p' "$1" | xxd -r -p | base64)" \
  '-----END SSH SIGNATURE-----' > signature
ssh-keygen -Y verify -f allowed_signers -I vectors -n praxis -s signature < lines
```

For a valid signature, `ssh-keygen` prints a line that begins `Good "praxis" signature for vectors` and exits 0.

## How the files were made

A test, run once in the check of a revision on commit 9f52027 and never landed, made the files with the `praxis` command of that commit. In a scratch folder under the system's temporary folder, with that folder as `HOME`, the test ran these commands:

```text
ssh-keygen -q -t ed25519 -N '' -C 'praxis vectors' -f .ssh/id_ed25519
praxis claim --store . 'The fleet has 100 nodes'
praxis claim --store . 'Each node of the fleet has a capacity of 1,000 requests a second'
praxis claim --store . "The fleet's capacity is the sum of the capacities of its nodes"
praxis claim --store . "The fleet's capacity is 100,000 requests a second"
praxis claim --store . "The fleet's capacity is 150,000 requests a second"
praxis claim --store . --premise px-1 --premise px-2 --premise px-3 --conclusion px-4
praxis claim --store . --premise px-1 --premise px-2 --premise px-3 --conclusion px-5
praxis claim --store . --premise px-4 --premise px-5
praxis run --store . px-6 sample/calculator
praxis run --store . px-7 sample/calculator
```

Each file holds the column `entry` of one row of the tables `claim` and `action` in the store's `.praxis/praxis.db`. The private key stayed in the scratch folder. The same commands with a new key write the same claims and different actions, because the key's id and the signature are bytes of each action.
