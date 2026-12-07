CARGO := cargo
MACHINES := command follows git oracle what-if
TAGS := $(HOME)/.config/praxis/tags

test:
	$(CARGO) nextest run --release --workspace

licenses:
	$(CARGO) deny --workspace check licenses

toolchain:
	@$(CARGO) -vV
	@$(CARGO) nextest --version
	@rustc -vV

target/release/praxis: .FORCE
	$(CARGO) build --release --locked --workspace

install: target/release/praxis
	@test -n "$(PREFIX)" || { echo "make install PREFIX=<directory>" >&2; exit 2; }
	mkdir -p $(PREFIX)/bin $(PREFIX)/libexec/praxis
	cp target/release/praxis $(PREFIX)/bin/praxis.tmp
	mv -f $(PREFIX)/bin/praxis.tmp $(PREFIX)/bin/praxis
	@for machine in $(MACHINES); do \
		installed=$(PREFIX)/libexec/praxis/$$machine; \
		old=$$(test -f $$installed && shasum -a 256 $$installed | cut -c1-64); \
		new=$$(shasum -a 256 target/release/$$machine | cut -c1-64); \
		cp target/release/$$machine $$installed.tmp && mv -f $$installed.tmp $$installed || exit 1; \
		echo "$$installed $$new"; \
		if test -n "$$old" && test "$$old" != "$$new" && test -d "$(TAGS)"; then \
			grep -rlx "machine $$old" "$(TAGS)" | while read -r tag; do \
				grep -qx "machine $$new" "$$tag" || { \
					echo "machine $$new" >> "$$tag" && \
					echo "the tag $${tag##*/} trusts $$machine $$new beside $$old"; \
				}; \
			done; \
		fi; \
	done

.FORCE:
.PHONY: test licenses toolchain install .FORCE
