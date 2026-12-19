# Music history

Music history is an example store of who learned from whom: 15 composers from Johann Sebastian Bach to Arnold Schoenberg, 24 influences, and 4 attributions of a work, 3 of them disputed. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, where a click on a composer shades what that composer rests on. The store shows two things that Praxis does: a claim with premises records what a claim rests on, so the reader sees from any composer whom that composer rests on and who rests on that composer; and a claim that one trusted machine proved and another did not is contested and stays accepted.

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

## In the web interface

Earlier builds drew the music history as a timeline of the composers' lives, from a kit that matched the English of its statements. That kit and its view are removed. A later change restates the store and gives it a view by [the contract of a view](23-web-interface.md#the-contract-of-a-view), and until then the store opens on [the hood](23-web-interface.md#the-hood).

- A click on a composer puts the focus on its claim. The hood then shades the composer's provenance, every claim that the composer rests on through any number of claims with premises, and keeps lit the claims one level away in each direction, so each further click traces one level of who learned from whom.
- The row of the claims set aside offers to set the composer in focus aside, and states before it is pressed the count of the composers that would stop being accepted without that one.
- A contested attribution has the mark ±, and the pane of a claim in focus names each `sign` on it by its machine's name and its key's name: px-16 is proved by the catalogue of works, signed by the editor, and not proved by the attribution scholar, signed by a second editor.

## The tests

The test `the_scene_of_each_example_store_draws_at_three_positions_in_both_orders` in `machines-tests/tests/wui.rs` builds the stores with `examples/make` and draws the music history's scene with `praxis wui --scene`. The test `the_machine_historian_proves_px_20_and_not_px_4_from_px_6` in `machines-tests/tests/demos.rs` runs the machine `historian` on px-20 and asserts exit 0, and on a claim that derives px-4 from px-6 and asserts exit 1.
