PRAXIS := praxis
planner = $(shell $(PRAXIS) key --public planner)
ana = $(shell $(PRAXIS) key --public ana)
ben = $(shell $(PRAXIS) key --public ben)
reader = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/reader)) .praxis/views/default))
feed = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/feed-check)) .praxis/views/default))
site = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/site-check)) .praxis/views/default))
publish = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/publish)) .praxis/views/default))

store: programs
	printf "; The team blog is live at blog.example.org with its first three posts.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"blog launch\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The blog's domain, blog.example.org, points at the web host.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"domain\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The blog uses the default theme of its site generator.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"default theme\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The blog's first three posts are published.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"first three posts\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The blog's site passes its checks.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"site checks\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-2 --premise px-3 --premise px-4 --premise px-5 --conclusion px-1
	printf "; The post 'Why we write claims' is published on the blog.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"claims post\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The post 'A week with the work page' is published on the blog.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"work page post\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The post 'Contradictions in our deploy docs' is published on the blog.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"deploy docs post\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-7 --premise px-8 --premise px-9 --conclusion px-4
	printf "; The blog's feed, blog.example.org/feed.xml, is well-formed XML.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"feed\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The blog's home page links to its feed.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"feed link\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The blog's home page has a title.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"home page title\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-11 --premise px-12 --premise px-13 --conclusion px-5
	$(PRAXIS) view goal px-1
	$(PRAXIS) view trust --name "the plan's reader" $(reader)
	$(PRAXIS) view assign $(reader) '(union (union (union px-10 px-14) px-38) px-47)'
	$(PRAXIS) work px-10 px-14
	$(PRAXIS) sign --key ana px-2 0
	$(PRAXIS) sign --key ana px-3 0
	printf "; Ana's draft of 'Why we write claims' is finished.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"claims draft\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Ben's draft of 'A week with the work page' is finished.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"work page draft\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Ana's draft of 'Contradictions in our deploy docs' is finished.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"deploy docs draft\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Ben approves 'Why we write claims' for publication.\n\
	(declare-fun approved (String) Bool)\n\
	(assert (= (approved \"claims post\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Ana approves 'A week with the work page' for publication.\n\
	(declare-fun approved (String) Bool)\n\
	(assert (= (approved \"work page post\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Ben approves 'Contradictions in our deploy docs' for publication.\n\
	(declare-fun approved (String) Bool)\n\
	(assert (= (approved \"deploy docs post\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-15 --conclusion px-18
	$(PRAXIS) claim --key planner --premise px-16 --conclusion px-19
	$(PRAXIS) claim --key planner --premise px-17 --conclusion px-20
	$(PRAXIS) claim --key planner --premise px-18 --conclusion px-7
	$(PRAXIS) claim --key planner --premise px-19 --conclusion px-8
	$(PRAXIS) claim --key planner --premise px-20 --conclusion px-9
	$(PRAXIS) sign --key ana px-15 0
	$(PRAXIS) view trust --name "the feed validator" $(feed)
	$(PRAXIS) view assign $(feed) px-11
	$(PRAXIS) work px-11
	$(PRAXIS) view trust --name "the site's check" $(site)
	$(PRAXIS) view assign $(site) '(union px-12 px-13)'
	$(PRAXIS) work px-12 px-13
	printf "; The deploy docs live on docs.example.org, and the wiki's deploy page points there.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"docs move\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; docs.example.org serves the docs folder of the team's repository.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"docs site\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The rollback page is ported from the wiki to docs.example.org.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"rollback page\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The release page is ported from the wiki to docs.example.org.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"release page\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The on-call page is ported from the wiki to docs.example.org.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"on-call page\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The on-call lead approves the on-call page as ported.\n\
	(declare-fun approved (String) Bool)\n\
	(assert (= (approved \"on-call page\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; Every link in the ported deploy pages resolves.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"links\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The wiki's deploy page points to docs.example.org.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"wiki pointer\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-31 --conclusion px-32
	$(PRAXIS) claim --key planner --premise px-29 --premise px-30 --premise px-31 --conclusion px-33
	$(PRAXIS) claim --key planner --premise px-32 --premise px-33 --conclusion px-34
	$(PRAXIS) claim --key planner --premise px-28 --premise px-33 --premise px-34 --conclusion px-27
	$(PRAXIS) view goal px-27
	$(PRAXIS) work px-38
	$(PRAXIS) sign --key ben px-28 0
	$(PRAXIS) sign --key ben px-29 0
	$(PRAXIS) sign --key ben px-21 0
	$(PRAXIS) view trust --name "the publish job" $(publish)
	$(PRAXIS) view assign $(publish) px-24
	$(PRAXIS) work px-24
	$(PRAXIS) sign --key ben px-16 0
	printf "; The blog uses the company's own theme, in its colours.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"company theme\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The company's brand colours are exported as CSS custom properties.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"brand colours\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-40 --conclusion px-39
	$(PRAXIS) claim --key planner --premise px-2 --premise px-39 --premise px-4 --premise px-5 --conclusion px-1
	$(PRAXIS) view aside px-3 px-6
	$(PRAXIS) sign --key ben px-30 0
	$(PRAXIS) claim --key planner "The team blog launches on Friday, 18 December 2026."
	$(PRAXIS) claim --key planner "Ana, who wrote 'Contradictions in our deploy docs', is on leave from 7 December 2026 to 4 January 2027 and reviews no post while she is on leave."
	$(PRAXIS) claim --key planner "Each post on the blog is reviewed by its author in the week before it is published."
	$(PRAXIS) claim --key planner "All three of the blog's first posts, 'Contradictions in our deploy docs' among them, are published on the day the blog launches."
	$(PRAXIS) claim --key planner --premise px-43 --premise px-44 --premise px-45 --premise px-46
	$(PRAXIS) sign --key ana px-43 0
	$(PRAXIS) sign --key ana px-44 0
	$(PRAXIS) sign --key ana px-46 0
	$(PRAXIS) sign --key ben px-45 0
	$(PRAXIS) work px-47
	printf "; The first issue of the team's newsletter reaches its subscribers on 14 January 2027.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"first issue\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The newsletter's list at newsletter.example.org takes signups.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"mailing list\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The blog's footer has a signup form for the newsletter.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"signup form\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The company's counsel approves the newsletter's privacy note.\n\
	(declare-fun approved (String) Bool)\n\
	(assert (= (approved \"privacy note\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; The first issue's draft, which introduces the blog's first three posts, is finished.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"issue draft\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	printf "; A test of the first issue reaches the team's own inboxes, and no inbox files it as spam.\n\
	(declare-fun done (String) Bool)\n\
	(assert (= (done \"test send\") true))" > statement.smt2 && $(PRAXIS) claim --key planner < statement.smt2
	$(PRAXIS) claim --key planner --premise px-49 --conclusion px-50
	$(PRAXIS) claim --key planner --premise px-4 --conclusion px-52
	$(PRAXIS) claim --key planner --premise px-49 --premise px-52 --conclusion px-53
	$(PRAXIS) claim --key planner --premise px-49 --premise px-50 --premise px-51 --premise px-53 --conclusion px-48
	$(PRAXIS) view goal px-48
	$(PRAXIS) sign --key ben px-49 0
	$(PRAXIS) sign --key ben px-40 0
	$(PRAXIS) sign --key ana px-41 0
	$(PRAXIS) sign --key ben px-31 0
	$(PRAXIS) sign --key ana px-22 0
	$(PRAXIS) view trust $(planner) $(ana) $(ben) $(reader) $(feed) $(site) $(publish)
	$(PRAXIS) view trust --name "the planner of the projects" $(planner)
	$(PRAXIS) view trust --name "Ana" $(ana)
	$(PRAXIS) view trust --name "Ben" $(ben)
	$(PRAXIS) view trust --view sources --name "Ana" $(ana)
	$(PRAXIS) view trust --view sources --name "Ben" $(ben)
	$(PRAXIS) view trust --view sources --name "the plan's reader" $(reader)
	$(PRAXIS) view trust --view sources --name "the feed validator" $(feed)
	$(PRAXIS) view trust --view sources --name "the site's check" $(site)
	$(PRAXIS) view trust --view sources --name "the publish job" $(publish)
	$(PRAXIS) view goal --view sources px-1 px-27 px-48
	$(PRAXIS) view aside --view sources px-3 px-6

programs: keys
	$(PRAXIS) view machine machines/reader
	$(PRAXIS) view machine machines/feed-check
	$(PRAXIS) view machine machines/site-check
	$(PRAXIS) view machine machines/publish

keys:
	$(PRAXIS) init
	$(PRAXIS) key planner
	$(PRAXIS) key ana
	$(PRAXIS) key ben

.PHONY: store programs keys
