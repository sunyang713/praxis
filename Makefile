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
	cargo nextest run $(CONFIG) --release --workspace $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')
	$(CARGO) deny --workspace check licenses

SOURCE = https://github.com/sunyang713/praxis/blob/master

stores = $(sort $(patsubst examples/%/claims,target/examples/%,$(wildcard examples/*/claims)))

demo: all
	rm -rf target/site
	target/release/site target/site $(SOURCE) docs/README.md docs/[0-9]*.md SPEC.md
	$(MAKE) $(stores)
	target/release/praxis wui --site target/site/stores $(foreach store,$(stores),--store $(store) --view $(store)/view)

target/examples/key target/examples/other:
	mkdir -p $(@D)
	rm -f $@ $@.pub
	ssh-keygen -q -t ed25519 -N '' -C '' -f $@

define example
$(1): examples/$(2)/claims examples/make target/release/praxis target/examples/key target/examples/other $(sort $(foreach machine,$(shell awk '/^(run|name) /{print $$2} /^strategy /{print $$2; print $$3}' examples/$(2)/claims),$(if $(findstring /,$(machine)),examples/$(2)/$(machine),$(filter $(addprefix target/release/,$(programs)),target/release/$(machine)))))
	rm -rf $$@
	examples/make target/release/praxis target/examples $(2) || { rm -rf $$@ && false; }
endef

$(foreach store,$(stores),$(eval $(call example,$(store),$(notdir $(store)))))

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
