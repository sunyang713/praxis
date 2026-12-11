PRAXIS := praxis
MACHINES = $(dir $(realpath $(shell command -v $(PRAXIS))))../libexec/praxis
STATED = $(PRAXIS) claim --store $(STORE)
ASSIGNED = $(PRAXIS) assign --store $(STORE)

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
		$(ASSIGNED) $$claim $(MACHINES)/what-if || exit 1; \
	done
	for claim in px-5 px-9; do \
		$(ASSIGNED) $$claim $(CURDIR)/calculator || exit 1; \
	done
	$(PRAXIS) trust --view $(VIEW) $(MACHINES)/what-if $(CURDIR)/calculator

change: given
	revision=$$($(PRAXIS) revise --store $(STORE) "The fleet has 10 nodes" --revises px-1) && \
	echo $$revision && \
	$(PRAXIS) revise --store $(STORE) --premise $$revision --premise px-2 --premise px-3 --conclusion px-4 --revises px-5

ingest: given empty
	document=$$($(STATED) < deploy-policy.md) && \
	propositions=$$(while IFS= read -r line; do $(STATED) "$$line" || exit 1; done < deploy-policy.txt) && \
	for p in $$propositions; do \
		$(ASSIGNED) $$($(STATED) --premise $$document --conclusion $$p) $(MACHINES)/entails > /dev/null || exit 1; \
	done && \
	$(ASSIGNED) $$($(STATED) $$(printf -- '--premise %s ' $$propositions) --conclusion $$document) $(MACHINES)/entails > /dev/null && \
	$(ASSIGNED) $$document $(MACHINES)/what-if > /dev/null && \
	set -- $$propositions && \
	for p in $$propositions; do \
		shift; \
		for c in "$$@"; do \
			$(ASSIGNED) $$($(STATED) --premise $$c --conclusion $$p) $(MACHINES)/entails > /dev/null && \
			$(ASSIGNED) $$($(STATED) --premise $$p --conclusion $$c) $(MACHINES)/entails > /dev/null && \
			not=$$($(STATED) --premise $$p --premise $$c) && \
			$(ASSIGNED) $$not $(MACHINES)/entails > /dev/null && \
			$(ASSIGNED) $$not $(MACHINES)/solver > /dev/null || exit 1; \
		done; \
	done
	$(PRAXIS) trust --view $(VIEW) $(MACHINES)/what-if $(MACHINES)/entails $(MACHINES)/solver

empty:
	@test ! -e "$(STORE)/.praxis" || { echo "$(STORE)/.praxis exists: the sample numbers its claims from px-1" >&2; exit 2; }

given:
	@test -n "$(STORE)" && test -n "$(VIEW)" || { echo "make -C sample store STORE=<directory> VIEW=<named view>" >&2; exit 2; }

.PHONY: store change ingest empty given
