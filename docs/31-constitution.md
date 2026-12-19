# The Constitution

The Constitution is an example store in which a law changes over time: 7 parts of the United States Constitution as ratified in 1788, 10 parts of its amendments from 1791 to 1971, and 6 NOTs, each of a part and the amendment that superseded or repealed it. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, with the timeline over the log. The store shows three things that Praxis does: the log only grows, so an amendment removes nothing and the superseded part stays in the store; a correction is a new claim and the setting aside of the old one, which is the reader's choice and no action of the log; and the position in the log and the claims set aside are independent controls, so the reader sees the text of any year either as the view reads it or with nothing set aside.

## The store

[`examples/constitution/claims`](../examples/constitution/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. Each statement has the form "Amendment XVII (1913): the people of each state elect the state's two senators.": the part's name, the year of its ratification, and a summary of the part in this store's words, which is no quotation of the Constitution. The log's order is the order of ratification, and within 1788 the order of the document: each part is written and proved, and the NOT of an amendment and the part that it supersedes follows the amendment.

| Year | Statements | NOT |
|---|---|---|
| 1788 | px-1 to px-7: Article I, sections 1, 2 (clause 3), 3 (clause 1), and 4 (clause 2); Article II, section 1, clause 3; Article IV, section 2, clause 3; Article V | |
| 1791 | px-8, Amendment I | |
| 1804 | px-9, Amendment XII | px-10, of px-5 and px-9 |
| 1865 | px-11, Amendment XIII, section 1 | px-12, of px-6 and px-11 |
| 1868 | px-13, Amendment XIV, section 2 | px-14, of px-2 and px-13 |
| 1913 | px-15, Amendment XVII | px-16, of px-3 and px-15 |
| 1919 | px-17, Amendment XVIII, section 1 | |
| 1920 | px-18, Amendment XIX | |
| 1933 | px-19, Amendment XX, section 2, and px-21, Amendment XXI, section 1 | px-20, of px-4 and px-19, and px-22, of px-17 and px-21 |
| 1971 | px-23, Amendment XXVI, section 1 | |

Two machines prove them, and neither asks a model.

- `ratified` proves each of the 17 statements, by a list, and proves no other statement.
- `supersedes` proves a NOT of two parts that its list pairs, a part and the amendment that superseded or repealed it, and it exits 77 on any claim of another form.

The view file trusts both machines and both keys, has no goal, and sets aside the 6 superseded parts: px-2, px-3, px-4, px-5, px-6, and px-17. The log has 46 actions, a `claim` and a `sign` for each of the 23 claims.

| The log up to the end of | Actions | Accepted statements in the view file | Accepted with nothing set aside | Statements in a contradiction with nothing set aside |
|---|---|---|---|---|
| 1788 | 14 | 2 | 7 | 0 |
| 1791 | 16 | 3 | 8 | 0 |
| 1804 | 20 | 4 | 9 | 2 |
| 1865 | 24 | 5 | 10 | 4 |
| 1868 | 28 | 6 | 11 | 6 |
| 1913 | 32 | 7 | 12 | 8 |
| 1919 | 34 | 7 | 13 | 8 |
| 1920 | 36 | 8 | 14 | 8 |
| 1933 | 44 | 10 | 16 | 12 |
| 1971 | 46 | 11 | 17 | 12 |

No statement is in a contradiction in the view file at any position.

## In the web interface

Earlier builds drew the Constitution as its text with a slider over the years, from a kit that matched the English of its statements. That kit and its view are removed. A later change restates the store and gives it a view by [the contract of a view](23-web-interface.md#the-contract-of-a-view), and until then the store opens on [the hood](23-web-interface.md#the-hood).

- The timeline moves the store through its log, one tick for each action, so the position after the actions of a year shows the parts that the log held in that year.
- The row of the claims set aside lists each superseded part with the toggle that restores it, and states before the toggle is pressed which parts the change would put in a contradiction. The position and the claims set aside are separate parts of the address, so the reader sees the store of any year either as the view reads it or with a part restored.
- A part set aside has the mark ⊖, a part that is not accepted the mark ○, and the premises of a contradiction the mark ⊥ and the one accent colour.

## The tests

The test `the_scene_of_each_example_store_draws_at_three_positions_in_both_orders` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and draws the Constitution's scene with `praxis wui --scene`. The test `the_machine_supersedes_proves_a_not_of_a_part_and_its_amendment_and_no_other` in `machines-tests/tests/demos.rs` runs the machine `supersedes` on px-16 and asserts exit 0, and on a NOT of px-1 and px-8 and asserts exit 1.
