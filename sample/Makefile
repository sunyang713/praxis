PRAXIS := praxis
COMMAND = $(realpath $(shell command -v $(PRAXIS)))
MACHINES = $(dir $(COMMAND))../libexec/praxis
STATED = $(PRAXIS) claim --store $(STORE) --key writer
SIGNED = $(PRAXIS) sign --store $(STORE) --view $(VIEW) --key me
VIEWED = --store $(STORE) --view $(VIEW)
ME = $(shell cd $(STORE) && $(COMMAND) key --public me)
MACHINE = $(shell awk '$$1 == "machine" { print $$2 }' $(STORE)/.praxis/views/$(VIEW))

store: counted
	$(STATED) "The fleet has 100 nodes"
	$(STATED) "Each node of the fleet has a capacity of 1,000 requests a second"
	$(STATED) "The fleet's capacity is the sum of the capacities of its nodes"
	$(STATED) "The fleet's capacity is 100,000 requests a second"
	$(STATED) --premise px-1 --premise px-2 --premise px-3 --conclusion px-4
	$(STATED) "The fleet's peak load is 60,000 requests a second"
	$(STATED) "A fleet serves any load that does not exceed its capacity"
	$(STATED) "The fleet serves its peak load"
	$(STATED) --premise px-4 --premise px-6 --premise px-7 --conclusion px-8
	$(SIGNED) px-1 0
	$(SIGNED) px-2 0
	$(SIGNED) px-3 0
	$(SIGNED) px-6 0
	$(SIGNED) px-7 0
	$(PRAXIS) view trust $(VIEWED) $(ME) $(MACHINE)
	$(PRAXIS) view goal $(VIEWED) px-8
	$(PRAXIS) view assign $(VIEWED) $(MACHINE) '(image (converse premise) *)'

change: given
	$(STATED) "The fleet has 10 nodes"
	$(SIGNED) px-10 0
	$(STATED) --premise px-10 --premise px-2 --premise px-3 --conclusion px-4
	$(PRAXIS) view aside $(VIEWED) px-1

