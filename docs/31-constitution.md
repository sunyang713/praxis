# The Constitution

The Constitution is an example store in which a law changes over time: 7 parts of the United States Constitution as ratified in 1788, 10 parts of its amendments from 1791 to 1971, and 6 NOTs, each of a part and the amendment that superseded or repealed it. The store is read-only, and the view `text` of [the web interface](23-web-interface.md) draws it as the document's text with a slider over the log. The text shows three things that Praxis does: the log only grows, so an amendment removes nothing and the superseded part stays in the store; a correction is a new claim and the setting aside of the old one, which is the reader's choice and no action of the log; and the position in the log and the claims set aside are independent controls, so the reader sees the text of any year either as the view reads it or with nothing set aside.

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

## The named relations of a part

The kit for parts, `src/parts.rs`, computes two named relations from a statement's bytes, as the kit for cells computes `row`: `part` and `year` relate a statement of the form "PART (YEAR): TEXT" to its name and to its year, where YEAR is four digits, and relate a statement of another form to nothing. PART is the text before the first " (" that four digits and "): " follow, and neither PART nor TEXT is empty. The web interface adds the relations to every view that it reads, so `(image (converse year) "1933")` lists px-19 and px-21. Acceptance does not read them.

## The view `text`

The view is offered for a store that has claims in the two relations, first in the store's row of views and open when the address names no view, and it has no state of its own: what it draws is a function of the log up to the position, the view's trust, and the claims set aside. It obeys the rules that every view obeys: the type, the spacing, the lines, and the colours are the web interface's own, and the view's sheet only arranges. A struck-through statement is the HTML element `<s>`, the gray of a statement that is not accepted and the colour of a contradiction are the web interface's own classes, and the slider and the control beside it are rows of links.

The view, `/?view=text`, is the text.

- The page draws the statements that the relations name, in the log's order, each as a paragraph under its part's name and year; the paragraph is the statement's TEXT. An accepted statement is drawn in full. A statement set aside is struck through, with the mark ⊖ superseded, and under it the page names each accepted statement that it shares a NOT with, such as "with Amendment XVII". A statement that is not accepted and not set aside is gray, with the mark ○ not in force. A statement in a contradiction has the mark ⊥ in a conflict and the colour of a contradiction, and names the statements that it is in the contradiction with, in the same form.
- The heading counts the accepted parts of the parts that the log contains, such as "11 of 17 parts in force".
- A slider under the heading moves through the log in the address parameter `at=`, beside the shared control of the position, which steps by one action. The slider is a row of links, one for each year that the relation `year` names, so that a written page can follow it. The stop of a year is the last action before the first action on a statement of a later year, and the last stop is the log's end. The slider names the year of each stop and marks the stop of the page's position in bold, and the text at a stop shows the statements that the log contains there.
- Beside the slider, the row "superseded" chooses between "the view's", the address with no `aside=` and no `restore=`, and "none", the address with `restore=` for each claim that the view sets aside. Each keeps the position in the log. With nothing set aside the text of 1788 is the 7 parts as ratified, and the text of 1971 shows each superseded part and its amendment in a contradiction.
- A click on a part puts the focus on its claim, and the right pane shows the claim in full, as in every view. The pane of a claim in focus that is in a contradiction, or that is set aside, has the control that sets it aside or restores it, "supersede" or "restore", as in the view `grid`. The control keeps the focus and the moment in the log.
- The claims without premises that the relations do not name are listed under the text, under "Parts outside the text", with their states; the Constitution has none.
- Each page ends with the list of the text's words against SPEC's, unless the reader chose the raw words: a part is a claim without premises, in force is accepted, a conflict is a contradiction, superseded is set aside, an exclusion is a NOT, a record is a machine, a finding is a `sign`, a clerk is a key, and an entry is an action.

The Constitution's other views are the six that every store has, in the text's words unless the reader chooses the raw words. The board sorts the claims without premises into the lanes Not in force, In force, In conflict, and Superseded; the graph draws each as the board's card, with a line from each ground to the part that its inference concludes; and the list, the breakdown, the sources, the levels, and a search say the text's words.

## The published pages

A static site has no server to compute a view. `praxis wui --site` writes the text of each store at each action of the log, in the view's file and with nothing set aside, so the slider, the control beside it, and the control of the position in the view's file are links between written pages: 93 pages of text for the Constitution's 46 actions, 20 of them at its 10 years, such as `at/14/` for 1788 in the Constitution's folder, and `restore/px-17_2cpx-2_2cpx-3_2cpx-4_2cpx-5_2cpx-6/at/14/` for 1788 with nothing set aside. A pane for each claim is written for the log's end, in the view's file and with nothing set aside, so a click on a part of an earlier year shows the part at the log's end. One page is written for each single change that a pane's control makes in the view's file, with its own pane of each claim, as the view `grid` is written; a pane there draws no control that would make a second change, and the slider of such a page leads to the years in the view's file. A store whose statements name no year has one stop, the log's end, and a store whose view file sets aside one claim has its text with nothing set aside at the address of that one change. `make site` writes the Constitution as 559 pages: the text and the five other written views in the text's words, and the same in the raw words in its folder `raw/`. No other example store names a part and a year, so none has the view. The docs' index links to the published text of the Constitution.

## The test

The test `the_text_shows_each_year_of_the_constitution_by_its_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the text's pages with `praxis wui --page`. It follows each link of the slider, and the control "none" of each page it reaches, and asserts each row of the second table above from the page's own marks, at each of the 10 stops, in the view's file and with nothing set aside: the position in the log, the heading, the count of statements drawn in full, the statements struck through, and the statements with the mark of a contradiction, and that the slider marks the stop's year. It asserts that the page of 1788 with nothing set aside draws px-1 to px-7 in full and no other statement; that the page of 1971 in the view's file strikes px-3 through and names Amendment XVII under it; that the control of px-3's pane restores px-3 in the address alone, and that the text then shows px-3 in a contradiction with Amendment XVII; and that the query `(image (converse year) "1933")` lists px-19 and px-21. It writes every example store as `make site` does, and asserts that the written site contains the 20 pages of text at the 10 years, in the view's file and with nothing set aside, each linked from the slider of the others. The test `praxis_wui_site_writes_for_each_store_only_the_views_that_apply` asserts the count of pages of each store. A second test, `the_machine_supersedes_proves_a_not_of_a_part_and_its_amendment_and_no_other`, runs the machine `supersedes` on px-16 and asserts exit 0, and on a NOT of px-1 and px-8 and asserts exit 1.
