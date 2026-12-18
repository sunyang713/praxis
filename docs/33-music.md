# Music history

Music history is an example store of who learned from whom: 15 composers from Johann Sebastian Bach to Arnold Schoenberg, 24 influences, and 4 attributions of a work, 3 of them disputed. The store is read-only, and the theme `timeline` of [the web interface](23-web-interface.md) draws it as the composers' lives on an axis of years, rooted at the composer in focus. The timeline shows two things that Praxis does: a claim with premises records what a claim rests on, so the reader sees from any composer whom that composer rests on and who rests on that composer; and a claim that one trusted machine proved and another did not is contested and stays accepted.

## The store

[`examples/music/claims`](../examples/music/claims) is the whole store as text, and `examples/make` builds it with the store's view file beside it. A composer's statement has the form "Ludwig van Beethoven (1770-1827) is a composer of the Western tradition.": the name, the years of birth and death, and one fixed predicate. An attribution has the form "The Symphony No. 9 in D minor, Opus 125, is by Ludwig van Beethoven.".

| Claim | Composer | Learned from |
|---|---|---|
| px-1 | Johann Sebastian Bach (1685-1750) | |
| px-2 | George Frideric Handel (1685-1759) | |
| px-3 | Carl Philipp Emanuel Bach (1714-1788) | px-1 |
| px-4 | Joseph Haydn (1732-1809) | px-3, px-2 |
| px-5 | Wolfgang Amadeus Mozart (1756-1791) | px-4, px-1 |
| px-6 | Ludwig van Beethoven (1770-1827) | px-4, px-5, px-2 |
| px-7 | Franz Schubert (1797-1828) | px-6 |
| px-8 | Felix Mendelssohn (1809-1847) | px-1 |
| px-9 | Robert Schumann (1810-1856) | px-6, px-7 |
| px-10 | Frederic Chopin (1810-1849) | px-1, px-5 |
| px-11 | Richard Wagner (1813-1883) | px-6 |
| px-12 | Johannes Brahms (1833-1897) | px-9, px-6 |
| px-13 | Gustav Mahler (1860-1911) | px-11, px-6 |
| px-14 | Claude Debussy (1862-1918) | px-10, px-11 |
| px-15 | Arnold Schoenberg (1874-1951) | px-12, px-11, px-13 |

Each influence is a claim with one premise, the earlier composer, and one conclusion, the later composer: px-20 to px-43, in the table's order, so px-20 derives px-3 from px-1 and px-43 derives px-15 from px-13. A composer with two influences has two ways to be derived.

| Claim | Attribution | Disputed |
|---|---|---|
| px-16 | The Toccata and Fugue in D minor, BWV 565, is by Johann Sebastian Bach. | yes |
| px-17 | The set of six string quartets, Opus 3, is by Joseph Haydn. | yes |
| px-18 | The Symphony No. 37 in G major, K. 444, is by Wolfgang Amadeus Mozart. | yes |
| px-19 | The Symphony No. 9 in D minor, Opus 125, is by Ludwig van Beethoven. | no |

Four machines prove them, each by a list, and none asks a model.

- `chronicle` proves px-1 and px-2, the two composers whose place the store takes as given, and no other statement.
- `historian` proves each of the 24 influences and no other pair; it exits 77 on a claim of another form.
- `catalogue`, under the first key, proves the 4 attributions.
- `scholar`, under the second key, is run on the 4 attributions, proves px-19, and exits 1 on px-16, px-17, and px-18.

The view file trusts the four machines and both keys, has no goal, and sets nothing aside. The log has 77 actions: a `claim` for each of the 43 claims and 34 `sign`s. In the view file the 15 composers and the 4 attributions are accepted, px-16, px-17, and px-18 are contested, and no claim is in a contradiction.

| Set aside | Accepted composers | Composers no longer accepted, besides the one set aside |
|---|---|---|
| nothing | 15 | |
| px-1, Bach | 12 | px-3, px-8 |
| px-2, Handel | 14 | none |
| px-4, Haydn | 14 | none |
| px-6, Beethoven | 8 | px-7, px-9, px-11, px-12, px-13, px-15 |

| Composer in focus | Rests on, through any number of influences | Rested on by |
|---|---|---|
| px-6, Beethoven | px-1, px-2, px-3, px-4, px-5 | px-7, px-9, px-11, px-12, px-13, px-14, px-15 |
| px-14, Debussy | px-1, px-2, px-3, px-4, px-5, px-6, px-10, px-11 | none |
| px-1, Bach | none | every other composer but px-2 |

## The named relations of a composer

The kit for composers, in `src/composers.rs`, computes four named relations from a statement's bytes, as the kit for cells computes `row`. The relations `composer`, `born`, and `died` relate a statement of the form "NAME (BORN-DIED) is a composer of the Western tradition." to its name and its two years, each of four digits. The relation `by` relates a statement that ends " is by NAME." to that name, the text after the last " is by ". The web interface adds the relations to every view that it reads, so `(image (converse by) "Joseph Haydn")` lists px-17. Acceptance does not read them.

## The theme `timeline`