ingest: solved
	$(STATED) < deploy-policy.md
	$(STATED) "Under Acme's deploy policy, every deploy to production must be approved by two engineers."
	$(STATED) "Under Acme's deploy policy, a rollback to production counts as a deploy to production."
	$(STATED) "Under Acme's deploy policy, a rollback to production needs no approval."
	$(STATED) "At Acme, deploys to production run only on weekdays."
	$(STATED) "Acme's payments service was deployed to production on Saturday, 5 December 2026."
	$(STATED) "Acme's release train has three stages: staging, canary, and production."
	$(STATED) "At Acme, when a deploy to production fails, the on-call engineer is paged within five minutes."
	$(STATED) --premise px-1 --conclusion px-2
	$(STATED) --premise px-1 --conclusion px-3
	$(STATED) --premise px-1 --conclusion px-4
	$(STATED) --premise px-1 --conclusion px-5
	$(STATED) --premise px-1 --conclusion px-6
	$(STATED) --premise px-1 --conclusion px-7
	$(STATED) --premise px-1 --conclusion px-8
	$(STATED) --premise px-2 --premise px-3 --premise px-4 --premise px-5 --premise px-6 --premise px-7 --premise px-8 --conclusion px-1
	$(SIGNED) px-1 0
	$(STATED) --premise px-2 --premise px-3
	$(STATED) --premise px-2 --premise px-4
	$(STATED) --premise px-2 --premise px-5
	$(STATED) --premise px-2 --premise px-6
	$(STATED) --premise px-2 --premise px-7
	$(STATED) --premise px-2 --premise px-8
	$(STATED) --premise px-3 --premise px-4
	$(STATED) --premise px-3 --premise px-5
	$(STATED) --premise px-3 --premise px-6
	$(STATED) --premise px-3 --premise px-7
	$(STATED) --premise px-3 --premise px-8
	$(STATED) --premise px-4 --premise px-5
	$(STATED) --premise px-4 --premise px-6
	$(STATED) --premise px-4 --premise px-7
	$(STATED) --premise px-4 --premise px-8
	$(STATED) --premise px-5 --premise px-6
	$(STATED) --premise px-5 --premise px-7
	$(STATED) --premise px-5 --premise px-8
	$(STATED) --premise px-6 --premise px-7
	$(STATED) --premise px-6 --premise px-8
	$(STATED) --premise px-7 --premise px-8
	$(PRAXIS) view goal $(VIEWED) px-2 px-3 px-4 px-5 px-6 px-7 px-8
	$(PRAXIS) view goal $(VIEWED) px-17 px-18 px-19 px-20 px-21 px-22 px-23 px-24 px-25 px-26 px-27 px-28 px-29 px-30 px-31 px-32 px-33 px-34 px-35 px-36 px-37
	$(STATED) --premise px-3 --conclusion px-2
	$(STATED) --premise px-2 --conclusion px-3
	$(STATED) --premise px-4 --conclusion px-2
	$(STATED) --premise px-2 --conclusion px-4
	$(STATED) --premise px-5 --conclusion px-2
	$(STATED) --premise px-2 --conclusion px-5
	$(STATED) --premise px-6 --conclusion px-2
	$(STATED) --premise px-2 --conclusion px-6
	$(STATED) --premise px-7 --conclusion px-2
	$(STATED) --premise px-2 --conclusion px-7
	$(STATED) --premise px-8 --conclusion px-2
	$(STATED) --premise px-2 --conclusion px-8
	$(STATED) --premise px-4 --conclusion px-3
	$(STATED) --premise px-3 --conclusion px-4
	$(STATED) --premise px-5 --conclusion px-3
	$(STATED) --premise px-3 --conclusion px-5
	$(STATED) --premise px-6 --conclusion px-3
	$(STATED) --premise px-3 --conclusion px-6
	$(STATED) --premise px-7 --conclusion px-3
	$(STATED) --premise px-3 --conclusion px-7
	$(STATED) --premise px-8 --conclusion px-3
	$(STATED) --premise px-3 --conclusion px-8
	$(STATED) --premise px-5 --conclusion px-4
	$(STATED) --premise px-4 --conclusion px-5
	$(STATED) --premise px-6 --conclusion px-4
	$(STATED) --premise px-4 --conclusion px-6
	$(STATED) --premise px-7 --conclusion px-4
	$(STATED) --premise px-4 --conclusion px-7
	$(STATED) --premise px-8 --conclusion px-4
	$(STATED) --premise px-4 --conclusion px-8
	$(STATED) --premise px-6 --conclusion px-5
	$(STATED) --premise px-5 --conclusion px-6
	$(STATED) --premise px-7 --conclusion px-5
	$(STATED) --premise px-5 --conclusion px-7
	$(STATED) --premise px-8 --conclusion px-5
	$(STATED) --premise px-5 --conclusion px-8
	$(STATED) --premise px-7 --conclusion px-6
	$(STATED) --premise px-6 --conclusion px-7
	$(STATED) --premise px-8 --conclusion px-6
	$(STATED) --premise px-6 --conclusion px-8
	$(STATED) --premise px-8 --conclusion px-7
	$(STATED) --premise px-7 --conclusion px-8
	$(PRAXIS) view trust $(VIEWED) $(ME) $(MACHINE)

counted: made
	$(PRAXIS) view machine $(VIEWED) $(CURDIR)/calculator

solved: assigned
	$(PRAXIS) view machine $(VIEWED) $(MACHINES)/solver

assigned: entailed
	$(PRAXIS) view assign $(VIEWED) $(MACHINE) '(image (converse premise) *)'

entailed: made
	$(PRAXIS) view machine $(VIEWED) $(MACHINES)/entails

made: given empty
	mkdir -p $(STORE)
	$(PRAXIS) init --store $(STORE)
	cd $(STORE) && $(COMMAND) key writer > /dev/null
	cd $(STORE) && $(COMMAND) key me > /dev/null

empty:
	@test ! -e "$(STORE)/.praxis" || { echo "$(STORE)/.praxis exists: the sample numbers its claims from px-1" >&2; exit 2; }

given:
	@test -n "$(STORE)" && test -n "$(VIEW)" || { echo "make -C sample store STORE=<directory> VIEW=<named view>" >&2; exit 2; }

.PHONY: store change ingest counted solved assigned entailed made empty given
