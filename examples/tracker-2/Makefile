PRAXIS := praxis
planner = $(shell $(PRAXIS) key --public planner)
tom = $(shell $(PRAXIS) key --public tom)
mira = $(shell $(PRAXIS) key --public mira)
tests = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/tests)) .praxis/views/default))
release = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/release)) .praxis/views/default))
laptop = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/bench-laptop)) .praxis/views/default))
ci = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/bench-ci)) .praxis/views/default))

store: programs
	printf "; tally 2.0 is on the package index, with signed binaries for Linux and macOS.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"tally 2.0 release\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; tally 2.0 reads CSV files whose quoted fields hold newlines.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"csv parser\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; tally's test suite passes at the commit tagged v2.0.0-rc1.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"tests at rc1\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; tally 2.0 sums a 1 GB CSV file in under 4 seconds on the reference machine.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"speed\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Signed Linux binaries of tally 2.0 are built for x86-64 and arm64.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"linux binaries\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Signed macOS binaries of tally 2.0 are built for arm64.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"macos binaries\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The changelog lists every change from tally 1.9 to 2.0.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"changelog\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Mira approves tally 2.0 for release.\n\
	(declare-fun approved (String) Bool)\n\
	(assert (= (approved \"tally 2.0 release\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-2 --conclusion px-3
	$(PRAXIS) claim --key planner --premise px-3 --conclusion px-5
	$(PRAXIS) claim --key planner --premise px-3 --conclusion px-6
	$(PRAXIS) claim --key planner --premise px-3 --premise px-4 --premise px-7 --conclusion px-8
	$(PRAXIS) claim --key planner --premise px-5 --premise px-6 --premise px-8 --conclusion px-1
	$(PRAXIS) view goal px-1
	$(PRAXIS) sign --key tom px-2 0
	$(PRAXIS) view trust --name "the test suite" $(tests)
	$(PRAXIS) view assign $(tests) '(union px-9 px-22)'
	$(PRAXIS) work px-9
	$(PRAXIS) view trust --name "the release job" $(release)
	$(PRAXIS) view assign $(release) px-10
	$(PRAXIS) work px-10
	$(PRAXIS) view trust --name "the benchmark on Mira's laptop" $(laptop)
	$(PRAXIS) view assign $(laptop) px-4
	$(PRAXIS) work px-4
	$(PRAXIS) view trust --name "the benchmark in CI" $(ci)
	$(PRAXIS) view assign $(ci) px-4
	$(PRAXIS) work px-4
	printf "; Apple's notary service accepts the macOS binaries of tally 2.0.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"notarization\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The team's Apple developer certificate is valid through March 2027.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"apple certificate\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-3 --premise px-14 --conclusion px-6
	$(PRAXIS) claim --key planner --premise px-15 --conclusion px-14
	$(PRAXIS) view aside px-11
	printf "; The guide to moving from tally 1.x to 2.0 is published on tally.dev.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"migration guide\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The migration guide lists each flag that tally 2.0 renames or removes.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"breaking changes\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Every example in the migration guide runs under tally 2.0.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"guide examples\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Tom approves the migration guide for publication.\n\
	(declare-fun approved (String) Bool)\n\
	(assert (= (approved \"migration guide\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-19 --conclusion px-20
	$(PRAXIS) claim --key planner --premise px-19 --premise px-20 --conclusion px-21
	$(PRAXIS) claim --key planner --premise px-1 --premise px-21 --conclusion px-18
	$(PRAXIS) view goal px-18
	$(PRAXIS) sign --key mira px-19 0
	$(PRAXIS) work px-22
	printf "; tally.dev's front page announces tally 2.0.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"front page\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-1 --conclusion px-25
	printf "; The install page on tally.dev names the tally 2.0 packages.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"install page\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-5 --premise px-6 --conclusion px-27
	$(PRAXIS) view trust $(planner) $(mira) $(tom) $(tests) $(release) $(laptop) $(ci)
	$(PRAXIS) view trust --name "the planner of the release" $(planner)
	$(PRAXIS) view trust --name "Mira" $(mira)
	$(PRAXIS) view trust --name "Tom" $(tom)
	$(PRAXIS) view trust --view sources --name "Mira" $(mira)
	$(PRAXIS) view trust --view sources --name "Tom" $(tom)
	$(PRAXIS) view trust --view sources --name "the test suite" $(tests)
	$(PRAXIS) view trust --view sources --name "the release job" $(release)
	$(PRAXIS) view trust --view sources --name "the benchmark on Mira's laptop" $(laptop)
	$(PRAXIS) view trust --view sources --name "the benchmark in CI" $(ci)
	$(PRAXIS) view goal --view sources px-1 px-18
	$(PRAXIS) view aside --view sources px-11

programs: keys
	$(PRAXIS) view machine machines/tests
	$(PRAXIS) view machine machines/release
	$(PRAXIS) view machine machines/bench-laptop
	$(PRAXIS) view machine machines/bench-ci

keys:
	$(PRAXIS) init
	$(PRAXIS) key planner
	$(PRAXIS) key tom
	$(PRAXIS) key mira

.PHONY: store programs keys
