# Vectors

The files of this folder are claims of Praxis with their exact bytes, in the encoding that SPEC.md defines in its section "Encoding". A second implementation of Praxis checks its encoding against them. Each file other than this README contains the bytes of one claim, and the file's name is the SHA-256 of those bytes, which is the claim's id. The test `machines-tests/tests/vectors.rs` checks the files against the `praxis` command.

A statement's file contains the statement's bytes, with no newline at the end. The numbers px-1 to px-8 give the order in which the test writes the claims.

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

The folder contains no action. An action's bytes include its key and the key's signature, and the test makes each of its keys anew, so the same test makes its actions through the `praxis` command and checks each one against the five fields of SPEC.md's section "Actions". A key has one signature over given bytes, so the test also signs one action in two stores with one key and finds one action id.
