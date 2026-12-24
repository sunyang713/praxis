PRAXIS := praxis
student = $(shell $(PRAXIS) key --public student)
ratified = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/ratified)) .praxis/views/default))
supersedes = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/supersedes)) .praxis/views/default))

store: programs
	$(PRAXIS) view trust --name "the record of ratification" $(ratified)
	$(PRAXIS) view assign $(ratified) '(minus * (image (converse premise) *))'
	$(PRAXIS) view trust --name "the later law" $(supersedes)
	$(PRAXIS) view assign $(supersedes) '(image (converse premise) *)'
	$(PRAXIS) claim --key student "Article I, section 1 (1788): all legislative powers that the Constitution grants are vested in a Congress, which consists of a Senate and a House of Representatives."
	$(PRAXIS) work px-1
	$(PRAXIS) claim --key student "Article I, section 2, clause 3 (1788): representatives are apportioned among the states by a count of the free persons and three fifths of all other persons in each state."
	$(PRAXIS) work px-2
	$(PRAXIS) claim --key student "Article I, section 3, clause 1 (1788): the legislature of each state chooses the state's two senators."
	$(PRAXIS) work px-3
	$(PRAXIS) claim --key student "Article I, section 4, clause 2 (1788): Congress assembles at least once in every year, on the first Monday in December unless it appoints a different day by law."
	$(PRAXIS) work px-4
	$(PRAXIS) claim --key student "Article II, section 1, clause 3 (1788): each elector votes for two persons, the person with the most votes is President, and the person with the next most is Vice President."
	$(PRAXIS) work px-5
	$(PRAXIS) claim --key student "Article IV, section 2, clause 3 (1788): a person held to service or labour in one state who escapes into another state is delivered up to the party to whom the service or labour is due."
	$(PRAXIS) work px-6
	$(PRAXIS) claim --key student "Article V (1788): an amendment is part of the Constitution when the legislatures or the conventions of three fourths of the states ratify it."
	$(PRAXIS) work px-7
	$(PRAXIS) claim --key student "Amendment I (1791): Congress makes no law that abridges the freedom of speech or of the press."
	$(PRAXIS) work px-8
	$(PRAXIS) claim --key student "Amendment XII (1804): each elector votes in one ballot for President and in a distinct ballot for Vice President."
	$(PRAXIS) work px-9
	$(PRAXIS) claim --key student --premise px-5 --premise px-9
	$(PRAXIS) work px-10
	$(PRAXIS) claim --key student "Amendment XIII, section 1 (1865): neither slavery nor involuntary servitude exists in the United States, except as a punishment for a crime of which the party is duly convicted."
	$(PRAXIS) work px-11
	$(PRAXIS) claim --key student --premise px-6 --premise px-11
	$(PRAXIS) work px-12
	$(PRAXIS) claim --key student "Amendment XIV, section 2 (1868): representatives are apportioned among the states by a count of the whole number of persons in each state, excluding Indians not taxed."
	$(PRAXIS) work px-13
	$(PRAXIS) claim --key student --premise px-2 --premise px-13
	$(PRAXIS) work px-14
	$(PRAXIS) claim --key student "Amendment XVII (1913): the people of each state elect the state's two senators."
	$(PRAXIS) work px-15
	$(PRAXIS) claim --key student --premise px-3 --premise px-15
	$(PRAXIS) work px-16
	$(PRAXIS) claim --key student "Amendment XVIII, section 1 (1919): the manufacture, sale, and transportation of intoxicating liquors for beverage purposes within the United States is prohibited."
	$(PRAXIS) work px-17
	$(PRAXIS) claim --key student "Amendment XIX (1920): the right of citizens of the United States to vote is not denied or abridged on account of sex."
	$(PRAXIS) work px-18
	$(PRAXIS) claim --key student "Amendment XX, section 2 (1933): Congress assembles at least once in every year, at noon on 3 January unless it appoints a different day by law."
	$(PRAXIS) work px-19
	$(PRAXIS) claim --key student --premise px-4 --premise px-19
	$(PRAXIS) work px-20
	$(PRAXIS) claim --key student "Amendment XXI, section 1 (1933): Amendment XVIII is repealed."
	$(PRAXIS) work px-21
	$(PRAXIS) claim --key student --premise px-17 --premise px-21
	$(PRAXIS) work px-22
	$(PRAXIS) claim --key student "Amendment XXVI, section 1 (1971): the right of citizens of the United States who are eighteen years of age or older to vote is not denied or abridged on account of age."
	$(PRAXIS) work px-23
	$(PRAXIS) view aside px-2 px-3 px-4 px-5 px-6 px-17
	$(PRAXIS) view trust --name "a student of the Constitution" $(student)
	$(PRAXIS) view trust --view every-text --name "a student of the Constitution" $(student)
	$(PRAXIS) view trust --view every-text --name "the record of ratification" $(ratified)
	$(PRAXIS) view trust --view every-text --name "the later law" $(supersedes)

programs: keys
	$(PRAXIS) view machine machines/ratified
	$(PRAXIS) view machine machines/supersedes

keys:
	$(PRAXIS) init
	$(PRAXIS) key student

.PHONY: store programs keys
