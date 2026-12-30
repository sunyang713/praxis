prefix = /usr/local
bindir = $(prefix)/bin
libexecdir = $(prefix)/libexec
datarootdir = $(prefix)/share
INSTALL = install -S
WRAPPER = $(if $(sccache),--config 'build.rustc-wrapper="$(sccache)"')

programs = entails git-commit git-entails oracle smt-decides solver level
built = $(addprefix target/release/,$(programs))

stores = constitution drone drone-2 duck-rabbit fleet fleet-2 hypotheses hypotheses-2 parcel release schools schools-2 socrates spreadsheet spreadsheet-2 sudoku sudoku-2 tracker tracker-2 wardrobe wardrobe-2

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

target/pages: all . FORCE
	cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" --config profile.release.strip=false --config 'profile.release.opt-level="z"' --config profile.release.codegen-units=1 build --release --locked --package praxis-examples --bin examples-pages --target wasm32-unknown-unknown $(WRAPPER)
	cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" run --release --locked --package praxis-bind $(WRAPPER) -- target/wasm32-unknown-unknown/release/examples-pages.wasm target/pages
	cargo --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" rustc --release --locked --package praxis-examples --bin examples-wui $(WRAPPER) -- -C "link-arg=-Wl,-sectcreate,__DATA,__wui_js,$$PWD/target/pages/examples-pages.js" -C "link-arg=-Wl,-sectcreate,__DATA,__wui_wasm,$$PWD/target/pages/examples-pages_bg.wasm"
	cp target/release/examples-wui target/pages

check: all target/pages .
	cargo nextest run --config "target.'cfg(all())'.rustflags=[\"--remap-path-prefix=$$HOME=/home\"]" --config "env.CXXFLAGS=\"-ffile-prefix-map=$$HOME=/home\"" --release $(WRAPPER)
	cargo deny --workspace check licenses

site: target/site

target/site: all target/pages . FORCE
	rm -rf target/examples target/site
	mkdir -p target/examples
	for store in $(stores); do cp -R examples/$$store target/examples/$$store && (cd target/examples/$$store && PATH="$$OLDPWD/target/release:$$PATH" sh claims) && target/release/praxis verify --store target/examples/$$store || exit 1; done
	target/release/site target/site https://github.com/sunyang713/praxis/blob/master docs/README.md docs/[0-9]*.md SPEC.md
	mkdir -p target/site/logs
	for store in $(stores); do target/release/praxis log --store target/examples/$$store > target/site/logs/$$store.txt || exit 1; done
	mkdir -p target/site/sources/constitution target/site/sources/drone target/site/sources/drone-2 target/site/sources/duck-rabbit target/site/sources/fleet target/site/sources/fleet-2 target/site/sources/hypotheses target/site/sources/hypotheses-2 target/site/sources/parcel target/site/sources/release target/site/sources/schools target/site/sources/schools-2 target/site/sources/socrates target/site/sources/spreadsheet target/site/sources/spreadsheet-2 target/site/sources/sudoku target/site/sources/sudoku-2 target/site/sources/tracker target/site/sources/tracker-2 target/site/sources/wardrobe target/site/sources/wardrobe-2
	cp examples/constitution/claims target/site/sources/constitution/claims.txt && cp examples/drone/claims target/site/sources/drone/claims.txt && cp examples/drone-2/claims target/site/sources/drone-2/claims.txt && cp examples/duck-rabbit/claims target/site/sources/duck-rabbit/claims.txt && cp examples/fleet/claims target/site/sources/fleet/claims.txt && cp examples/fleet-2/claims target/site/sources/fleet-2/claims.txt && cp examples/hypotheses/claims target/site/sources/hypotheses/claims.txt && cp examples/hypotheses-2/claims target/site/sources/hypotheses-2/claims.txt && cp examples/parcel/claims target/site/sources/parcel/claims.txt && cp examples/release/claims target/site/sources/release/claims.txt && cp examples/schools/claims target/site/sources/schools/claims.txt && cp examples/schools-2/claims target/site/sources/schools-2/claims.txt && cp examples/socrates/claims target/site/sources/socrates/claims.txt && cp examples/spreadsheet/claims target/site/sources/spreadsheet/claims.txt && cp examples/spreadsheet-2/claims target/site/sources/spreadsheet-2/claims.txt && cp examples/sudoku/claims target/site/sources/sudoku/claims.txt && cp examples/sudoku-2/claims target/site/sources/sudoku-2/claims.txt && cp examples/tracker/claims target/site/sources/tracker/claims.txt && cp examples/tracker-2/claims target/site/sources/tracker-2/claims.txt && cp examples/wardrobe/claims target/site/sources/wardrobe/claims.txt && cp examples/wardrobe-2/claims target/site/sources/wardrobe-2/claims.txt
	cp examples/hypotheses/strategy.py target/site/sources/hypotheses/strategy.py.txt && cp examples/spreadsheet/strategy.py target/site/sources/spreadsheet/strategy.py.txt && cp examples/sudoku/strategy.py target/site/sources/sudoku/strategy.py.txt && cp examples/wardrobe/strategy.py target/site/sources/wardrobe/strategy.py.txt
	target/pages/examples-wui --site target/site/stores --store target/examples/constitution --store target/examples/drone --store target/examples/drone-2 --store target/examples/duck-rabbit --store target/examples/fleet --store target/examples/fleet-2 --store target/examples/hypotheses --store target/examples/hypotheses-2 --store target/examples/parcel --store target/examples/release --store target/examples/schools --store target/examples/schools-2 --store target/examples/socrates --store target/examples/spreadsheet --store target/examples/spreadsheet-2 --store target/examples/sudoku --store target/examples/sudoku-2 --store target/examples/tracker --store target/examples/tracker-2 --store target/examples/wardrobe --store target/examples/wardrobe-2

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
