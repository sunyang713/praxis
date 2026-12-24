PRAXIS := praxis
installed := $(shell $(PRAXIS) help --machines)
ten = 0 1 2 3 4 5 6 7 8 9
member = $(shell $(PRAXIS) key --public member)
bank = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/bank)) .praxis/views/default))
employer = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/employer)) .praxis/views/default))
landlord = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/landlord)) .praxis/views/default))
household = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/household)) .praxis/views/default))
z3 = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 $(installed)/smt-decides)) .praxis/views/default))

.NOTPARALLEL:

store: $(foreach a,$(ten),$(foreach b,$(ten),turn-$(a)$(b)))
	$(PRAXIS) view trust $(member) $(bank) $(employer) $(landlord) $(household) $(z3)
	$(PRAXIS) view trust --name "a member of the household" $(member)
	$(PRAXIS) view trust --view sources --name "the bank" $(bank)
	$(PRAXIS) view trust --view sources --name "the employer's payslips" $(employer)
	$(PRAXIS) view trust --view sources --name "the tenancy" $(landlord)
	$(PRAXIS) view trust --view sources --name "the household's sheet" $(household)
	$(PRAXIS) view trust --view sources --name "the z3 solver" $(z3)
	$(PRAXIS) view goal --view sources px-18

turn-%: stated
	$(installed)/recalculate --key member
	$(PRAXIS) work '(image (converse premise) *)'

