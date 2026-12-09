CARGO_HOME ?= $(HOME)/.cargo
CARGO := cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$(CARGO_HOME)=/cargo\"]"
MACHINES := entails git-commit git-entails oracle solver what-if

test:
	$(CARGO) build --release --locked --workspace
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
	mkdir -p $(PREFIX)/bin $(PREFIX)/libexec/praxis $(PREFIX)/share/praxis/git $(PREFIX)/share/man/man1
	cp target/release/praxis $(PREFIX)/bin/praxis.tmp
	mv -f $(PREFIX)/bin/praxis.tmp $(PREFIX)/bin/praxis
	target/release/praxis help --roff > $(PREFIX)/share/man/man1/praxis.1.tmp
	mv -f $(PREFIX)/share/man/man1/praxis.1.tmp $(PREFIX)/share/man/man1/praxis.1
	cp machines/git/reference-transaction $(PREFIX)/share/praxis/git/reference-transaction.tmp
	mv -f $(PREFIX)/share/praxis/git/reference-transaction.tmp $(PREFIX)/share/praxis/git/reference-transaction
	for machine in $(MACHINES); do \
		cp target/release/$$machine $(PREFIX)/libexec/praxis/$$machine.tmp && \
		mv -f $(PREFIX)/libexec/praxis/$$machine.tmp $(PREFIX)/libexec/praxis/$$machine || exit 1; \
	done

.FORCE:
.PHONY: test licenses toolchain install .FORCE
