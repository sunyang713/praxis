PRAXIS := praxis
installed := $(shell $(PRAXIS) help --machines)
student = $(shell $(PRAXIS) key --public student)
psychological = $(shell $(PRAXIS) key --public psychological)
animalist = $(shell $(PRAXIS) key --public animalist)
reductionist = $(shell $(PRAXIS) key --public reductionist)
solver = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 $(installed)/smt-decides)) .praxis/views/default))

store: programs
	printf "; The psychological criterion: a later person is an earlier person exactly when the later is psychologically continuous with the earlier and the continuity does not branch.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-fun continuous (Case) Bool)\n\
	(declare-fun branching (Case) Bool)\n\
	(assert (forall ((c Case)) (= (same c) (and (continuous c) (not (branching c))))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; The biological criterion: a later person is an earlier person exactly when the two are one living human organism.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-fun organism (Case) Bool)\n\
	(assert (forall ((c Case)) (= (same c) (organism c))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In every actual case, a later person is psychologically continuous with an earlier one, without branching, exactly when the two are one organism, so the two criteria part only in imagined cases.\n\
	(declare-sort Case 0)\n\
	(declare-fun actual (Case) Bool)\n\
	(declare-fun continuous (Case) Bool)\n\
	(declare-fun branching (Case) Bool)\n\
	(declare-fun organism (Case) Bool)\n\
	(assert (forall ((c Case)) (=> (actual c) (= (and (continuous c) (not (branching c))) (organism c)))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the transplant case, the cerebrum that carries a person's psychology moves into another body: the later person is psychologically continuous with the earlier, without branching, and is not the same organism.\n\
	(declare-sort Case 0)\n\
	(declare-fun continuous (Case) Bool)\n\
	(declare-fun branching (Case) Bool)\n\
	(declare-fun organism (Case) Bool)\n\
	(declare-const transplant-case Case)\n\
	(assert (and (continuous transplant-case) (not (branching transplant-case)) (not (organism transplant-case))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the transplant case, the later person is the earlier person.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-const transplant-case Case)\n\
	(assert (same transplant-case))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; A person can survive without the person's organism: in some possible case, a later person is an earlier one and not the same organism.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-fun organism (Case) Bool)\n\
	(assert (exists ((c Case)) (and (same c) (not (organism c)))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the fetus case, a later person is the same organism as an earlier fetus that had no mental life, and is not psychologically continuous with it.\n\
	(declare-sort Case 0)\n\
	(declare-fun continuous (Case) Bool)\n\
	(declare-fun organism (Case) Bool)\n\
	(declare-const fetus-case Case)\n\
	(assert (and (organism fetus-case) (not (continuous fetus-case))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the fetus case, the later person is the earlier fetus: each of us was once a fetus.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-const fetus-case Case)\n\
	(assert (same fetus-case))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; A person can persist without psychological continuity: in some possible case, a later person is an earlier one and not psychologically continuous with it.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-fun continuous (Case) Bool)\n\
	(assert (exists ((c Case)) (and (same c) (not (continuous c)))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the fission case, each half of a person's brain carries the person's psychology into a body of its own: each of the two later persons is psychologically continuous with the earlier, and the continuity branches.\n\
	(declare-sort Case 0)\n\
	(declare-fun continuous (Case) Bool)\n\
	(declare-fun branching (Case) Bool)\n\
	(declare-const fission-left Case)\n\
	(declare-const fission-right Case)\n\
	(assert (and (continuous fission-left) (branching fission-left) (continuous fission-right) (branching fission-right)))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the fission case, the earlier person is the left person exactly when the earlier person is the right person, for nothing favours either.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-const fission-left Case)\n\
	(declare-const fission-right Case)\n\
	(assert (= (same fission-left) (same fission-right)))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the fission case, the earlier person is not both later persons, for the two later persons are two.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-const fission-left Case)\n\
	(declare-const fission-right Case)\n\
	(assert (not (and (same fission-left) (same fission-right))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the fission case, the earlier person is neither later person.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-const fission-left Case)\n\
	(declare-const fission-right Case)\n\
	(assert (and (not (same fission-left)) (not (same fission-right))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; In the fission case, what matters in survival is preserved for the left person.\n\
	(declare-sort Case 0)\n\
	(declare-fun matters (Case) Bool)\n\
	(declare-const fission-left Case)\n\
	(assert (matters fission-left))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; Identity is not what matters in survival: in some possible case, what matters is preserved and the later person is not the earlier.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-fun matters (Case) Bool)\n\
	(assert (exists ((c Case)) (and (matters c) (not (same c)))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; Identity is what matters in survival: what matters is preserved only where the later person is the earlier.\n\
	(declare-sort Case 0)\n\
	(declare-fun same (Case) Bool)\n\
	(declare-fun matters (Case) Bool)\n\
	(assert (forall ((c Case)) (=> (matters c) (same c))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	printf "; What matters in survival is psychological continuity, whether or not it branches.\n\
	(declare-sort Case 0)\n\
	(declare-fun matters (Case) Bool)\n\
	(declare-fun continuous (Case) Bool)\n\
	(assert (forall ((c Case)) (= (matters c) (continuous c))))" > statement.smt2 && $(PRAXIS) claim --key student < statement.smt2
	$(PRAXIS) claim --key student --premise px-4 --premise px-5 --conclusion px-6
	$(PRAXIS) claim --key student --premise px-7 --premise px-8 --conclusion px-9
	$(PRAXIS) claim --key student --premise px-11 --premise px-12 --conclusion px-13
	$(PRAXIS) claim --key student --premise px-13 --premise px-14 --conclusion px-15
	$(PRAXIS) claim --key student --premise px-10 --premise px-17 --conclusion px-14
	$(PRAXIS) claim --key student --premise px-1 --premise px-10 --conclusion px-13
	$(PRAXIS) claim --key student --premise px-2 --premise px-6
	$(PRAXIS) claim --key student --premise px-1 --premise px-9
	$(PRAXIS) claim --key student --premise px-15 --premise px-16
	$(PRAXIS) view trust --name "the z3 solver" $(solver)
	$(PRAXIS) view assign $(solver) '(image (converse premise) *)'
	$(PRAXIS) work px-18 px-19 px-20 px-21 px-22 px-23 px-24 px-25 px-26
	$(PRAXIS) sign --key psychological px-1 0
	$(PRAXIS) sign --key psychological px-3 0
	$(PRAXIS) sign --key psychological px-4 0
	$(PRAXIS) sign --key psychological px-5 0
	$(PRAXIS) sign --key psychological px-7 0
	$(PRAXIS) sign --key psychological px-10 0
	$(PRAXIS) sign --key psychological px-11 0
	$(PRAXIS) sign --key psychological px-12 0
	$(PRAXIS) sign --key psychological px-16 0
	$(PRAXIS) sign --key psychological px-8 1
	$(PRAXIS) sign --key animalist px-2 0
	$(PRAXIS) sign --key animalist px-3 0
	$(PRAXIS) sign --key animalist px-4 0
	$(PRAXIS) sign --key animalist px-7 0
	$(PRAXIS) sign --key animalist px-8 0
	$(PRAXIS) sign --key animalist px-10 0
	$(PRAXIS) sign --key animalist px-5 1
	$(PRAXIS) sign --key reductionist px-1 0
	$(PRAXIS) sign --key reductionist px-3 0
	$(PRAXIS) sign --key reductionist px-4 0
	$(PRAXIS) sign --key reductionist px-5 0
	$(PRAXIS) sign --key reductionist px-7 0
	$(PRAXIS) sign --key reductionist px-10 0
	$(PRAXIS) sign --key reductionist px-11 0
	$(PRAXIS) sign --key reductionist px-12 0
	$(PRAXIS) sign --key reductionist px-17 0
	$(PRAXIS) sign --key reductionist px-8 1
	$(PRAXIS) sign --key reductionist px-16 1
	$(PRAXIS) view goal px-16 px-6
	$(PRAXIS) view trust $(student) $(solver) $(psychological) $(animalist) $(reductionist)
	$(PRAXIS) view trust --name "a student of philosophy" $(student)
	$(PRAXIS) view trust --name "the psychological school" $(psychological)
	$(PRAXIS) view trust --name "the animalist school" $(animalist)
	$(PRAXIS) view trust --name "the school that identity is not what matters" $(reductionist)
	$(PRAXIS) view trust --view schools --name "the z3 solver" $(solver)
	$(PRAXIS) view trust --view schools --name "the psychological school" $(psychological)
	$(PRAXIS) view trust --view schools --name "the animalist school" $(animalist)
	$(PRAXIS) view trust --view schools --name "the school that identity is not what matters" $(reductionist)
	$(PRAXIS) view goal --view schools px-16 px-6

programs: keys
	$(PRAXIS) view machine $(installed)/smt-decides

keys:
	$(PRAXIS) init
	$(PRAXIS) key student
	$(PRAXIS) key psychological
	$(PRAXIS) key animalist
	$(PRAXIS) key reductionist

.PHONY: store programs keys
