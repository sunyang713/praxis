prefix = /usr/local
bindir = $(prefix)/bin
libexecdir = $(prefix)/libexec
datarootdir = $(prefix)/share
INSTALL = install -S
CARGO_HOME ?= $(HOME)/.cargo
SYSROOT := $(shell rustc --print sysroot)
CONFIG := --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$(CARGO_HOME)=/cargo\",\"--remap-path-prefix=$(SYSROOT)=/rustc\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$(CARGO_HOME)=/cargo -ffile-prefix-map=$(CURDIR)=/praxis\""
CARGO := cargo $(CONFIG)

programs = entails git-commit git-entails oracle smt-decides solver what-if level sudoku recalculate refute wardrobe

all: wui
	$(CARGO) build --release --locked --workspace $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')
	target/release/praxis help --roff > target/release/praxis.1
	mkdir -p target/libexec
	ln -sfn ../release target/libexec/praxis

wui:
	$(CARGO) --config profile.release.strip=false --config 'profile.release.opt-level="z"' --config profile.release.codegen-units=1 build --release --locked --package praxis-islands --target wasm32-unknown-unknown $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')
	$(CARGO) run --release --locked --package praxis-bind $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"') -- target/wasm32-unknown-unknown/release/praxis_islands.wasm target/wui

check: all
	test -d target/examples && test -z "$$(find examples $(addprefix target/release/,praxis $(programs)) -newer target/examples)" || { rm -rf target/examples && HOME="$(CURDIR)/target/examples" PATH="$(CURDIR)/target/release:$$PATH" examples/make target/examples && touch target/examples || { rm -rf target/examples && false; }; }
	cargo nextest run $(CONFIG) --release --workspace $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')
	$(CARGO) deny --workspace check licenses

SOURCE = https://github.com/sunyang713/praxis/blob/master

site: all
	rm -rf target/site target/examples
	target/release/site target/site $(SOURCE) docs/README.md docs/[0-9]*.md SPEC.md
	PATH="$(CURDIR)/target/release:$$PATH" examples/make target/examples
	target/release/praxis wui --site target/site/stores $(foreach store,$(sort $(patsubst examples/%/claims,target/examples/%,$(wildcard examples/*/claims))),--store $(store) --view $(store)/view)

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

.PHONY: all wui check site install installcheck uninstall clean