The theme is one more theme of the web interface. It serves any store, every other theme serves the music history, and it has no state of its own. It obeys the rules that the other themes obey: the type, the spacing, the lines, and the colours are the web interface's own, and the theme's sheet only arranges. The bar's fill, the axis's line, and the faintness of a row are three rules of the web interface's own sheet.

The theme's list, `/`, is the timeline.

- The page draws an axis of years from the earliest birth to the latest death and, under it, one row for each statement that the relations `born` and `died` name, in the order of birth: the composer's name, the two years, and a bar from the birth to the death at the axis's scale. An accepted composer is drawn in full, a composer that is not accepted is gray, and a composer set aside is struck through.
- Under a composer's row the page lists each statement whose `by` is the composer's name, with its state, and a contested attribution has the mark and the colour that every theme gives a contested claim.
- The heading counts, such as "15 of 15 composers accepted, 3 of 4 attributions contested".
- A click on a composer's name puts the focus on its claim, by the address parameter `focus=` that every page has, and the timeline is then rooted at that composer. A click on a claim in another theme changes the pane in place, and a click on a composer's name loads the page, because the drawing changes with the root. Each composer that the one in focus rests on, through any number of claims with premises, has the mark "before"; each composer that rests on the one in focus has the mark "after"; the row of the composer in focus names each direct premise and each direct conclusion with the claim through which it rests, in the lines "rests directly on …" and "rested on directly by …"; and every other composer is drawn faint. What a composer rests on is read from the store's claims with premises, accepted or not. The heading then names the root, such as "Ludwig van Beethoven rests on 5 composers, and 7 rest on Ludwig van Beethoven", "Claude Debussy rests on 8 composers, and none rests on Claude Debussy", or "Johann Sebastian Bach rests on no composer, and 13 rest on Johann Sebastian Bach", and the counts move to a line under it. The right pane shows the claim in full, as in every theme. A click on an attribution, on a claim with premises, or on a claim in the pane shows that claim in the pane and keeps the root.
- The pane of each composer has the control "set aside", and the pane of a composer set aside the control "restore", as in the theme `grid`, so the reader sees which composers are no longer accepted without that one. The control keeps the focus, so the page that it leads to is rooted at that composer.
- The claims without premises that no row draws, which are those that the relations do not name and an attribution to a name that no composer has, are listed under the timeline, under "Claims without premises outside the timeline", with their states. The music history has none.
- Each page ends with the list of the theme's words against SPEC's.

The other renderings of the theme are the theme `raw`'s, in SPEC's words: the board, the graph, the breakdown, the sources, the levels, a search, and a query. The pane is the pane of the theme `raw` with the control.

## The published pages

`praxis wui --site` writes the timeline of each store in the view's file, the timeline rooted at each composer, and one page for each single change that a pane's control makes, so every control of the timeline is a link between written pages: 31 pages of timeline for the music history. The timeline rooted at px-N is in the folder `root/px-N/` of the theme's folder, and the timeline at a change in the folder of the change, such as `aside/px-6/`. A written page at a change is rooted at the composer whose control made the change, as the control keeps the focus; a click on a composer there shows it in the pane and keeps the root, and a pane there draws no control that would make a second change, so the control "restore" there leads back to the rooted page in the view's file. Each change has its own folder `pane/` with a pane of each claim in that change's view, and the rooted pages share the panes of the view's file. A store of c composers has 1 + 2c pages of timeline. A written timeline holds at most 5,000 pages of its own, a page at each of its 1 + 2c addresses and a pane of each of the store's n claims in the view's file and at each change, (1 + c)(1 + n) + c pages; a store whose timeline would hold more is written in the view's file alone, and a click on a composer there shows it in the pane. Each store's theme `timeline` therefore holds at most its pages of the theme `raw` and, for each composer, two pages of timeline and a pane of each claim. `make site` writes the music history's theme `timeline` as 885 pages, and the theme of the other example stores, which name no composer, as 102 pages for the Constitution, 103 for the decision, 86 for the dinner, 75 for the fleet, 128 for the picnic, 101 for the schools, 585 for the Sudoku, 98 for the tracker, and 108 for the weather. The docs' index links to the published timeline.

## The test

The test `the_timeline_shows_each_composer_of_the_music_by_its_own_marks` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and reads the timeline's pages with `praxis wui --page`. It asserts from the page's own marks that the view's file draws the 15 composers in the order of birth and in full, under the heading "15 of 15 composers accepted, 3 of 4 attributions contested", and marks px-16, px-17, and px-18 contested and px-19 not; each row of the table of claims set aside, by following the control of the composer's pane; each row of the table of the composer in focus, by following the composer's link from the timeline in the view's file, by the marks "before" and "after", the composers drawn faint, and the heading; and that the query `(image (converse by) "Joseph Haydn")` lists px-17. It writes every example store as `make site` does, and asserts that the written site contains the 31 pages of timeline, each linked from the timeline in the view's file or from the pane of a composer, that the control at each change leads back to the composer's rooted page, that each store's theme `timeline` numbers at most its pages of the theme `raw` and, for each of its composers, two pages and a pane of each claim that has a pane, and that each store's theme holds the count of pages that this page states. A second test, `the_machine_historian_proves_px_20_and_not_px_4_from_px_6`, runs the machine `historian` on px-20 and asserts exit 0, and on a claim that derives px-4 from px-6 and asserts exit 1.
