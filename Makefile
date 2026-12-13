prefix = /usr/local
bindir = $(prefix)/bin
libexecdir = $(prefix)/libexec
datarootdir = $(prefix)/share
INSTALL = install -S
CARGO_HOME ?= $(HOME)/.cargo
CARGO := cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$(CARGO_HOME)=/cargo\"]"

wui:
	$(CARGO) --config profile.release.strip=false build --release --locked --package praxis-islands --features hydrate --target wasm32-unknown-unknown
	$(CARGO) run --release --locked --package praxis-bind -- target/wasm32-unknown-unknown/release/praxis_islands.wasm target/wui

all: wui
	$(CARGO) build --release --locked --workspace
	target/release/praxis help --roff > target/release/praxis.1
	$(CARGO) nextest run --release --workspace
	$(CARGO) deny --workspace check licenses

check: all

install: all
	mkdir -p $(DESTDIR)$(bindir) $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis/git $(DESTDIR)$(datarootdir)/man/man1
	$(INSTALL) target/release/entails target/release/git-commit target/release/git-entails target/release/oracle target/release/solver target/release/what-if target/release/level target/release/propagate-claim target/release/propagate-revise $(DESTDIR)$(libexecdir)/praxis
	$(INSTALL) machines/git/reference-transaction $(DESTDIR)$(datarootdir)/praxis/git/reference-transaction
	$(INSTALL) -m 644 target/release/praxis.1 $(DESTDIR)$(datarootdir)/man/man1/praxis.1
	$(INSTALL) target/release/praxis $(DESTDIR)$(bindir)/praxis

uninstall:
	rm -f $(DESTDIR)$(bindir)/praxis $(DESTDIR)$(datarootdir)/man/man1/praxis.1
	rm -rf $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis

clean:
	cargo clean

toolchain:
	@$(CARGO) -vV
	@$(CARGO) nextest --version
	@rustc -vV

.PHONY: all check install uninstall clean toolchain
