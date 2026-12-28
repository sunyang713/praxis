prefix = /usr/local
bindir = $(prefix)/bin
libexecdir = $(prefix)/libexec
datarootdir = $(prefix)/share
INSTALL = install -S
WRAPPER = $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')

programs = entails git-commit git-entails oracle smt-decides solver level
built = $(addprefix target/release/,$(programs))

stores = constitution drone drone-2 duck-rabbit fleet fleet-2 guards hypotheses hypotheses-2 release schools schools-2 socrates spreadsheet spreadsheet-2 sudoku sudoku-2 tracker tracker-2 wardrobe wardrobe-2

FORCE:

all: target/release target/wui target/libexec/praxis

target/release: . target/wui FORCE
	cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" build --release --locked $(WRAPPER)
	target/release/praxis help --roff > target/release/praxis.1

target/wui: . FORCE
	cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" --config profile.release.strip=false --config 'profile.release.opt-level="z"' --config profile.release.codegen-units=1 build --release --locked --package praxis-islands --target wasm32-unknown-unknown $(WRAPPER)
	cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" run --release --locked --package praxis-bind $(WRAPPER) -- target/wasm32-unknown-unknown/release/praxis_islands.wasm target/wui

target/libexec/praxis: target/release FORCE
	rm -rf target/libexec/praxis
	mkdir -p target/libexec/praxis
	cp $(built) target/libexec/praxis

check: all .
	cargo nextest run --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" --release $(WRAPPER)
	cargo deny --workspace check licenses

site: target/site

target/site: all . FORCE
	cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" build --release --locked --package praxis-examples $(WRAPPER)
	cp target/release/recalculate target/release/refute target/release/wardrobe target/libexec/praxis
	rm -rf target/examples target/site
	mkdir -p target/examples
	for store in $(stores); do cp -R examples/$$store target/examples/$$store && (cd target/examples/$$store && PATH="$$OLDPWD/target/release:$$PATH" sh claims) && target/release/praxis verify --store target/examples/$$store || exit 1; done
	target/release/site target/site https://github.com/sunyang713/praxis/blob/master docs/README.md docs/[0-9]*.md SPEC.md
	mkdir -p target/site/logs
	for store in $(stores); do target/release/praxis log --store target/examples/$$store > target/site/logs/$$store.txt || exit 1; done
	target/release/praxis wui --site target/site/stores $$(printf ' --store target/examples/%s' $(stores))

install: $(DESTDIR)$(prefix)

$(DESTDIR)$(prefix): all skills machines FORCE
	mkdir -p $(DESTDIR)$(bindir) $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis/git $(DESTDIR)$(datarootdir)/man/man1 $(DESTDIR)$(prefix)/.claude
	$(INSTALL) $(built) $(DESTDIR)$(libexecdir)/praxis
	$(INSTALL) machines/git/reference-transaction $(DESTDIR)$(datarootdir)/praxis/git/reference-transaction
	cp -R skills $(DESTDIR)$(datarootdir)/praxis
	cp -R skills $(DESTDIR)$(prefix)/.claude
	$(INSTALL) -m 644 target/release/praxis.1 $(DESTDIR)$(datarootdir)/man/man1/praxis.1
	$(INSTALL) target/release/praxis $(DESTDIR)$(bindir)/praxis

installcheck: $(DESTDIR)$(prefix)
	$(DESTDIR)$(bindir)/praxis help > /dev/null
	for program in $(programs); do test -x $(DESTDIR)$(libexecdir)/praxis/$$program || exit 1; done
	test -f $(DESTDIR)$(datarootdir)/man/man1/praxis.1

uninstall:
	rm -f $(DESTDIR)$(bindir)/praxis $(DESTDIR)$(datarootdir)/man/man1/praxis.1
	rm -rf $(DESTDIR)$(libexecdir)/praxis $(DESTDIR)$(datarootdir)/praxis

clean:
	cargo clean

.PHONY: FORCE all check site install installcheck uninstall clean
