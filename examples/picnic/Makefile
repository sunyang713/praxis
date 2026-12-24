PRAXIS := praxis
host = $(shell $(PRAXIS) key --public host)
thursday = $(shell $(PRAXIS) key --public thursday-forecast)
friday = $(shell $(PRAXIS) key --public friday-forecast)
reader = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/reader)) .praxis/views/default))

store: programs
	$(PRAXIS) claim --key host "The picnic is on Saturday, 19 June 2027, in Riverside Park."
	$(PRAXIS) claim --key host "Saturday, 19 June 2027, is dry in Riverside Park."
	$(PRAXIS) claim --key host "If Saturday, 19 June 2027, is dry in Riverside Park, the picnic of that day is on the park's lawn."
	$(PRAXIS) claim --key host "The picnic of Saturday, 19 June 2027, is on Riverside Park's lawn."
	$(PRAXIS) claim --key host "If the picnic of Saturday, 19 June 2027, is on Riverside Park's lawn, its guests sit on blankets."
	$(PRAXIS) claim --key host "The guests of the picnic of Saturday, 19 June 2027, sit on blankets."
	$(PRAXIS) claim --key host "If the picnic of Saturday, 19 June 2027, is on Riverside Park's lawn, its food is cooked on the lawn's grill."
	$(PRAXIS) claim --key host "The food of the picnic of Saturday, 19 June 2027, is cooked on the lawn's grill."
	$(PRAXIS) claim --key host "Rain falls in Riverside Park on Saturday, 19 June 2027, from noon."
	$(PRAXIS) claim --key host "If rain falls in Riverside Park on Saturday, 19 June 2027, the picnic of that day is under the park's pavilion."
	$(PRAXIS) claim --key host "The picnic of Saturday, 19 June 2027, is under Riverside Park's pavilion."
	$(PRAXIS) claim --key host "If the picnic of Saturday, 19 June 2027, is under Riverside Park's pavilion, its guests sit at the pavilion's tables."
	$(PRAXIS) claim --key host "The guests of the picnic of Saturday, 19 June 2027, sit at the pavilion's tables."
	$(PRAXIS) claim --key host "If the picnic of Saturday, 19 June 2027, is under Riverside Park's pavilion, its food is served cold."
	$(PRAXIS) claim --key host "The food of the picnic of Saturday, 19 June 2027, is served cold."
	$(PRAXIS) claim --key host "The picnic of Saturday, 19 June 2027, has a place, seats for its guests, and a way to serve its food."
	$(PRAXIS) claim --key host "The cake for the picnic of Saturday, 19 June 2027, is ordered from the bakery on Mill Street."
	$(PRAXIS) claim --key host --premise px-2 --premise px-3 --conclusion px-4
	$(PRAXIS) claim --key host --premise px-4 --premise px-5 --conclusion px-6
	$(PRAXIS) claim --key host --premise px-4 --premise px-7 --conclusion px-8
	$(PRAXIS) claim --key host --premise px-9 --premise px-10 --conclusion px-11
	$(PRAXIS) claim --key host --premise px-11 --premise px-12 --conclusion px-13
	$(PRAXIS) claim --key host --premise px-11 --premise px-14 --conclusion px-15
	$(PRAXIS) claim --key host --premise px-4 --premise px-6 --premise px-8 --conclusion px-16
	$(PRAXIS) claim --key host --premise px-11 --premise px-13 --premise px-15 --conclusion px-16
	$(PRAXIS) claim --key host --premise px-2 --premise px-9
	$(PRAXIS) sign --key thursday-forecast px-2 0
	$(PRAXIS) sign --key friday-forecast px-9 0
	$(PRAXIS) view trust --name "a reader of the plan" $(reader)
	$(PRAXIS) view assign $(reader) '(image (converse premise) *)'
	$(PRAXIS) work px-18 px-19 px-20 px-21 px-22 px-23 px-24 px-25 px-26
	$(PRAXIS) view goal px-16
	$(PRAXIS) view trust --name "the host" $(host)
	$(PRAXIS) view trust --name "Thursday's forecast" $(thursday)
	$(PRAXIS) view trust --name "Friday's forecast" $(friday)
	$(PRAXIS) view trust --view friday --name "the host" $(host)
	$(PRAXIS) view trust --view friday --name "Thursday's forecast" $(thursday)
	$(PRAXIS) view trust --view friday --name "Friday's forecast" $(friday)
	$(PRAXIS) view trust --view friday --name "a reader of the plan" $(reader)
	$(PRAXIS) view aside --view friday px-2 px-4 px-6 px-8
	$(PRAXIS) view goal --view friday px-16

programs: keys
	$(PRAXIS) view machine machines/reader

keys:
	$(PRAXIS) init
	$(PRAXIS) key host
	$(PRAXIS) key thursday-forecast
	$(PRAXIS) key friday-forecast

.PHONY: store programs keys
