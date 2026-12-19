# The drone

The drone is an example store of an engineering problem with hard constraints: 6 parts for the 3 slots of a camera drone, 2 limits, 2 goals, 3 steps, and 7 NOTs. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, where the row of the claims set aside is the what-if. The store shows what setting a claim aside does in Praxis: a design is the view that sets aside every part but one in each slot, a hard constraint is a NOT that a machine computed, and a reader who wants both goals reads which limit the design contradicts.

## The store

[`examples/drone/claims`](../examples/drone/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. A part's statement has the form "The motors are the strong set: 280 g, 130 dollars.": the slot, the part, its mass, and its price.

| Claim | Statement |
|---|---|
| px-1 | The motors are the light set: 180 g, 80 dollars. |
| px-2 | The motors are the strong set: 280 g, 130 dollars. |
| px-3 | The battery is the small pack: 250 g, 60 dollars. |
| px-4 | The battery is the large pack: 420 g, 110 dollars. |
| px-5 | The camera is the action camera: 110 g, 150 dollars. |
| px-6 | The camera is the gimbal camera: 290 g, 320 dollars. |
| px-7 | The three parts weigh at most 950 g together. |
| px-8 | The three parts cost at most 500 dollars together. |
| px-9 | The drone flies for at least 20 minutes. |
| px-10 | The drone films steady footage in wind. |

Three claims with premises are the steps: px-11 derives px-9 from px-4, px-12 derives px-9 from px-1 and px-3, and px-13 derives px-10 from px-2 and px-6. Seven claims are NOTs. Three are of the two parts of one slot: px-14 of px-1 and px-2, px-15 of px-3 and px-4, and px-16 of px-5 and px-6. Three are of the cost limit and parts that cost more than 500 dollars together: px-17 of px-8, px-1, px-4, and px-6; px-18 of px-8, px-2, px-3, and px-6; and px-19 of px-8, px-2, px-4, and px-6. One is of the mass limit and parts that weigh more than 950 g together: px-20 of px-7, px-2, px-4, and px-6.

Four machines prove them under one key, and none asks a model.

- `supplier` proves the 6 parts, by a list.
- `client` proves the 2 limits, by a list.
- `engineer` proves the 3 steps, by a list of what a choice of parts achieves, and exits 1 on any other step.
- `rules` computes. It proves a NOT of two different parts of one slot. It proves a NOT of one limit and some parts when the parts' masses, or their prices, add up to more than the limit. It exits 1 on a NOT of those forms that the numbers do not support, and 77 on any other claim.

The view file trusts the four machines and both keys, has the goals px-9 and px-10, and sets aside px-2, px-4, and px-6, so it reads the design of the light set, the small pack, and the action camera. The log has 38 actions: a `claim` for each of the 20 claims and 18 `sign`s.

| Design: the parts not set aside | px-9 accepted | px-10 accepted | Statements in a contradiction |
|---|---|---|---|
| px-1, px-3, px-5, the view file | yes | no | none |
| px-1, px-3, px-6 | yes | no | none |
| px-1, px-4, px-5 | yes | no | none |
| px-1, px-4, px-6 | yes | no | px-1, px-4, px-6, px-8 |
| px-2, px-3, px-5 | no | no | none |
| px-2, px-3, px-6 | no | yes | px-2, px-3, px-6, px-8 |
| px-2, px-4, px-5 | yes | no | none |
| px-2, px-4, px-6 | yes | yes | px-2, px-4, px-6, px-7, px-8 |

One design reaches both goals, and it contradicts both limits. With px-8 also set aside, the design of px-2, px-4, and px-6 has px-2, px-4, px-6, and px-7 in a contradiction; with px-7 and px-8 both set aside, it has no contradiction and both goals accepted.

## In the web interface

Earlier builds drew the drone as a board of its slots, from a kit that matched the English of its statements. That kit and its view are removed. A later change restates the store and gives it a view by [the contract of a view](23-web-interface.md#the-contract-of-a-view), and until then the store opens on [the hood](23-web-interface.md#the-hood).

- The row of the claims set aside lists each part and each limit that the view sets aside, with the toggle that restores it, and offers to set the claim in focus aside. A design is reached by restoring one part of a slot and setting the slot's other part aside, in the parts `restore` and `aside` of the address.
- Before a toggle is pressed, the page states the count of the claims that the change would stop accepting and of those that it would put in a contradiction, so the reader sees which limit a design contradicts before choosing it.
- The row of the goals lists the view's goals, and the hood shows each goal as accepted or not, with the step that derives it shaded when the goal is in focus.

## The tests

The test `the_scene_of_each_example_store_draws_at_three_positions_in_both_orders` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and draws the drone's scene with `praxis wui --scene`. The test `the_machine_rules_of_the_drone_proves_px_19_and_not_a_not_of_px_8_px_1_px_3_and_px_6` in `machines-tests/tests/demos.rs` runs the machine `rules` on px-19 and asserts exit 0, and on a NOT of px-8, px-1, px-3, and px-6 and asserts exit 1.
