PRAXIS := praxis
MACHINES = $(dir $(shell command -v $(PRAXIS)))../libexec/praxis
STATED = $(PRAXIS) claim --store $(STORE)

store: given
	@test ! -e "$(STORE)/.praxis" || { echo "$(STORE)/.praxis exists: the sample numbers its claims from px-1" >&2; exit 2; }
	$(STATED) "The fleet has 100 nodes"
	$(STATED) "Each node of the fleet has a capacity of 1,000 requests a second"
	$(STATED) "The fleet's capacity is the sum of the capacities of its nodes"
	$(STATED) "The fleet's capacity is 100,000 requests a second"
	$(STATED) --premise px-1 --premise px-2 --premise px-3 --conclusion px-4
	$(STATED) "The fleet's peak load is 60,000 requests a second"
	$(STATED) "A fleet serves any load that does not exceed its capacity"
	$(STATED) "The fleet serves its peak load"
	$(STATED) --premise px-4 --premise px-6 --premise px-7 --conclusion px-8
	for claim in px-1 px-2 px-3 px-6 px-7; do \
		$(PRAXIS) assign --store $(STORE) $$claim $(MACHINES)/what-if || exit 1; \
	done
	for claim in px-5 px-9; do \
		$(PRAXIS) assign --store $(STORE) $$claim $(MACHINES)/entails || exit 1; \
	done
	$(PRAXIS) trust --tag $(TAG) $(MACHINES)/what-if $(MACHINES)/entails

change: given
	$(PRAXIS) revise --store $(STORE) "The fleet has 10 nodes" --supersedes px-1

given:
	@test -n "$(STORE)" && test -n "$(TAG)" || { echo "make -C sample store STORE=<directory> TAG=<tag>" >&2; exit 2; }

.PHONY: store change given
