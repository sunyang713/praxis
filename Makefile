CARGO := cargo

test:
	$(CARGO) nextest run --release --workspace

toolchain:
	@$(CARGO) -vV
	@$(CARGO) nextest --version
	@rustc -vV

target/release/praxis: .FORCE
	$(CARGO) build --release --locked

install: target/release/praxis
	@test -n "$(PREFIX)" || { echo "make install PREFIX=<directory>" >&2; exit 2; }
	mkdir -p $(PREFIX)/bin
	cp target/release/praxis $(PREFIX)/bin/praxis.tmp
	mv -f $(PREFIX)/bin/praxis.tmp $(PREFIX)/bin/praxis

.FORCE:
.PHONY: test toolchain install .FORCE
