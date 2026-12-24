PRAXIS := praxis
host = $(shell $(PRAXIS) key --public host)
reader = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/reader)) .praxis/views/default))
counter = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/counter)) .praxis/views/default))

store: programs
	$(PRAXIS) claim --key host "The dinner party is on Saturday, 19 December 2026, at 7 pm."
	$(PRAXIS) claim --key host "Eight guests come to the dinner party."
	$(PRAXIS) claim --key host "The dining table seats six people."
	$(PRAXIS) claim --key host "Every guest at the dinner party sits at the dining table."
	$(PRAXIS) claim --key host "Priya, one of the dinner party's guests, eats no meat and no fish."
	$(PRAXIS) claim --key host "The dinner party's only main course is roast lamb."
	$(PRAXIS) claim --key host "Every guest at the dinner party is served a main course that they eat."
	$(PRAXIS) claim --key host "The oven is free from 4 pm on the day of the dinner party."
	$(PRAXIS) claim --key host "Roast lamb is meat."
	$(PRAXIS) claim --key host "Eight people sit at the dining table."
	$(PRAXIS) claim --key host --premise px-4 --premise px-2 --conclusion px-10
	$(PRAXIS) claim --key host --premise px-4 --premise px-2 --premise px-3
	$(PRAXIS) claim --key host --premise px-6 --premise px-7 --premise px-9 --premise px-5
	$(PRAXIS) claim --key host --premise px-8 --premise px-1
	$(PRAXIS) claim --key host "The dinner party's main courses are roast lamb and a mushroom pie."
	$(PRAXIS) claim --key host --premise px-15 --premise px-7 --premise px-9 --premise px-5
	$(PRAXIS) view trust --name "a reader of the statements" $(reader)
	$(PRAXIS) view assign $(reader) '(image (converse premise) *)'
	$(PRAXIS) work px-11 px-12 px-13 px-14 px-16
	$(PRAXIS) view trust --name "a second reader" $(counter)
	$(PRAXIS) view assign $(counter) '(minus (image (converse premise) *) (image (converse conclusion) *))'
	$(PRAXIS) work px-12 px-13 px-14 px-16
	$(PRAXIS) view aside px-6
	$(PRAXIS) view trust --name "the host" $(host)
	$(PRAXIS) view trust --view one-course --name "the host" $(host)
	$(PRAXIS) view trust --view one-course --name "a reader of the statements" $(reader)
	$(PRAXIS) view trust --view one-course --name "a second reader" $(counter)

programs: keys
	$(PRAXIS) view machine machines/reader
	$(PRAXIS) view machine machines/counter

keys:
	$(PRAXIS) init
	$(PRAXIS) key host

.PHONY: store programs keys
