N := 5
CASES := $(sort $(wildcard proved/*.txt not-proved/*.txt))

run:
	@test -n "$(MACHINES)" || { echo "make run MACHINES='<a machine's path> …' [N=5]" >&2; exit 2; }
	@printf '| Case |'; for m in $(MACHINES); do printf ' %s, right of $(N) |' "$$(basename $$m)"; done; printf '\n|---|'
	@for m in $(MACHINES); do printf -- '---|'; done; printf '\n'
	@for c in $(CASES); do \
		printf '| %s |' "$${c%.txt}"; \
		for m in $(MACHINES); do \
			right=0; none=0; \
			for i in $$(seq $(N)); do \
				LC_ALL=C awk -f context.awk "$$c" | "$$m" > /dev/null 2>&1; \
				case "$${c%%/*} $$?" in \
					"proved 0" | "not-proved 1") right=$$((right + 1)) ;; \
					"proved 1" | "not-proved 0") ;; \
					*) none=$$((none + 1)) ;; \
				esac; \
			done; \
			if [ $$none -eq 0 ]; then printf ' %s |' $$right; else printf ' %s, %s no sign |' $$right $$none; fi; \
		done; \
		printf '\n'; \
	done

context:
	@LC_ALL=C awk -f context.awk $(CASE)

trace:
	@LC_ALL=C awk -f context.awk $(CASE) | $(MACHINE); echo "exit $$?"

.PHONY: run context trace
