prefix = /usr/local
bindir = $(prefix)/bin
libexecdir = $(prefix)/libexec
datarootdir = $(prefix)/share
INSTALL = install -S
CARGO_HOME ?= $(HOME)/.cargo
SYSROOT := $(shell rustc --print sysroot)
CARGO := cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$(CARGO_HOME)=/cargo\",\"--remap-path-prefix=$(SYSROOT)=/rustc\"]"

GATE_TARGETS := check
check.reads := .

all: wui
	$(CARGO) build --release --locked --workspace
	target/release/praxis help --roff > target/release/praxis.1

wui:
	$(CARGO) --config profile.release.strip=false build --release --locked --package praxis-islands --features hydrate --target wasm32-unknown-unknown
	$(CARGO) run --release --locked --package praxis-bind -- target/wasm32-unknown-unknown/release/praxis_islands.wasm target/wui

check: all
	$(CARGO) nextest run --release --workspace
	$(CARGO) deny --workspace check licenses

SOURCE = https://github.com/sunyang713/praxis/blob/master

site: all
	@test -n "$(STORES)" && test -n "$(VIEW)" || { echo "make site STORES='<store's directory>...' VIEW=<view's file>" >&2; exit 2; }
	rm -rf target/site
	target/release/site target/site $(SOURCE) docs/README.md docs/[0-9]*.md SPEC.md
	target/release/praxis wui --site target/site/stores --view $(VIEW) $(addprefix --store ,$(STORES))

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

.PHONY: all wui check site install uninstall clean toolchain
