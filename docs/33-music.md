# Music history

Music history is an example store of who learned from whom: composers from Johann Sebastian Bach to Arnold Schoenberg, the influences among them, and attributions of a work, some of them disputed. The store is read-only, and [the web interface](23-web-interface.md) opens it on the hood, where a click on a composer shades what that composer rests on. The store shows two things that Praxis does: a claim with premises records what a claim rests on, so the reader sees from any composer whom that composer rests on and who rests on that composer; and a claim that one trusted machine proved and another did not is contested and stays accepted.

## The store

[`examples/music/claims`](../examples/music/claims) is the whole example: one file of `praxis` commands, one command to a line. A reader with `praxis` installed runs the file line by line in a copy of the folder `examples/music`, which contains the four machines, and one rule of the root `Makefile` runs the file and then runs `praxis verify` on the store. <a href="../../logs/music.txt">The log of the built store</a> is the text that `praxis log` prints for it; `make demo` writes that text into the site, and no file of the tree contains it. A composer's statement has the form "Ludwig van Beethoven (1770-1827) is a composer of the Western tradition.": the name, the years of birth and death, and one fixed predicate. An attribution has the form "The Symphony No. 9 in D minor, Opus 125, is by Ludwig van Beethoven.".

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

A teacher of music writes every claim with the key `teacher`, and four machines run on the claims, each by a list. None of the four asks a model.

- `chronicle` is assigned px-1 and px-2, the two composers whose place the store takes as given.
- `historian` is assigned each influence; it exits 1 on any claim that is not an influence of its list.
- `catalogue` is assigned the attributions, px-16 to px-19.
- `scholar` is assigned the same attributions; it proves px-19 and exits 1 on px-16, px-17, and px-18.

The store has two named views, `default` and `sources`, and neither has a goal or sets a claim aside. The named view `default` trusts the teacher's key and the keys of the four machines, so the teacher's `sign` of exit 0 on each claim counts there. The named view `sources` trusts the keys of the four machines and not the teacher's key, so it shows the store as the four sources decide it: a claim has an `accept` there only from a machine.

## In the web interface

Earlier builds drew the music history as a timeline of the composers' lives, from a kit that matched the English of its statements. That kit and its view are removed. A later change restates the store and gives it a view by [the contract of a view](23-web-interface.md#the-contract-of-a-view), and until then the store opens on [the hood](23-web-interface.md#the-hood).

- A click on a composer puts the focus on its claim. The hood then shades the composer's provenance, every claim that the composer rests on through any number of claims with premises, and keeps lit the claims one level away in each direction, so each further click traces one level of who learned from whom.
- The row of the claims set aside offers to set the composer in focus aside, and states before it is pressed the count of the composers that would stop being accepted without that one.
- A contested attribution has the mark ±, and the pane of a claim in focus names each `sign` on it by its key's name: px-16 is proved by the catalogue of works and not proved by the attribution scholar.

## The tests

`make check` builds the store from nothing by running its file `claims`, runs `praxis verify` on it, and runs `praxis log` on it. No test reads the store's claims or its two named views. `make demo` builds the store and writes its log for the site.
