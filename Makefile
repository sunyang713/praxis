prefix = /usr/local
bindir = $(prefix)/bin
libexecdir = $(prefix)/libexec
datarootdir = $(prefix)/share
INSTALL = install -S
CARGO_HOME ?= $(HOME)/.cargo
SYSROOT := $(shell rustc --print sysroot)
CARGO := cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$(CARGO_HOME)=/cargo\",\"--remap-path-prefix=$(SYSROOT)=/rustc\"]"

programs = entails git-commit git-entails oracle solver what-if level propagate-claim propagate-revise

GATE_TARGETS := check stage
GATE_STAGE := stage
check.reads := .
check.writes := target/release/praxis target/release/praxis.1 $(addprefix target/release/,$(programs))
stage.reads := Makefile machines skills
stage.writes := target/stage
stage.needs := check

all: wui
	$(CARGO) build --release --locked --workspace
	target/release/praxis help --roff > target/release/praxis.1

wui:
	$(CARGO) --config profile.release.strip=false --config 'profile.release.opt-level="z"' --config profile.release.codegen-units=1 build --release --locked --package praxis-islands --features hydrate --target wasm32-unknown-unknown
	$(CARGO) run --release --locked --package praxis-bind -- target/wasm32-unknown-unknown/release/praxis_islands.wasm target/wui

check: all
	$(CARGO) nextest run --release --workspace
	$(CARGO) deny --workspace check licenses

SOURCE = https://github.com/sunyang713/praxis/blob/master

site: all
	@test -n "$(STORES)" && test -n "$(VIEW)" || { echo "make site STORES='<store's directory>...' VIEW=<view's file> [THEMES='<theme>=<store's directory>...']" >&2; exit 2; }
	rm -rf target/site
	target/release/site target/site $(SOURCE) docs/README.md docs/[0-9]*.md SPEC.md
	target/release/praxis wui --site target/site/stores --view $(VIEW) $(addprefix --store ,$(STORES)) $(addprefix --theme ,$(THEMES))

define install-files
mkdir -p $(DESTDIR)$(bindir) $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis/git $(DESTDIR)$(datarootdir)/man/man1
$(INSTALL) $(addprefix target/release/,$(programs)) $(DESTDIR)$(libexecdir)/praxis
$(INSTALL) machines/git/reference-transaction $(DESTDIR)$(datarootdir)/praxis/git/reference-transaction
cp -R skills $(DESTDIR)$(datarootdir)/praxis
$(INSTALL) -m 644 target/release/praxis.1 $(DESTDIR)$(datarootdir)/man/man1/praxis.1
$(INSTALL) target/release/praxis $(DESTDIR)$(bindir)/praxis
endef

install: all
	$(install-files)

stage: override DESTDIR = $(CURDIR)/target/stage
stage: override prefix = $(HOME)/workspace
stage:
	rm -rf $(DESTDIR)
	$(install-files)
	mkdir -p $(DESTDIR)$(prefix)/.claude
	cp -R skills $(DESTDIR)$(prefix)/.claude

uninstall:
	rm -f $(DESTDIR)$(bindir)/praxis $(DESTDIR)$(datarootdir)/man/man1/praxis.1
	rm -rf $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis

clean:
	cargo clean

toolchain:
	@$(CARGO) -vV
	@$(CARGO) nextest --version
	@rustc -vV

.PHONY: all wui check site install stage uninstall clean toolchain
