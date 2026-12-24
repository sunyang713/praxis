PRAXIS := praxis
teacher = $(shell $(PRAXIS) key --public teacher)
chronicle = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/chronicle)) .praxis/views/default))
historian = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/historian)) .praxis/views/default))
catalogue = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/catalogue)) .praxis/views/default))
scholar = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/scholar)) .praxis/views/default))

store: programs
	$(PRAXIS) claim --key teacher "Johann Sebastian Bach (1685-1750) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "George Frideric Handel (1685-1759) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Carl Philipp Emanuel Bach (1714-1788) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Joseph Haydn (1732-1809) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Wolfgang Amadeus Mozart (1756-1791) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Ludwig van Beethoven (1770-1827) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Franz Schubert (1797-1828) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Felix Mendelssohn (1809-1847) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Robert Schumann (1810-1856) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Frederic Chopin (1810-1849) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Richard Wagner (1813-1883) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Johannes Brahms (1833-1897) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Gustav Mahler (1860-1911) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Claude Debussy (1862-1918) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "Arnold Schoenberg (1874-1951) is a composer of the Western tradition."
	$(PRAXIS) claim --key teacher "The Toccata and Fugue in D minor, BWV 565, is by Johann Sebastian Bach."
	$(PRAXIS) claim --key teacher "The set of six string quartets, Opus 3, is by Joseph Haydn."
	$(PRAXIS) claim --key teacher "The Symphony No. 37 in G major, K. 444, is by Wolfgang Amadeus Mozart."
	$(PRAXIS) claim --key teacher "The Symphony No. 9 in D minor, Opus 125, is by Ludwig van Beethoven."
	$(PRAXIS) claim --key teacher --premise px-1 --conclusion px-3
	$(PRAXIS) claim --key teacher --premise px-3 --conclusion px-4
	$(PRAXIS) claim --key teacher --premise px-2 --conclusion px-4
	$(PRAXIS) claim --key teacher --premise px-4 --conclusion px-5
	$(PRAXIS) claim --key teacher --premise px-1 --conclusion px-5
	$(PRAXIS) claim --key teacher --premise px-4 --conclusion px-6
	$(PRAXIS) claim --key teacher --premise px-5 --conclusion px-6
	$(PRAXIS) claim --key teacher --premise px-2 --conclusion px-6
	$(PRAXIS) claim --key teacher --premise px-6 --conclusion px-7
	$(PRAXIS) claim --key teacher --premise px-1 --conclusion px-8
	$(PRAXIS) claim --key teacher --premise px-6 --conclusion px-9
	$(PRAXIS) claim --key teacher --premise px-7 --conclusion px-9
	$(PRAXIS) claim --key teacher --premise px-1 --conclusion px-10
	$(PRAXIS) claim --key teacher --premise px-5 --conclusion px-10
	$(PRAXIS) claim --key teacher --premise px-6 --conclusion px-11
	$(PRAXIS) claim --key teacher --premise px-9 --conclusion px-12
	$(PRAXIS) claim --key teacher --premise px-6 --conclusion px-12
	$(PRAXIS) claim --key teacher --premise px-11 --conclusion px-13
	$(PRAXIS) claim --key teacher --premise px-6 --conclusion px-13
	$(PRAXIS) claim --key teacher --premise px-10 --conclusion px-14
	$(PRAXIS) claim --key teacher --premise px-11 --conclusion px-14
	$(PRAXIS) claim --key teacher --premise px-12 --conclusion px-15
	$(PRAXIS) claim --key teacher --premise px-11 --conclusion px-15
	$(PRAXIS) claim --key teacher --premise px-13 --conclusion px-15
	$(PRAXIS) view trust $(teacher) $(chronicle) $(historian) $(catalogue) $(scholar)
	$(PRAXIS) view trust --name "the chronicle" $(chronicle)
	$(PRAXIS) view assign $(chronicle) '(union px-1 px-2)'
	$(PRAXIS) work px-1 px-2
	$(PRAXIS) view trust --name "the historian" $(historian)
	$(PRAXIS) view assign $(historian) '(image (converse premise) *)'
	$(PRAXIS) work px-20 px-21 px-22 px-23 px-24 px-25 px-26 px-27 px-28 px-29 px-30 px-31 px-32 px-33 px-34 px-35 px-36 px-37 px-38 px-39 px-40 px-41 px-42 px-43
	$(PRAXIS) view trust --name "the catalogue of works" $(catalogue)
	$(PRAXIS) view assign $(catalogue) '(union (union px-16 px-17) (union px-18 px-19))'
	$(PRAXIS) work px-16 px-17 px-18 px-19
	$(PRAXIS) view trust --name "the attribution scholar" $(scholar)
	$(PRAXIS) view assign $(scholar) '(union (union px-16 px-17) (union px-18 px-19))'
	$(PRAXIS) work px-16 px-17 px-18 px-19
	$(PRAXIS) view trust --name "a teacher of music" $(teacher)
	$(PRAXIS) view trust --view sources --name "the chronicle" $(chronicle)
	$(PRAXIS) view trust --view sources --name "the historian" $(historian)
	$(PRAXIS) view trust --view sources --name "the catalogue of works" $(catalogue)
	$(PRAXIS) view trust --view sources --name "the attribution scholar" $(scholar)

programs: keys
	$(PRAXIS) view machine machines/chronicle
	$(PRAXIS) view machine machines/historian
	$(PRAXIS) view machine machines/catalogue
	$(PRAXIS) view machine machines/scholar

keys:
	$(PRAXIS) init
	$(PRAXIS) key teacher

.PHONY: store programs keys