stated: programs
	printf "; At the start of January, the budget holds 1,200 in cash.\n\
	(declare-fun cash (Int) Int)\n\
	(assert (= (cash 0) 1200))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In January, the budget earns 3,200 from salary.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(assert (= (earned salary 1) 3200))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In February, the budget earns 3,200 from salary.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(assert (= (earned salary 2) 3200))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In March, the budget earns 3,200 from salary.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(assert (= (earned salary 3) 3200))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In April, the budget earns 3,200 from salary.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(assert (= (earned salary 4) 3200))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In May, the budget earns 3,200 from salary.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(assert (= (earned salary 5) 3200))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In June, the budget earns 3,400 from salary.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(assert (= (earned salary 6) 3400))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In January, the budget spends 1,350 on rent.\n\
	(declare-sort Line 0)\n\
	(declare-const rent Line)\n\
	(declare-fun spent (Line Int) Int)\n\
	(assert (= (spent rent 1) 1350))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In February, the budget spends 1,350 on rent.\n\
	(declare-sort Line 0)\n\
	(declare-const rent Line)\n\
	(declare-fun spent (Line Int) Int)\n\
	(assert (= (spent rent 2) 1350))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In March, the budget spends 1,350 on rent.\n\
	(declare-sort Line 0)\n\
	(declare-const rent Line)\n\
	(declare-fun spent (Line Int) Int)\n\
	(assert (= (spent rent 3) 1350))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In April, the budget spends 1,350 on rent.\n\
	(declare-sort Line 0)\n\
	(declare-const rent Line)\n\
	(declare-fun spent (Line Int) Int)\n\
	(assert (= (spent rent 4) 1350))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In May, the budget spends 1,350 on rent.\n\
	(declare-sort Line 0)\n\
	(declare-const rent Line)\n\
	(declare-fun spent (Line Int) Int)\n\
	(assert (= (spent rent 5) 1350))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In June, the budget spends 1,350 on rent.\n\
	(declare-sort Line 0)\n\
	(declare-const rent Line)\n\
	(declare-fun spent (Line Int) Int)\n\
	(assert (= (spent rent 6) 1350))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; In each month, the budget spends on groceries 15 percent of what it earns from salary, rounded down.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-const groceries Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(declare-fun spent (Line Int) Int)\n\
	(assert (and\n\
	 (= (spent groceries 1) (div (* 15 (earned salary 1)) 100))\n\
	 (= (spent groceries 2) (div (* 15 (earned salary 2)) 100))\n\
	 (= (spent groceries 3) (div (* 15 (earned salary 3)) 100))\n\
	 (= (spent groceries 4) (div (* 15 (earned salary 4)) 100))\n\
	 (= (spent groceries 5) (div (* 15 (earned salary 5)) 100))\n\
	 (= (spent groceries 6) (div (* 15 (earned salary 6)) 100))\n\
	))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; At the end of each month, the budget holds the cash that it held when the month began, plus what it earns from salary, less what it spends on rent and groceries.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-const rent Line)\n\
	(declare-const groceries Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(declare-fun spent (Line Int) Int)\n\
	(declare-fun cash (Int) Int)\n\
	(assert (and\n\
	 (= (cash 1) (- (+ (cash 0) (earned salary 1)) (spent rent 1) (spent groceries 1)))\n\
	 (= (cash 2) (- (+ (cash 1) (earned salary 2)) (spent rent 2) (spent groceries 2)))\n\
	 (= (cash 3) (- (+ (cash 2) (earned salary 3)) (spent rent 3) (spent groceries 3)))\n\
	 (= (cash 4) (- (+ (cash 3) (earned salary 4)) (spent rent 4) (spent groceries 4)))\n\
	 (= (cash 5) (- (+ (cash 4) (earned salary 5)) (spent rent 5) (spent groceries 5)))\n\
	 (= (cash 6) (- (+ (cash 5) (earned salary 6)) (spent rent 6) (spent groceries 6)))\n\
	))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; Over the six months, the total of each line is the sum of its months, for salary, rent, and groceries.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-const rent Line)\n\
	(declare-const groceries Line)\n\
	(declare-fun earned (Line Int) Int)\n\
	(declare-fun spent (Line Int) Int)\n\
	(declare-fun total (Line) Int)\n\
	(assert (and\n\
	 (= (total salary) (+ (earned salary 1) (earned salary 2) (earned salary 3) (earned salary 4) (earned salary 5) (earned salary 6)))\n\
	 (= (total rent) (+ (spent rent 1) (spent rent 2) (spent rent 3) (spent rent 4) (spent rent 5) (spent rent 6)))\n\
	 (= (total groceries) (+ (spent groceries 1) (spent groceries 2) (spent groceries 3) (spent groceries 4) (spent groceries 5) (spent groceries 6)))\n\
	))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; The household holds at least 0 in cash at the end of every month.\n\
	(declare-fun cash (Int) Int)\n\
	(assert (and\n\
	 (>= (cash 1) 0)\n\
	 (>= (cash 2) 0)\n\
	 (>= (cash 3) 0)\n\
	 (>= (cash 4) 0)\n\
	 (>= (cash 5) 0)\n\
	 (>= (cash 6) 0)\n\
	))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	printf "; The six months balance: the cash at the start of January and what the budget earns over them come to what it spends over them and the cash at the end of June.\n\
	(declare-sort Line 0)\n\
	(declare-const salary Line)\n\
	(declare-const rent Line)\n\
	(declare-const groceries Line)\n\
	(declare-fun cash (Int) Int)\n\
	(declare-fun total (Line) Int)\n\
	(assert (= (+ (cash 0) (total salary)) (+ (total rent) (total groceries) (cash 6))))" > statement.smt2 && $(PRAXIS) claim --key member < statement.smt2
	$(PRAXIS) view trust --name "the bank" $(bank)
	$(PRAXIS) view assign $(bank) px-1
	$(PRAXIS) work px-1
	$(PRAXIS) view trust --name "the employer's payslips" $(employer)
	$(PRAXIS) view assign $(employer) '(union (union (union (union (union px-2 px-3) px-4) px-5) px-6) px-7)'
	$(PRAXIS) work px-2 px-3 px-4 px-5 px-6 px-7
	$(PRAXIS) view trust --name "the tenancy" $(landlord)
	$(PRAXIS) view assign $(landlord) '(union (union (union (union (union px-8 px-9) px-10) px-11) px-12) px-13)'
	$(PRAXIS) work px-8 px-9 px-10 px-11 px-12 px-13
	$(PRAXIS) view trust --name "the household's sheet" $(household)
	$(PRAXIS) view assign $(household) '(union (union (union px-14 px-15) px-16) px-17)'
	$(PRAXIS) work px-14 px-15 px-16 px-17
	$(PRAXIS) view goal px-18
	$(PRAXIS) view trust --name "the z3 solver" $(z3)
	$(PRAXIS) view assign $(z3) '(image (converse premise) *)'

programs: keys
	$(PRAXIS) view machine machines/bank
	$(PRAXIS) view machine machines/employer
	$(PRAXIS) view machine machines/landlord
	$(PRAXIS) view machine machines/household
	$(PRAXIS) view machine $(installed)/smt-decides

keys:
	$(PRAXIS) init
	$(PRAXIS) key member

.PHONY: store stated programs keys
