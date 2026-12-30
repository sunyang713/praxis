# The Constitution

The Constitution is an example store in which a law changes over time: parts of the United States Constitution as ratified in 1788, parts of its amendments from 1791 to 1971, and NOTs, each of a part and the amendment that superseded or repealed it. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, with the timeline over the log. The store shows three things that Praxis does: the log only grows, so an amendment removes nothing and the superseded part stays in the store; a correction is a new claim and the setting aside of the old one, which is the reader's choice and no action of the log; and the position in the log and the claims set aside are independent controls, so the reader sees the text of any year either as the view reads it or with nothing set aside.

## The store

[`examples/constitution/claims`](../examples/constitution/claims) is the whole example: one file of `praxis` commands, one command to a line. A reader with `praxis` installed runs the file line by line in a copy of the folder `examples/constitution`, which contains the two machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. <a href="../../logs/constitution.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make site` writes that text into the site, and no file of the tree contains it. `make site` also copies into the site, as plain text, the file that writes the claims: <a href="../../sources/constitution/claims.txt">`examples/constitution/claims`</a>. Each statement has the form "Amendment XVII (1913): the people of each state elect the state's two senators.": the part's name, the year of its ratification, and a summary of the part in this store's words, which is no quotation of the Constitution. The log's order is the order of ratification, and within 1788 the order of the document: each part is written and proved, and the NOT of an amendment and the part that it supersedes follows the amendment.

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

A student of the Constitution writes every claim with the key `student`, and after each claim a line `praxis work` runs the machine that the claim is assigned to. Neither machine asks a model.

- `ratified` is assigned each statement; it proves a statement whose whole text is one of the 17 parts of its list, and it exits 1 on any other claim.
- `supersedes` is assigned each NOT; it proves a NOT whose two premises are, each by its whole text, the two parts of one of the six pairs of its list, a part and the amendment that superseded or repealed it, and it exits 1 on any other claim.

The store has two named views, `default` and `every-text`. Each trusts the keys of both machines and names each in the store's words: the record of ratification and the later law. Neither trusts the student's key, so a part that the student writes is accepted only when the record of ratification proves it, and a NOT only when the later law proves it. Neither named view has a goal. The named view `default` sets aside the superseded parts, px-2, px-3, px-4, px-5, px-6, and px-17, so it shows the Constitution as amended. The named view `every-text` sets nothing aside, so it shows every part of the log, each superseded part beside the amendment that superseded or repealed it.

## In the web interface

Earlier builds drew the Constitution as its text with a slider over the years, from a kit that matched the English of its statements. That kit and its view are removed. A later change restates the store and gives it a view by [the contract of a view](23-web-interface.md#the-contract-of-a-view), and until then the store opens on [the hood](23-web-interface.md#the-hood).

- The timeline moves the store through its log, one tick for each action, so the position after the actions of a year shows the parts that the log held in that year.
- The row of the claims set aside lists each superseded part with the toggle that restores it, and states before the toggle is pressed which parts the change would put in a contradiction. The position and the claims set aside are separate parts of the address, so the reader sees the store of any year either as the view reads it or with a part restored.
- A part set aside has the mark ⊖, a part that is not accepted the mark ○, and the premises of a contradiction the mark ⊥ and the one accent colour.

## The tests

`make site` builds the store from nothing by running its file `claims`, runs `praxis verify` on it, and writes its log for the site. The check does not build the store, and no test reads the store's claims or its two named views.
