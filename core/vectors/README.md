# Vectors

The files of this folder are claims of Praxis with their exact bytes, in the encoding that SPEC.md defines in its section "Encoding". A second implementation of Praxis checks its encoding against them. Each file other than this README states the bytes of one claim, and the file's name is the SHA-256 of those bytes, which is the claim's id. The test `machines-tests/tests/vectors.rs` checks the files against the `praxis` command.

A statement's file contains the statement's bytes, with no newline at the end. The bytes of a claim with premises are binary, so the file of such a claim states them in lowercase hexadecimal digits, two digits for each byte: one line of 66 digits and a newline for each id, the role byte `00` or `01` and then the 32 bytes of the id, the conclusion first and then the premises in ascending order of the ids. The claim's bytes are the bytes that the digits state, 33 for each line, with no newline, and the file's name is the SHA-256 of those bytes. The numbers px-1 to px-8 give the order in which the test writes the claims.

| Claim | File | What it is |
|---|---|---|
| px-1 | `7a75e690fa8f96b13f5c386f526abc1910d4be7edd5d03500ea0823f2d9fd403` | The statement "The fleet has 100 nodes" |
| px-2 | `9fbb92fd631770f14f874b424a1b699cb04bba0667f448a21573d41befd5e359` | The statement "Each node of the fleet has a capacity of 1,000 requests a second" |
| px-3 | `d319a15a6304c0bf4ef574d276362a27f3f0328c8358ba1f03a1acd84a9471be` | The statement "The fleet's capacity is the sum of the capacities of its nodes" |
| px-4 | `16e0bd9b2cd09a48c82fee7ae170f40e759f7d4455823e4326989459974bb63e` | The statement "The fleet's capacity is 100,000 requests a second" |
| px-5 | `db41c78b9cebfe2685c0a106326be54c91b0733f942b2e7196aac6398518ce00` | The statement "The fleet's capacity is 150,000 requests a second" |
| px-6 | `d2830c3363c57ccfa3234d3d706dd0b0affe20983fb8879e509ce4b70b13534b` | A claim with premises and a conclusion: {px-1, px-2, px-3} ⇒ px-4 |
| px-7 | `80a720495e75c57ad5227dd7f028964363b30000cd587064cc0bb9df207b04be` | A claim with premises and a conclusion: {px-1, px-2, px-3} ⇒ px-5 |
| px-8 | `f4535d395f1561faac376a6de1b85d44135bb66825f556ac8476030c9347e256` | A NOT: {px-4, px-5} ⇒ |

The folder contains no action. An action's bytes include its key and the key's signature, and the test makes each of its keys anew, so the same test makes its actions through the `praxis` command and checks each one against the five fields of SPEC.md's section "Actions". A key has one signature over given bytes, so the test also signs one action in two stores with one key and finds one action id.
