CARGO := cargo
MACHINES := command follows git oracle what-if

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
	mkdir -p $(PREFIX)/bin $(PREFIX)/libexec/praxis $(PREFIX)/share/praxis/git
	cp target/release/praxis $(PREFIX)/bin/praxis.tmp
	mv -f $(PREFIX)/bin/praxis.tmp $(PREFIX)/bin/praxis
	cp machines/git/reference-transaction $(PREFIX)/share/praxis/git/reference-transaction.tmp
	mv -f $(PREFIX)/share/praxis/git/reference-transaction.tmp $(PREFIX)/share/praxis/git/reference-transaction
	for machine in $(MACHINES); do \
		cp target/release/$$machine $(PREFIX)/libexec/praxis/$$machine.tmp && \
		mv -f $(PREFIX)/libexec/praxis/$$machine.tmp $(PREFIX)/libexec/praxis/$$machine || exit 1; \
	done

.FORCE:
.PHONY: test licenses toolchain install .FORCE
