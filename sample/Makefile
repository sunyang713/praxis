PRAXIS := praxis
MACHINES = $(dir $(realpath $(shell command -v $(PRAXIS))))../libexec/praxis
STATED = $(PRAXIS) claim --store $(STORE)

store: given empty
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
		$(PRAXIS) sign --store $(STORE) --view $(VIEW) $$claim 0 || exit 1; \
	done
	$(PRAXIS) view trust --store $(STORE) --view $(VIEW) $(CURDIR)/calculator
	$(PRAXIS) view goal --store $(STORE) --view $(VIEW) px-8
	$(PRAXIS) view assign --store $(STORE) --view $(VIEW) $(CURDIR)/calculator

change: given
	$(PRAXIS) sign --store $(STORE) --view $(VIEW) $$($(STATED) "The fleet has 10 nodes") 0
	$(STATED) --premise px-10 --premise px-2 --premise px-3 --conclusion px-4
	$(PRAXIS) view aside --store $(STORE) --view $(VIEW) px-1

ingest: given empty
	document=$$($(STATED) < deploy-policy.md) && \
	propositions=$$(while IFS= read -r line; do $(STATED) "$$line" || exit 1; done < deploy-policy.txt) && \
	$(PRAXIS) view goal --store $(STORE) --view $(VIEW) $$propositions > /dev/null && \
	for p in $$propositions; do \
		$(STATED) --premise $$document --conclusion $$p > /dev/null || exit 1; \
	done && \
	$(STATED) $$(printf -- '--premise %s ' $$propositions) --conclusion $$document > /dev/null && \
	$(PRAXIS) sign --store $(STORE) --view $(VIEW) $$document 0 > /dev/null && \
	set -- $$propositions && \
	for p in $$propositions; do \
		shift; \
		for c in "$$@"; do \
			$(STATED) --premise $$c --conclusion $$p > /dev/null && \
			$(STATED) --premise $$p --conclusion $$c > /dev/null && \
			$(PRAXIS) view goal --store $(STORE) --view $(VIEW) $$($(STATED) --premise $$p --premise $$c) > /dev/null || exit 1; \
		done; \
	done
	$(PRAXIS) view trust --store $(STORE) --view $(VIEW) $(MACHINES)/entails $(MACHINES)/solver
	$(PRAXIS) view assign --store $(STORE) --view $(VIEW) $(MACHINES)/entails

empty:
	@test ! -e "$(STORE)/.praxis" || { echo "$(STORE)/.praxis exists: the sample numbers its claims from px-1" >&2; exit 2; }

given:
	@test -n "$(STORE)" && test -n "$(VIEW)" || { echo "make -C sample store STORE=<directory> VIEW=<named view>" >&2; exit 2; }

.PHONY: store change ingest empty given
