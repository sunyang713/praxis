prefix = /usr/local
bindir = $(prefix)/bin
libexecdir = $(prefix)/libexec
datarootdir = $(prefix)/share
INSTALL = install -S
CARGO_HOME ?= $(HOME)/.cargo
SYSROOT := $(shell rustc --print sysroot)
CONFIG := --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$(CARGO_HOME)=/cargo\",\"--remap-path-prefix=$(SYSROOT)=/rustc\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$(CARGO_HOME)=/cargo -ffile-prefix-map=$(CURDIR)=/praxis\""
CARGO := cargo $(CONFIG)

programs = entails git-commit git-entails oracle smt-decides solver level sudoku recalculate refute wardrobe

all: wui
	$(CARGO) build --release --locked --workspace $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')
	target/release/praxis help --roff > target/release/praxis.1
	mkdir -p target/libexec
	ln -sfn ../release target/libexec/praxis

wui:
	$(CARGO) --config profile.release.strip=false --config 'profile.release.opt-level="z"' --config profile.release.codegen-units=1 build --release --locked --package praxis-islands --target wasm32-unknown-unknown $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')
	$(CARGO) run --release --locked --package praxis-bind $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"') -- target/wasm32-unknown-unknown/release/praxis_islands.wasm target/wui

check: all
	cargo nextest run $(CONFIG) --release --workspace $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')
	$(CARGO) deny --workspace check licenses
	rm -rf target/examples
	$(MAKE) $(stores)
	$(MAKE) $(logs)

SOURCE = https://github.com/sunyang713/praxis/blob/master

stores = $(sort $(patsubst examples/%/Makefile,target/examples/%,$(wildcard examples/*/Makefile)) $(addprefix target/examples/,picnic decision dinner constitution music tracker tracker-2 hypotheses-2 schools-2 schools fleet-2 drone drone-2 fleet))

demo: all
	rm -rf target/site
	target/release/site target/site $(SOURCE) docs/README.md docs/[0-9]*.md SPEC.md
	$(MAKE) $(stores)
	target/release/praxis wui --site target/site/stores $(foreach store,$(stores),--store $(store))
	$(MAKE) $(logs)

logs = $(patsubst target/examples/%,target/site/logs/%.txt,$(stores))

target/site/logs/%.txt: target/examples/%
	mkdir -p target/site/logs
	target/release/praxis log --store target/examples/$* > $@

target/examples/%: examples/%/claims $(addprefix target/release/,praxis $(programs))
	rm -rf $@ $@.part
	mkdir -p target/examples
	cp -R examples/$* $@.part
	cd $@.part && PATH="$(CURDIR)/target/release:$$PATH" sh claims
	target/release/praxis verify --store $@.part
	mv $@.part $@

target/examples/%: examples/%/Makefile $(addprefix target/release/,praxis $(programs))
	rm -rf $@ $@.part
	mkdir -p target/examples
	cp -R examples/$* $@.part
	$(MAKE) -C $@.part PRAXIS=$(CURDIR)/target/release/praxis
	target/release/praxis verify --store $@.part
	mv $@.part $@

install: all
	mkdir -p $(DESTDIR)$(bindir) $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis/git $(DESTDIR)$(datarootdir)/man/man1 $(DESTDIR)$(prefix)/.claude
	$(INSTALL) $(addprefix target/release/,$(programs)) $(DESTDIR)$(libexecdir)/praxis
	$(INSTALL) machines/git/reference-transaction $(DESTDIR)$(datarootdir)/praxis/git/reference-transaction
	cp -R skills $(DESTDIR)$(datarootdir)/praxis
	cp -R skills $(DESTDIR)$(prefix)/.claude
	$(INSTALL) -m 644 target/release/praxis.1 $(DESTDIR)$(datarootdir)/man/man1/praxis.1
	$(INSTALL) target/release/praxis $(DESTDIR)$(bindir)/praxis

installcheck:
	$(DESTDIR)$(bindir)/praxis help > /dev/null
	$(foreach program,$(programs),test -x $(DESTDIR)$(libexecdir)/praxis/$(program) &&) test -f $(DESTDIR)$(datarootdir)/man/man1/praxis.1

uninstall:
	rm -f $(DESTDIR)$(bindir)/praxis $(DESTDIR)$(datarootdir)/man/man1/praxis.1
	rm -rf $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis

clean:
	cargo clean

.PHONY: all wui check demo install installcheck uninstall clean
