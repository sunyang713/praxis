PRAXIS := praxis
installed := $(shell $(PRAXIS) help --machines)
ten = 0 1 2 3 4 5 6 7 8 9
player = $(shell $(PRAXIS) key --public player)
printed = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/printed)) .praxis/views/default))
z3 = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 $(installed)/smt-decides)) .praxis/views/default))

.NOTPARALLEL:

store: $(foreach a,$(ten),$(foreach b,$(ten),turn-$(a)$(b)))
	$(PRAXIS) view trust $(player) $(printed) $(z3)
	$(PRAXIS) view trust --name "the player of the puzzle" $(player)
	$(PRAXIS) view trust --view sources --name "the printed puzzle" $(printed)
	$(PRAXIS) view trust --view sources --name "the z3 solver" $(z3)
	$(PRAXIS) view goal --view sources px-28

turn-%: stated
	$(installed)/sudoku --key player
	$(PRAXIS) work '(image (converse premise) *)'

stated: programs
	printf "; In the puzzle, each cell holds one digit from 1 to 9, and the nine cells of each row, each column, and each box of three rows and three columns hold nine different digits.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (and\n\
	 (or (= (cell 1 1) 1) (= (cell 1 1) 2) (= (cell 1 1) 3) (= (cell 1 1) 4) (= (cell 1 1) 5) (= (cell 1 1) 6) (= (cell 1 1) 7) (= (cell 1 1) 8) (= (cell 1 1) 9))\n\
	 (or (= (cell 1 2) 1) (= (cell 1 2) 2) (= (cell 1 2) 3) (= (cell 1 2) 4) (= (cell 1 2) 5) (= (cell 1 2) 6) (= (cell 1 2) 7) (= (cell 1 2) 8) (= (cell 1 2) 9))\n\
	 (or (= (cell 1 3) 1) (= (cell 1 3) 2) (= (cell 1 3) 3) (= (cell 1 3) 4) (= (cell 1 3) 5) (= (cell 1 3) 6) (= (cell 1 3) 7) (= (cell 1 3) 8) (= (cell 1 3) 9))\n\
	 (or (= (cell 1 4) 1) (= (cell 1 4) 2) (= (cell 1 4) 3) (= (cell 1 4) 4) (= (cell 1 4) 5) (= (cell 1 4) 6) (= (cell 1 4) 7) (= (cell 1 4) 8) (= (cell 1 4) 9))\n\
	 (or (= (cell 1 5) 1) (= (cell 1 5) 2) (= (cell 1 5) 3) (= (cell 1 5) 4) (= (cell 1 5) 5) (= (cell 1 5) 6) (= (cell 1 5) 7) (= (cell 1 5) 8) (= (cell 1 5) 9))\n\
	 (or (= (cell 1 6) 1) (= (cell 1 6) 2) (= (cell 1 6) 3) (= (cell 1 6) 4) (= (cell 1 6) 5) (= (cell 1 6) 6) (= (cell 1 6) 7) (= (cell 1 6) 8) (= (cell 1 6) 9))\n\
	 (or (= (cell 1 7) 1) (= (cell 1 7) 2) (= (cell 1 7) 3) (= (cell 1 7) 4) (= (cell 1 7) 5) (= (cell 1 7) 6) (= (cell 1 7) 7) (= (cell 1 7) 8) (= (cell 1 7) 9))\n\
	 (or (= (cell 1 8) 1) (= (cell 1 8) 2) (= (cell 1 8) 3) (= (cell 1 8) 4) (= (cell 1 8) 5) (= (cell 1 8) 6) (= (cell 1 8) 7) (= (cell 1 8) 8) (= (cell 1 8) 9))\n\
	 (or (= (cell 1 9) 1) (= (cell 1 9) 2) (= (cell 1 9) 3) (= (cell 1 9) 4) (= (cell 1 9) 5) (= (cell 1 9) 6) (= (cell 1 9) 7) (= (cell 1 9) 8) (= (cell 1 9) 9))\n\
	 (or (= (cell 2 1) 1) (= (cell 2 1) 2) (= (cell 2 1) 3) (= (cell 2 1) 4) (= (cell 2 1) 5) (= (cell 2 1) 6) (= (cell 2 1) 7) (= (cell 2 1) 8) (= (cell 2 1) 9))\n\
	 (or (= (cell 2 2) 1) (= (cell 2 2) 2) (= (cell 2 2) 3) (= (cell 2 2) 4) (= (cell 2 2) 5) (= (cell 2 2) 6) (= (cell 2 2) 7) (= (cell 2 2) 8) (= (cell 2 2) 9))\n\
	 (or (= (cell 2 3) 1) (= (cell 2 3) 2) (= (cell 2 3) 3) (= (cell 2 3) 4) (= (cell 2 3) 5) (= (cell 2 3) 6) (= (cell 2 3) 7) (= (cell 2 3) 8) (= (cell 2 3) 9))\n\
	 (or (= (cell 2 4) 1) (= (cell 2 4) 2) (= (cell 2 4) 3) (= (cell 2 4) 4) (= (cell 2 4) 5) (= (cell 2 4) 6) (= (cell 2 4) 7) (= (cell 2 4) 8) (= (cell 2 4) 9))\n\
	 (or (= (cell 2 5) 1) (= (cell 2 5) 2) (= (cell 2 5) 3) (= (cell 2 5) 4) (= (cell 2 5) 5) (= (cell 2 5) 6) (= (cell 2 5) 7) (= (cell 2 5) 8) (= (cell 2 5) 9))\n\
	 (or (= (cell 2 6) 1) (= (cell 2 6) 2) (= (cell 2 6) 3) (= (cell 2 6) 4) (= (cell 2 6) 5) (= (cell 2 6) 6) (= (cell 2 6) 7) (= (cell 2 6) 8) (= (cell 2 6) 9))\n\
	 (or (= (cell 2 7) 1) (= (cell 2 7) 2) (= (cell 2 7) 3) (= (cell 2 7) 4) (= (cell 2 7) 5) (= (cell 2 7) 6) (= (cell 2 7) 7) (= (cell 2 7) 8) (= (cell 2 7) 9))\n\
	 (or (= (cell 2 8) 1) (= (cell 2 8) 2) (= (cell 2 8) 3) (= (cell 2 8) 4) (= (cell 2 8) 5) (= (cell 2 8) 6) (= (cell 2 8) 7) (= (cell 2 8) 8) (= (cell 2 8) 9))\n\
	 (or (= (cell 2 9) 1) (= (cell 2 9) 2) (= (cell 2 9) 3) (= (cell 2 9) 4) (= (cell 2 9) 5) (= (cell 2 9) 6) (= (cell 2 9) 7) (= (cell 2 9) 8) (= (cell 2 9) 9))\n\
	 (or (= (cell 3 1) 1) (= (cell 3 1) 2) (= (cell 3 1) 3) (= (cell 3 1) 4) (= (cell 3 1) 5) (= (cell 3 1) 6) (= (cell 3 1) 7) (= (cell 3 1) 8) (= (cell 3 1) 9))\n\
	 (or (= (cell 3 2) 1) (= (cell 3 2) 2) (= (cell 3 2) 3) (= (cell 3 2) 4) (= (cell 3 2) 5) (= (cell 3 2) 6) (= (cell 3 2) 7) (= (cell 3 2) 8) (= (cell 3 2) 9))\n\
	 (or (= (cell 3 3) 1) (= (cell 3 3) 2) (= (cell 3 3) 3) (= (cell 3 3) 4) (= (cell 3 3) 5) (= (cell 3 3) 6) (= (cell 3 3) 7) (= (cell 3 3) 8) (= (cell 3 3) 9))\n\
	 (or (= (cell 3 4) 1) (= (cell 3 4) 2) (= (cell 3 4) 3) (= (cell 3 4) 4) (= (cell 3 4) 5) (= (cell 3 4) 6) (= (cell 3 4) 7) (= (cell 3 4) 8) (= (cell 3 4) 9))\n\
	 (or (= (cell 3 5) 1) (= (cell 3 5) 2) (= (cell 3 5) 3) (= (cell 3 5) 4) (= (cell 3 5) 5) (= (cell 3 5) 6) (= (cell 3 5) 7) (= (cell 3 5) 8) (= (cell 3 5) 9))\n\
	 (or (= (cell 3 6) 1) (= (cell 3 6) 2) (= (cell 3 6) 3) (= (cell 3 6) 4) (= (cell 3 6) 5) (= (cell 3 6) 6) (= (cell 3 6) 7) (= (cell 3 6) 8) (= (cell 3 6) 9))\n\
	 (or (= (cell 3 7) 1) (= (cell 3 7) 2) (= (cell 3 7) 3) (= (cell 3 7) 4) (= (cell 3 7) 5) (= (cell 3 7) 6) (= (cell 3 7) 7) (= (cell 3 7) 8) (= (cell 3 7) 9))\n\
	 (or (= (cell 3 8) 1) (= (cell 3 8) 2) (= (cell 3 8) 3) (= (cell 3 8) 4) (= (cell 3 8) 5) (= (cell 3 8) 6) (= (cell 3 8) 7) (= (cell 3 8) 8) (= (cell 3 8) 9))\n\
	 (or (= (cell 3 9) 1) (= (cell 3 9) 2) (= (cell 3 9) 3) (= (cell 3 9) 4) (= (cell 3 9) 5) (= (cell 3 9) 6) (= (cell 3 9) 7) (= (cell 3 9) 8) (= (cell 3 9) 9))\n\
	 (or (= (cell 4 1) 1) (= (cell 4 1) 2) (= (cell 4 1) 3) (= (cell 4 1) 4) (= (cell 4 1) 5) (= (cell 4 1) 6) (= (cell 4 1) 7) (= (cell 4 1) 8) (= (cell 4 1) 9))\n\
	 (or (= (cell 4 2) 1) (= (cell 4 2) 2) (= (cell 4 2) 3) (= (cell 4 2) 4) (= (cell 4 2) 5) (= (cell 4 2) 6) (= (cell 4 2) 7) (= (cell 4 2) 8) (= (cell 4 2) 9))\n\
	 (or (= (cell 4 3) 1) (= (cell 4 3) 2) (= (cell 4 3) 3) (= (cell 4 3) 4) (= (cell 4 3) 5) (= (cell 4 3) 6) (= (cell 4 3) 7) (= (cell 4 3) 8) (= (cell 4 3) 9))\n\
	 (or (= (cell 4 4) 1) (= (cell 4 4) 2) (= (cell 4 4) 3) (= (cell 4 4) 4) (= (cell 4 4) 5) (= (cell 4 4) 6) (= (cell 4 4) 7) (= (cell 4 4) 8) (= (cell 4 4) 9))\n\
	 (or (= (cell 4 5) 1) (= (cell 4 5) 2) (= (cell 4 5) 3) (= (cell 4 5) 4) (= (cell 4 5) 5) (= (cell 4 5) 6) (= (cell 4 5) 7) (= (cell 4 5) 8) (= (cell 4 5) 9))\n\
	 (or (= (cell 4 6) 1) (= (cell 4 6) 2) (= (cell 4 6) 3) (= (cell 4 6) 4) (= (cell 4 6) 5) (= (cell 4 6) 6) (= (cell 4 6) 7) (= (cell 4 6) 8) (= (cell 4 6) 9))\n\
	 (or (= (cell 4 7) 1) (= (cell 4 7) 2) (= (cell 4 7) 3) (= (cell 4 7) 4) (= (cell 4 7) 5) (= (cell 4 7) 6) (= (cell 4 7) 7) (= (cell 4 7) 8) (= (cell 4 7) 9))\n\
	 (or (= (cell 4 8) 1) (= (cell 4 8) 2) (= (cell 4 8) 3) (= (cell 4 8) 4) (= (cell 4 8) 5) (= (cell 4 8) 6) (= (cell 4 8) 7) (= (cell 4 8) 8) (= (cell 4 8) 9))\n\
	 (or (= (cell 4 9) 1) (= (cell 4 9) 2) (= (cell 4 9) 3) (= (cell 4 9) 4) (= (cell 4 9) 5) (= (cell 4 9) 6) (= (cell 4 9) 7) (= (cell 4 9) 8) (= (cell 4 9) 9))\n\
	 (or (= (cell 5 1) 1) (= (cell 5 1) 2) (= (cell 5 1) 3) (= (cell 5 1) 4) (= (cell 5 1) 5) (= (cell 5 1) 6) (= (cell 5 1) 7) (= (cell 5 1) 8) (= (cell 5 1) 9))\n\
	 (or (= (cell 5 2) 1) (= (cell 5 2) 2) (= (cell 5 2) 3) (= (cell 5 2) 4) (= (cell 5 2) 5) (= (cell 5 2) 6) (= (cell 5 2) 7) (= (cell 5 2) 8) (= (cell 5 2) 9))\n\
	 (or (= (cell 5 3) 1) (= (cell 5 3) 2) (= (cell 5 3) 3) (= (cell 5 3) 4) (= (cell 5 3) 5) (= (cell 5 3) 6) (= (cell 5 3) 7) (= (cell 5 3) 8) (= (cell 5 3) 9))\n\
	 (or (= (cell 5 4) 1) (= (cell 5 4) 2) (= (cell 5 4) 3) (= (cell 5 4) 4) (= (cell 5 4) 5) (= (cell 5 4) 6) (= (cell 5 4) 7) (= (cell 5 4) 8) (= (cell 5 4) 9))\n\
	 (or (= (cell 5 5) 1) (= (cell 5 5) 2) (= (cell 5 5) 3) (= (cell 5 5) 4) (= (cell 5 5) 5) (= (cell 5 5) 6) (= (cell 5 5) 7) (= (cell 5 5) 8) (= (cell 5 5) 9))\n\
	 (or (= (cell 5 6) 1) (= (cell 5 6) 2) (= (cell 5 6) 3) (= (cell 5 6) 4) (= (cell 5 6) 5) (= (cell 5 6) 6) (= (cell 5 6) 7) (= (cell 5 6) 8) (= (cell 5 6) 9))\n\
	 (or (= (cell 5 7) 1) (= (cell 5 7) 2) (= (cell 5 7) 3) (= (cell 5 7) 4) (= (cell 5 7) 5) (= (cell 5 7) 6) (= (cell 5 7) 7) (= (cell 5 7) 8) (= (cell 5 7) 9))\n\
	 (or (= (cell 5 8) 1) (= (cell 5 8) 2) (= (cell 5 8) 3) (= (cell 5 8) 4) (= (cell 5 8) 5) (= (cell 5 8) 6) (= (cell 5 8) 7) (= (cell 5 8) 8) (= (cell 5 8) 9))\n\
	 (or (= (cell 5 9) 1) (= (cell 5 9) 2) (= (cell 5 9) 3) (= (cell 5 9) 4) (= (cell 5 9) 5) (= (cell 5 9) 6) (= (cell 5 9) 7) (= (cell 5 9) 8) (= (cell 5 9) 9))\n\
	 (or (= (cell 6 1) 1) (= (cell 6 1) 2) (= (cell 6 1) 3) (= (cell 6 1) 4) (= (cell 6 1) 5) (= (cell 6 1) 6) (= (cell 6 1) 7) (= (cell 6 1) 8) (= (cell 6 1) 9))\n\
	 (or (= (cell 6 2) 1) (= (cell 6 2) 2) (= (cell 6 2) 3) (= (cell 6 2) 4) (= (cell 6 2) 5) (= (cell 6 2) 6) (= (cell 6 2) 7) (= (cell 6 2) 8) (= (cell 6 2) 9))\n\
	 (or (= (cell 6 3) 1) (= (cell 6 3) 2) (= (cell 6 3) 3) (= (cell 6 3) 4) (= (cell 6 3) 5) (= (cell 6 3) 6) (= (cell 6 3) 7) (= (cell 6 3) 8) (= (cell 6 3) 9))\n\
	 (or (= (cell 6 4) 1) (= (cell 6 4) 2) (= (cell 6 4) 3) (= (cell 6 4) 4) (= (cell 6 4) 5) (= (cell 6 4) 6) (= (cell 6 4) 7) (= (cell 6 4) 8) (= (cell 6 4) 9))\n\
	 (or (= (cell 6 5) 1) (= (cell 6 5) 2) (= (cell 6 5) 3) (= (cell 6 5) 4) (= (cell 6 5) 5) (= (cell 6 5) 6) (= (cell 6 5) 7) (= (cell 6 5) 8) (= (cell 6 5) 9))\n\
	 (or (= (cell 6 6) 1) (= (cell 6 6) 2) (= (cell 6 6) 3) (= (cell 6 6) 4) (= (cell 6 6) 5) (= (cell 6 6) 6) (= (cell 6 6) 7) (= (cell 6 6) 8) (= (cell 6 6) 9))\n\
	 (or (= (cell 6 7) 1) (= (cell 6 7) 2) (= (cell 6 7) 3) (= (cell 6 7) 4) (= (cell 6 7) 5) (= (cell 6 7) 6) (= (cell 6 7) 7) (= (cell 6 7) 8) (= (cell 6 7) 9))\n\
	 (or (= (cell 6 8) 1) (= (cell 6 8) 2) (= (cell 6 8) 3) (= (cell 6 8) 4) (= (cell 6 8) 5) (= (cell 6 8) 6) (= (cell 6 8) 7) (= (cell 6 8) 8) (= (cell 6 8) 9))\n\
	 (or (= (cell 6 9) 1) (= (cell 6 9) 2) (= (cell 6 9) 3) (= (cell 6 9) 4) (= (cell 6 9) 5) (= (cell 6 9) 6) (= (cell 6 9) 7) (= (cell 6 9) 8) (= (cell 6 9) 9))\n\
	 (or (= (cell 7 1) 1) (= (cell 7 1) 2) (= (cell 7 1) 3) (= (cell 7 1) 4) (= (cell 7 1) 5) (= (cell 7 1) 6) (= (cell 7 1) 7) (= (cell 7 1) 8) (= (cell 7 1) 9))\n\
	 (or (= (cell 7 2) 1) (= (cell 7 2) 2) (= (cell 7 2) 3) (= (cell 7 2) 4) (= (cell 7 2) 5) (= (cell 7 2) 6) (= (cell 7 2) 7) (= (cell 7 2) 8) (= (cell 7 2) 9))\n\
	 (or (= (cell 7 3) 1) (= (cell 7 3) 2) (= (cell 7 3) 3) (= (cell 7 3) 4) (= (cell 7 3) 5) (= (cell 7 3) 6) (= (cell 7 3) 7) (= (cell 7 3) 8) (= (cell 7 3) 9))\n\
	 (or (= (cell 7 4) 1) (= (cell 7 4) 2) (= (cell 7 4) 3) (= (cell 7 4) 4) (= (cell 7 4) 5) (= (cell 7 4) 6) (= (cell 7 4) 7) (= (cell 7 4) 8) (= (cell 7 4) 9))\n\
	 (or (= (cell 7 5) 1) (= (cell 7 5) 2) (= (cell 7 5) 3) (= (cell 7 5) 4) (= (cell 7 5) 5) (= (cell 7 5) 6) (= (cell 7 5) 7) (= (cell 7 5) 8) (= (cell 7 5) 9))\n\
	 (or (= (cell 7 6) 1) (= (cell 7 6) 2) (= (cell 7 6) 3) (= (cell 7 6) 4) (= (cell 7 6) 5) (= (cell 7 6) 6) (= (cell 7 6) 7) (= (cell 7 6) 8) (= (cell 7 6) 9))\n\
	 (or (= (cell 7 7) 1) (= (cell 7 7) 2) (= (cell 7 7) 3) (= (cell 7 7) 4) (= (cell 7 7) 5) (= (cell 7 7) 6) (= (cell 7 7) 7) (= (cell 7 7) 8) (= (cell 7 7) 9))\n\
	 (or (= (cell 7 8) 1) (= (cell 7 8) 2) (= (cell 7 8) 3) (= (cell 7 8) 4) (= (cell 7 8) 5) (= (cell 7 8) 6) (= (cell 7 8) 7) (= (cell 7 8) 8) (= (cell 7 8) 9))\n\
	 (or (= (cell 7 9) 1) (= (cell 7 9) 2) (= (cell 7 9) 3) (= (cell 7 9) 4) (= (cell 7 9) 5) (= (cell 7 9) 6) (= (cell 7 9) 7) (= (cell 7 9) 8) (= (cell 7 9) 9))\n\
	 (or (= (cell 8 1) 1) (= (cell 8 1) 2) (= (cell 8 1) 3) (= (cell 8 1) 4) (= (cell 8 1) 5) (= (cell 8 1) 6) (= (cell 8 1) 7) (= (cell 8 1) 8) (= (cell 8 1) 9))\n\
	 (or (= (cell 8 2) 1) (= (cell 8 2) 2) (= (cell 8 2) 3) (= (cell 8 2) 4) (= (cell 8 2) 5) (= (cell 8 2) 6) (= (cell 8 2) 7) (= (cell 8 2) 8) (= (cell 8 2) 9))\n\
	 (or (= (cell 8 3) 1) (= (cell 8 3) 2) (= (cell 8 3) 3) (= (cell 8 3) 4) (= (cell 8 3) 5) (= (cell 8 3) 6) (= (cell 8 3) 7) (= (cell 8 3) 8) (= (cell 8 3) 9))\n\
	 (or (= (cell 8 4) 1) (= (cell 8 4) 2) (= (cell 8 4) 3) (= (cell 8 4) 4) (= (cell 8 4) 5) (= (cell 8 4) 6) (= (cell 8 4) 7) (= (cell 8 4) 8) (= (cell 8 4) 9))\n\
	 (or (= (cell 8 5) 1) (= (cell 8 5) 2) (= (cell 8 5) 3) (= (cell 8 5) 4) (= (cell 8 5) 5) (= (cell 8 5) 6) (= (cell 8 5) 7) (= (cell 8 5) 8) (= (cell 8 5) 9))\n\
	 (or (= (cell 8 6) 1) (= (cell 8 6) 2) (= (cell 8 6) 3) (= (cell 8 6) 4) (= (cell 8 6) 5) (= (cell 8 6) 6) (= (cell 8 6) 7) (= (cell 8 6) 8) (= (cell 8 6) 9))\n\
	 (or (= (cell 8 7) 1) (= (cell 8 7) 2) (= (cell 8 7) 3) (= (cell 8 7) 4) (= (cell 8 7) 5) (= (cell 8 7) 6) (= (cell 8 7) 7) (= (cell 8 7) 8) (= (cell 8 7) 9))\n\
	 (or (= (cell 8 8) 1) (= (cell 8 8) 2) (= (cell 8 8) 3) (= (cell 8 8) 4) (= (cell 8 8) 5) (= (cell 8 8) 6) (= (cell 8 8) 7) (= (cell 8 8) 8) (= (cell 8 8) 9))\n\
	 (or (= (cell 8 9) 1) (= (cell 8 9) 2) (= (cell 8 9) 3) (= (cell 8 9) 4) (= (cell 8 9) 5) (= (cell 8 9) 6) (= (cell 8 9) 7) (= (cell 8 9) 8) (= (cell 8 9) 9))\n\
	 (or (= (cell 9 1) 1) (= (cell 9 1) 2) (= (cell 9 1) 3) (= (cell 9 1) 4) (= (cell 9 1) 5) (= (cell 9 1) 6) (= (cell 9 1) 7) (= (cell 9 1) 8) (= (cell 9 1) 9))\n\
	 (or (= (cell 9 2) 1) (= (cell 9 2) 2) (= (cell 9 2) 3) (= (cell 9 2) 4) (= (cell 9 2) 5) (= (cell 9 2) 6) (= (cell 9 2) 7) (= (cell 9 2) 8) (= (cell 9 2) 9))\n\
	 (or (= (cell 9 3) 1) (= (cell 9 3) 2) (= (cell 9 3) 3) (= (cell 9 3) 4) (= (cell 9 3) 5) (= (cell 9 3) 6) (= (cell 9 3) 7) (= (cell 9 3) 8) (= (cell 9 3) 9))\n\
	 (or (= (cell 9 4) 1) (= (cell 9 4) 2) (= (cell 9 4) 3) (= (cell 9 4) 4) (= (cell 9 4) 5) (= (cell 9 4) 6) (= (cell 9 4) 7) (= (cell 9 4) 8) (= (cell 9 4) 9))\n\
	 (or (= (cell 9 5) 1) (= (cell 9 5) 2) (= (cell 9 5) 3) (= (cell 9 5) 4) (= (cell 9 5) 5) (= (cell 9 5) 6) (= (cell 9 5) 7) (= (cell 9 5) 8) (= (cell 9 5) 9))\n\
	 (or (= (cell 9 6) 1) (= (cell 9 6) 2) (= (cell 9 6) 3) (= (cell 9 6) 4) (= (cell 9 6) 5) (= (cell 9 6) 6) (= (cell 9 6) 7) (= (cell 9 6) 8) (= (cell 9 6) 9))\n\
	 (or (= (cell 9 7) 1) (= (cell 9 7) 2) (= (cell 9 7) 3) (= (cell 9 7) 4) (= (cell 9 7) 5) (= (cell 9 7) 6) (= (cell 9 7) 7) (= (cell 9 7) 8) (= (cell 9 7) 9))\n\
	 (or (= (cell 9 8) 1) (= (cell 9 8) 2) (= (cell 9 8) 3) (= (cell 9 8) 4) (= (cell 9 8) 5) (= (cell 9 8) 6) (= (cell 9 8) 7) (= (cell 9 8) 8) (= (cell 9 8) 9))\n\
	 (or (= (cell 9 9) 1) (= (cell 9 9) 2) (= (cell 9 9) 3) (= (cell 9 9) 4) (= (cell 9 9) 5) (= (cell 9 9) 6) (= (cell 9 9) 7) (= (cell 9 9) 8) (= (cell 9 9) 9))\n\
	 (distinct (cell 1 1) (cell 1 2) (cell 1 3) (cell 1 4) (cell 1 5) (cell 1 6) (cell 1 7) (cell 1 8) (cell 1 9))\n\
	 (distinct (cell 2 1) (cell 2 2) (cell 2 3) (cell 2 4) (cell 2 5) (cell 2 6) (cell 2 7) (cell 2 8) (cell 2 9))\n\
	 (distinct (cell 3 1) (cell 3 2) (cell 3 3) (cell 3 4) (cell 3 5) (cell 3 6) (cell 3 7) (cell 3 8) (cell 3 9))\n\
	 (distinct (cell 4 1) (cell 4 2) (cell 4 3) (cell 4 4) (cell 4 5) (cell 4 6) (cell 4 7) (cell 4 8) (cell 4 9))\n\
	 (distinct (cell 5 1) (cell 5 2) (cell 5 3) (cell 5 4) (cell 5 5) (cell 5 6) (cell 5 7) (cell 5 8) (cell 5 9))\n\
	 (distinct (cell 6 1) (cell 6 2) (cell 6 3) (cell 6 4) (cell 6 5) (cell 6 6) (cell 6 7) (cell 6 8) (cell 6 9))\n\
	 (distinct (cell 7 1) (cell 7 2) (cell 7 3) (cell 7 4) (cell 7 5) (cell 7 6) (cell 7 7) (cell 7 8) (cell 7 9))\n\
	 (distinct (cell 8 1) (cell 8 2) (cell 8 3) (cell 8 4) (cell 8 5) (cell 8 6) (cell 8 7) (cell 8 8) (cell 8 9))\n\
	 (distinct (cell 9 1) (cell 9 2) (cell 9 3) (cell 9 4) (cell 9 5) (cell 9 6) (cell 9 7) (cell 9 8) (cell 9 9))\n\
	 (distinct (cell 1 1) (cell 2 1) (cell 3 1) (cell 4 1) (cell 5 1) (cell 6 1) (cell 7 1) (cell 8 1) (cell 9 1))\n\
	 (distinct (cell 1 2) (cell 2 2) (cell 3 2) (cell 4 2) (cell 5 2) (cell 6 2) (cell 7 2) (cell 8 2) (cell 9 2))\n\
	 (distinct (cell 1 3) (cell 2 3) (cell 3 3) (cell 4 3) (cell 5 3) (cell 6 3) (cell 7 3) (cell 8 3) (cell 9 3))\n\
	 (distinct (cell 1 4) (cell 2 4) (cell 3 4) (cell 4 4) (cell 5 4) (cell 6 4) (cell 7 4) (cell 8 4) (cell 9 4))\n\
	 (distinct (cell 1 5) (cell 2 5) (cell 3 5) (cell 4 5) (cell 5 5) (cell 6 5) (cell 7 5) (cell 8 5) (cell 9 5))\n\
	 (distinct (cell 1 6) (cell 2 6) (cell 3 6) (cell 4 6) (cell 5 6) (cell 6 6) (cell 7 6) (cell 8 6) (cell 9 6))\n\
	 (distinct (cell 1 7) (cell 2 7) (cell 3 7) (cell 4 7) (cell 5 7) (cell 6 7) (cell 7 7) (cell 8 7) (cell 9 7))\n\
	 (distinct (cell 1 8) (cell 2 8) (cell 3 8) (cell 4 8) (cell 5 8) (cell 6 8) (cell 7 8) (cell 8 8) (cell 9 8))\n\
	 (distinct (cell 1 9) (cell 2 9) (cell 3 9) (cell 4 9) (cell 5 9) (cell 6 9) (cell 7 9) (cell 8 9) (cell 9 9))\n\
	 (distinct (cell 1 1) (cell 1 2) (cell 1 3) (cell 2 1) (cell 2 2) (cell 2 3) (cell 3 1) (cell 3 2) (cell 3 3))\n\
	 (distinct (cell 1 4) (cell 1 5) (cell 1 6) (cell 2 4) (cell 2 5) (cell 2 6) (cell 3 4) (cell 3 5) (cell 3 6))\n\
	 (distinct (cell 1 7) (cell 1 8) (cell 1 9) (cell 2 7) (cell 2 8) (cell 2 9) (cell 3 7) (cell 3 8) (cell 3 9))\n\
	 (distinct (cell 4 1) (cell 4 2) (cell 4 3) (cell 5 1) (cell 5 2) (cell 5 3) (cell 6 1) (cell 6 2) (cell 6 3))\n\
	 (distinct (cell 4 4) (cell 4 5) (cell 4 6) (cell 5 4) (cell 5 5) (cell 5 6) (cell 6 4) (cell 6 5) (cell 6 6))\n\
	 (distinct (cell 4 7) (cell 4 8) (cell 4 9) (cell 5 7) (cell 5 8) (cell 5 9) (cell 6 7) (cell 6 8) (cell 6 9))\n\
	 (distinct (cell 7 1) (cell 7 2) (cell 7 3) (cell 8 1) (cell 8 2) (cell 8 3) (cell 9 1) (cell 9 2) (cell 9 3))\n\
	 (distinct (cell 7 4) (cell 7 5) (cell 7 6) (cell 8 4) (cell 8 5) (cell 8 6) (cell 9 4) (cell 9 5) (cell 9 6))\n\
	 (distinct (cell 7 7) (cell 7 8) (cell 7 9) (cell 8 7) (cell 8 8) (cell 8 9) (cell 9 7) (cell 9 8) (cell 9 9))\n\
	))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 1, column 2 of the puzzle holds 1.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 1 2) 1))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 1, column 5 of the puzzle holds 5.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 1 5) 5))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 1, column 6 of the puzzle holds 8.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 1 6) 8))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 2, column 3 of the puzzle holds 9.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 2 3) 9))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 2, column 4 of the puzzle holds 3.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 2 4) 3))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 2, column 9 of the puzzle holds 8.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 2 9) 8))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 3, column 1 of the puzzle holds 8.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 3 1) 8))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 3, column 8 of the puzzle holds 1.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 3 8) 1))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 4, column 3 of the puzzle holds 3.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 4 3) 3))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 4, column 5 of the puzzle holds 4.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 4 5) 4))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 4, column 7 of the puzzle holds 5.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 4 7) 5))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 5, column 1 of the puzzle holds 4.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 5 1) 4))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 5, column 3 of the puzzle holds 5.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 5 3) 5))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 5, column 7 of the puzzle holds 7.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 5 7) 7))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 5, column 9 of the puzzle holds 1.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 5 9) 1))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 6, column 3 of the puzzle holds 2.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 6 3) 2))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 6, column 5 of the puzzle holds 8.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 6 5) 8))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 6, column 7 of the puzzle holds 9.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 6 7) 9))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 7, column 2 of the puzzle holds 6.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 7 2) 6))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 7, column 9 of the puzzle holds 3.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 7 9) 3))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 8, column 1 of the puzzle holds 9.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 8 1) 9))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 8, column 6 of the puzzle holds 6.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 8 6) 6))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 8, column 7 of the puzzle holds 8.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 8 7) 8))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 9, column 4 of the puzzle holds 9.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 9 4) 9))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 9, column 5 of the puzzle holds 1.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 9 5) 1))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The cell at row 9, column 8 of the puzzle holds 4.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (= (cell 9 8) 4))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	printf "; The 81 cells of the puzzle hold a solution of it: each cell holds one digit from 1 to 9, the nine cells of each row, each column, and each box of three rows and three columns hold nine different digits, and each cell that the puzzle prints holds its printed digit.\n\
	(declare-fun cell (Int Int) Int)\n\
	(assert (and\n\
	 (or (= (cell 1 1) 1) (= (cell 1 1) 2) (= (cell 1 1) 3) (= (cell 1 1) 4) (= (cell 1 1) 5) (= (cell 1 1) 6) (= (cell 1 1) 7) (= (cell 1 1) 8) (= (cell 1 1) 9))\n\
	 (or (= (cell 1 2) 1) (= (cell 1 2) 2) (= (cell 1 2) 3) (= (cell 1 2) 4) (= (cell 1 2) 5) (= (cell 1 2) 6) (= (cell 1 2) 7) (= (cell 1 2) 8) (= (cell 1 2) 9))\n\
	 (or (= (cell 1 3) 1) (= (cell 1 3) 2) (= (cell 1 3) 3) (= (cell 1 3) 4) (= (cell 1 3) 5) (= (cell 1 3) 6) (= (cell 1 3) 7) (= (cell 1 3) 8) (= (cell 1 3) 9))\n\
	 (or (= (cell 1 4) 1) (= (cell 1 4) 2) (= (cell 1 4) 3) (= (cell 1 4) 4) (= (cell 1 4) 5) (= (cell 1 4) 6) (= (cell 1 4) 7) (= (cell 1 4) 8) (= (cell 1 4) 9))\n\
	 (or (= (cell 1 5) 1) (= (cell 1 5) 2) (= (cell 1 5) 3) (= (cell 1 5) 4) (= (cell 1 5) 5) (= (cell 1 5) 6) (= (cell 1 5) 7) (= (cell 1 5) 8) (= (cell 1 5) 9))\n\
	 (or (= (cell 1 6) 1) (= (cell 1 6) 2) (= (cell 1 6) 3) (= (cell 1 6) 4) (= (cell 1 6) 5) (= (cell 1 6) 6) (= (cell 1 6) 7) (= (cell 1 6) 8) (= (cell 1 6) 9))\n\
	 (or (= (cell 1 7) 1) (= (cell 1 7) 2) (= (cell 1 7) 3) (= (cell 1 7) 4) (= (cell 1 7) 5) (= (cell 1 7) 6) (= (cell 1 7) 7) (= (cell 1 7) 8) (= (cell 1 7) 9))\n\
	 (or (= (cell 1 8) 1) (= (cell 1 8) 2) (= (cell 1 8) 3) (= (cell 1 8) 4) (= (cell 1 8) 5) (= (cell 1 8) 6) (= (cell 1 8) 7) (= (cell 1 8) 8) (= (cell 1 8) 9))\n\
	 (or (= (cell 1 9) 1) (= (cell 1 9) 2) (= (cell 1 9) 3) (= (cell 1 9) 4) (= (cell 1 9) 5) (= (cell 1 9) 6) (= (cell 1 9) 7) (= (cell 1 9) 8) (= (cell 1 9) 9))\n\
	 (or (= (cell 2 1) 1) (= (cell 2 1) 2) (= (cell 2 1) 3) (= (cell 2 1) 4) (= (cell 2 1) 5) (= (cell 2 1) 6) (= (cell 2 1) 7) (= (cell 2 1) 8) (= (cell 2 1) 9))\n\
	 (or (= (cell 2 2) 1) (= (cell 2 2) 2) (= (cell 2 2) 3) (= (cell 2 2) 4) (= (cell 2 2) 5) (= (cell 2 2) 6) (= (cell 2 2) 7) (= (cell 2 2) 8) (= (cell 2 2) 9))\n\
	 (or (= (cell 2 3) 1) (= (cell 2 3) 2) (= (cell 2 3) 3) (= (cell 2 3) 4) (= (cell 2 3) 5) (= (cell 2 3) 6) (= (cell 2 3) 7) (= (cell 2 3) 8) (= (cell 2 3) 9))\n\
	 (or (= (cell 2 4) 1) (= (cell 2 4) 2) (= (cell 2 4) 3) (= (cell 2 4) 4) (= (cell 2 4) 5) (= (cell 2 4) 6) (= (cell 2 4) 7) (= (cell 2 4) 8) (= (cell 2 4) 9))\n\
	 (or (= (cell 2 5) 1) (= (cell 2 5) 2) (= (cell 2 5) 3) (= (cell 2 5) 4) (= (cell 2 5) 5) (= (cell 2 5) 6) (= (cell 2 5) 7) (= (cell 2 5) 8) (= (cell 2 5) 9))\n\
	 (or (= (cell 2 6) 1) (= (cell 2 6) 2) (= (cell 2 6) 3) (= (cell 2 6) 4) (= (cell 2 6) 5) (= (cell 2 6) 6) (= (cell 2 6) 7) (= (cell 2 6) 8) (= (cell 2 6) 9))\n\
	 (or (= (cell 2 7) 1) (= (cell 2 7) 2) (= (cell 2 7) 3) (= (cell 2 7) 4) (= (cell 2 7) 5) (= (cell 2 7) 6) (= (cell 2 7) 7) (= (cell 2 7) 8) (= (cell 2 7) 9))\n\
	 (or (= (cell 2 8) 1) (= (cell 2 8) 2) (= (cell 2 8) 3) (= (cell 2 8) 4) (= (cell 2 8) 5) (= (cell 2 8) 6) (= (cell 2 8) 7) (= (cell 2 8) 8) (= (cell 2 8) 9))\n\
	 (or (= (cell 2 9) 1) (= (cell 2 9) 2) (= (cell 2 9) 3) (= (cell 2 9) 4) (= (cell 2 9) 5) (= (cell 2 9) 6) (= (cell 2 9) 7) (= (cell 2 9) 8) (= (cell 2 9) 9))\n\
	 (or (= (cell 3 1) 1) (= (cell 3 1) 2) (= (cell 3 1) 3) (= (cell 3 1) 4) (= (cell 3 1) 5) (= (cell 3 1) 6) (= (cell 3 1) 7) (= (cell 3 1) 8) (= (cell 3 1) 9))\n\
	 (or (= (cell 3 2) 1) (= (cell 3 2) 2) (= (cell 3 2) 3) (= (cell 3 2) 4) (= (cell 3 2) 5) (= (cell 3 2) 6) (= (cell 3 2) 7) (= (cell 3 2) 8) (= (cell 3 2) 9))\n\
	 (or (= (cell 3 3) 1) (= (cell 3 3) 2) (= (cell 3 3) 3) (= (cell 3 3) 4) (= (cell 3 3) 5) (= (cell 3 3) 6) (= (cell 3 3) 7) (= (cell 3 3) 8) (= (cell 3 3) 9))\n\
	 (or (= (cell 3 4) 1) (= (cell 3 4) 2) (= (cell 3 4) 3) (= (cell 3 4) 4) (= (cell 3 4) 5) (= (cell 3 4) 6) (= (cell 3 4) 7) (= (cell 3 4) 8) (= (cell 3 4) 9))\n\
	 (or (= (cell 3 5) 1) (= (cell 3 5) 2) (= (cell 3 5) 3) (= (cell 3 5) 4) (= (cell 3 5) 5) (= (cell 3 5) 6) (= (cell 3 5) 7) (= (cell 3 5) 8) (= (cell 3 5) 9))\n\
	 (or (= (cell 3 6) 1) (= (cell 3 6) 2) (= (cell 3 6) 3) (= (cell 3 6) 4) (= (cell 3 6) 5) (= (cell 3 6) 6) (= (cell 3 6) 7) (= (cell 3 6) 8) (= (cell 3 6) 9))\n\
	 (or (= (cell 3 7) 1) (= (cell 3 7) 2) (= (cell 3 7) 3) (= (cell 3 7) 4) (= (cell 3 7) 5) (= (cell 3 7) 6) (= (cell 3 7) 7) (= (cell 3 7) 8) (= (cell 3 7) 9))\n\
	 (or (= (cell 3 8) 1) (= (cell 3 8) 2) (= (cell 3 8) 3) (= (cell 3 8) 4) (= (cell 3 8) 5) (= (cell 3 8) 6) (= (cell 3 8) 7) (= (cell 3 8) 8) (= (cell 3 8) 9))\n\
	 (or (= (cell 3 9) 1) (= (cell 3 9) 2) (= (cell 3 9) 3) (= (cell 3 9) 4) (= (cell 3 9) 5) (= (cell 3 9) 6) (= (cell 3 9) 7) (= (cell 3 9) 8) (= (cell 3 9) 9))\n\
	 (or (= (cell 4 1) 1) (= (cell 4 1) 2) (= (cell 4 1) 3) (= (cell 4 1) 4) (= (cell 4 1) 5) (= (cell 4 1) 6) (= (cell 4 1) 7) (= (cell 4 1) 8) (= (cell 4 1) 9))\n\
	 (or (= (cell 4 2) 1) (= (cell 4 2) 2) (= (cell 4 2) 3) (= (cell 4 2) 4) (= (cell 4 2) 5) (= (cell 4 2) 6) (= (cell 4 2) 7) (= (cell 4 2) 8) (= (cell 4 2) 9))\n\
	 (or (= (cell 4 3) 1) (= (cell 4 3) 2) (= (cell 4 3) 3) (= (cell 4 3) 4) (= (cell 4 3) 5) (= (cell 4 3) 6) (= (cell 4 3) 7) (= (cell 4 3) 8) (= (cell 4 3) 9))\n\
	 (or (= (cell 4 4) 1) (= (cell 4 4) 2) (= (cell 4 4) 3) (= (cell 4 4) 4) (= (cell 4 4) 5) (= (cell 4 4) 6) (= (cell 4 4) 7) (= (cell 4 4) 8) (= (cell 4 4) 9))\n\
	 (or (= (cell 4 5) 1) (= (cell 4 5) 2) (= (cell 4 5) 3) (= (cell 4 5) 4) (= (cell 4 5) 5) (= (cell 4 5) 6) (= (cell 4 5) 7) (= (cell 4 5) 8) (= (cell 4 5) 9))\n\
	 (or (= (cell 4 6) 1) (= (cell 4 6) 2) (= (cell 4 6) 3) (= (cell 4 6) 4) (= (cell 4 6) 5) (= (cell 4 6) 6) (= (cell 4 6) 7) (= (cell 4 6) 8) (= (cell 4 6) 9))\n\
	 (or (= (cell 4 7) 1) (= (cell 4 7) 2) (= (cell 4 7) 3) (= (cell 4 7) 4) (= (cell 4 7) 5) (= (cell 4 7) 6) (= (cell 4 7) 7) (= (cell 4 7) 8) (= (cell 4 7) 9))\n\
	 (or (= (cell 4 8) 1) (= (cell 4 8) 2) (= (cell 4 8) 3) (= (cell 4 8) 4) (= (cell 4 8) 5) (= (cell 4 8) 6) (= (cell 4 8) 7) (= (cell 4 8) 8) (= (cell 4 8) 9))\n\
	 (or (= (cell 4 9) 1) (= (cell 4 9) 2) (= (cell 4 9) 3) (= (cell 4 9) 4) (= (cell 4 9) 5) (= (cell 4 9) 6) (= (cell 4 9) 7) (= (cell 4 9) 8) (= (cell 4 9) 9))\n\
	 (or (= (cell 5 1) 1) (= (cell 5 1) 2) (= (cell 5 1) 3) (= (cell 5 1) 4) (= (cell 5 1) 5) (= (cell 5 1) 6) (= (cell 5 1) 7) (= (cell 5 1) 8) (= (cell 5 1) 9))\n\
	 (or (= (cell 5 2) 1) (= (cell 5 2) 2) (= (cell 5 2) 3) (= (cell 5 2) 4) (= (cell 5 2) 5) (= (cell 5 2) 6) (= (cell 5 2) 7) (= (cell 5 2) 8) (= (cell 5 2) 9))\n\
	 (or (= (cell 5 3) 1) (= (cell 5 3) 2) (= (cell 5 3) 3) (= (cell 5 3) 4) (= (cell 5 3) 5) (= (cell 5 3) 6) (= (cell 5 3) 7) (= (cell 5 3) 8) (= (cell 5 3) 9))\n\
	 (or (= (cell 5 4) 1) (= (cell 5 4) 2) (= (cell 5 4) 3) (= (cell 5 4) 4) (= (cell 5 4) 5) (= (cell 5 4) 6) (= (cell 5 4) 7) (= (cell 5 4) 8) (= (cell 5 4) 9))\n\
	 (or (= (cell 5 5) 1) (= (cell 5 5) 2) (= (cell 5 5) 3) (= (cell 5 5) 4) (= (cell 5 5) 5) (= (cell 5 5) 6) (= (cell 5 5) 7) (= (cell 5 5) 8) (= (cell 5 5) 9))\n\
	 (or (= (cell 5 6) 1) (= (cell 5 6) 2) (= (cell 5 6) 3) (= (cell 5 6) 4) (= (cell 5 6) 5) (= (cell 5 6) 6) (= (cell 5 6) 7) (= (cell 5 6) 8) (= (cell 5 6) 9))\n\
	 (or (= (cell 5 7) 1) (= (cell 5 7) 2) (= (cell 5 7) 3) (= (cell 5 7) 4) (= (cell 5 7) 5) (= (cell 5 7) 6) (= (cell 5 7) 7) (= (cell 5 7) 8) (= (cell 5 7) 9))\n\
	 (or (= (cell 5 8) 1) (= (cell 5 8) 2) (= (cell 5 8) 3) (= (cell 5 8) 4) (= (cell 5 8) 5) (= (cell 5 8) 6) (= (cell 5 8) 7) (= (cell 5 8) 8) (= (cell 5 8) 9))\n\
	 (or (= (cell 5 9) 1) (= (cell 5 9) 2) (= (cell 5 9) 3) (= (cell 5 9) 4) (= (cell 5 9) 5) (= (cell 5 9) 6) (= (cell 5 9) 7) (= (cell 5 9) 8) (= (cell 5 9) 9))\n\
	 (or (= (cell 6 1) 1) (= (cell 6 1) 2) (= (cell 6 1) 3) (= (cell 6 1) 4) (= (cell 6 1) 5) (= (cell 6 1) 6) (= (cell 6 1) 7) (= (cell 6 1) 8) (= (cell 6 1) 9))\n\
	 (or (= (cell 6 2) 1) (= (cell 6 2) 2) (= (cell 6 2) 3) (= (cell 6 2) 4) (= (cell 6 2) 5) (= (cell 6 2) 6) (= (cell 6 2) 7) (= (cell 6 2) 8) (= (cell 6 2) 9))\n\
	 (or (= (cell 6 3) 1) (= (cell 6 3) 2) (= (cell 6 3) 3) (= (cell 6 3) 4) (= (cell 6 3) 5) (= (cell 6 3) 6) (= (cell 6 3) 7) (= (cell 6 3) 8) (= (cell 6 3) 9))\n\
	 (or (= (cell 6 4) 1) (= (cell 6 4) 2) (= (cell 6 4) 3) (= (cell 6 4) 4) (= (cell 6 4) 5) (= (cell 6 4) 6) (= (cell 6 4) 7) (= (cell 6 4) 8) (= (cell 6 4) 9))\n\
	 (or (= (cell 6 5) 1) (= (cell 6 5) 2) (= (cell 6 5) 3) (= (cell 6 5) 4) (= (cell 6 5) 5) (= (cell 6 5) 6) (= (cell 6 5) 7) (= (cell 6 5) 8) (= (cell 6 5) 9))\n\
	 (or (= (cell 6 6) 1) (= (cell 6 6) 2) (= (cell 6 6) 3) (= (cell 6 6) 4) (= (cell 6 6) 5) (= (cell 6 6) 6) (= (cell 6 6) 7) (= (cell 6 6) 8) (= (cell 6 6) 9))\n\
	 (or (= (cell 6 7) 1) (= (cell 6 7) 2) (= (cell 6 7) 3) (= (cell 6 7) 4) (= (cell 6 7) 5) (= (cell 6 7) 6) (= (cell 6 7) 7) (= (cell 6 7) 8) (= (cell 6 7) 9))\n\
	 (or (= (cell 6 8) 1) (= (cell 6 8) 2) (= (cell 6 8) 3) (= (cell 6 8) 4) (= (cell 6 8) 5) (= (cell 6 8) 6) (= (cell 6 8) 7) (= (cell 6 8) 8) (= (cell 6 8) 9))\n\
	 (or (= (cell 6 9) 1) (= (cell 6 9) 2) (= (cell 6 9) 3) (= (cell 6 9) 4) (= (cell 6 9) 5) (= (cell 6 9) 6) (= (cell 6 9) 7) (= (cell 6 9) 8) (= (cell 6 9) 9))\n\
	 (or (= (cell 7 1) 1) (= (cell 7 1) 2) (= (cell 7 1) 3) (= (cell 7 1) 4) (= (cell 7 1) 5) (= (cell 7 1) 6) (= (cell 7 1) 7) (= (cell 7 1) 8) (= (cell 7 1) 9))\n\
	 (or (= (cell 7 2) 1) (= (cell 7 2) 2) (= (cell 7 2) 3) (= (cell 7 2) 4) (= (cell 7 2) 5) (= (cell 7 2) 6) (= (cell 7 2) 7) (= (cell 7 2) 8) (= (cell 7 2) 9))\n\
	 (or (= (cell 7 3) 1) (= (cell 7 3) 2) (= (cell 7 3) 3) (= (cell 7 3) 4) (= (cell 7 3) 5) (= (cell 7 3) 6) (= (cell 7 3) 7) (= (cell 7 3) 8) (= (cell 7 3) 9))\n\
	 (or (= (cell 7 4) 1) (= (cell 7 4) 2) (= (cell 7 4) 3) (= (cell 7 4) 4) (= (cell 7 4) 5) (= (cell 7 4) 6) (= (cell 7 4) 7) (= (cell 7 4) 8) (= (cell 7 4) 9))\n\
	 (or (= (cell 7 5) 1) (= (cell 7 5) 2) (= (cell 7 5) 3) (= (cell 7 5) 4) (= (cell 7 5) 5) (= (cell 7 5) 6) (= (cell 7 5) 7) (= (cell 7 5) 8) (= (cell 7 5) 9))\n\
	 (or (= (cell 7 6) 1) (= (cell 7 6) 2) (= (cell 7 6) 3) (= (cell 7 6) 4) (= (cell 7 6) 5) (= (cell 7 6) 6) (= (cell 7 6) 7) (= (cell 7 6) 8) (= (cell 7 6) 9))\n\
	 (or (= (cell 7 7) 1) (= (cell 7 7) 2) (= (cell 7 7) 3) (= (cell 7 7) 4) (= (cell 7 7) 5) (= (cell 7 7) 6) (= (cell 7 7) 7) (= (cell 7 7) 8) (= (cell 7 7) 9))\n\
	 (or (= (cell 7 8) 1) (= (cell 7 8) 2) (= (cell 7 8) 3) (= (cell 7 8) 4) (= (cell 7 8) 5) (= (cell 7 8) 6) (= (cell 7 8) 7) (= (cell 7 8) 8) (= (cell 7 8) 9))\n\
	 (or (= (cell 7 9) 1) (= (cell 7 9) 2) (= (cell 7 9) 3) (= (cell 7 9) 4) (= (cell 7 9) 5) (= (cell 7 9) 6) (= (cell 7 9) 7) (= (cell 7 9) 8) (= (cell 7 9) 9))\n\
	 (or (= (cell 8 1) 1) (= (cell 8 1) 2) (= (cell 8 1) 3) (= (cell 8 1) 4) (= (cell 8 1) 5) (= (cell 8 1) 6) (= (cell 8 1) 7) (= (cell 8 1) 8) (= (cell 8 1) 9))\n\
	 (or (= (cell 8 2) 1) (= (cell 8 2) 2) (= (cell 8 2) 3) (= (cell 8 2) 4) (= (cell 8 2) 5) (= (cell 8 2) 6) (= (cell 8 2) 7) (= (cell 8 2) 8) (= (cell 8 2) 9))\n\
	 (or (= (cell 8 3) 1) (= (cell 8 3) 2) (= (cell 8 3) 3) (= (cell 8 3) 4) (= (cell 8 3) 5) (= (cell 8 3) 6) (= (cell 8 3) 7) (= (cell 8 3) 8) (= (cell 8 3) 9))\n\
	 (or (= (cell 8 4) 1) (= (cell 8 4) 2) (= (cell 8 4) 3) (= (cell 8 4) 4) (= (cell 8 4) 5) (= (cell 8 4) 6) (= (cell 8 4) 7) (= (cell 8 4) 8) (= (cell 8 4) 9))\n\
	 (or (= (cell 8 5) 1) (= (cell 8 5) 2) (= (cell 8 5) 3) (= (cell 8 5) 4) (= (cell 8 5) 5) (= (cell 8 5) 6) (= (cell 8 5) 7) (= (cell 8 5) 8) (= (cell 8 5) 9))\n\
	 (or (= (cell 8 6) 1) (= (cell 8 6) 2) (= (cell 8 6) 3) (= (cell 8 6) 4) (= (cell 8 6) 5) (= (cell 8 6) 6) (= (cell 8 6) 7) (= (cell 8 6) 8) (= (cell 8 6) 9))\n\
	 (or (= (cell 8 7) 1) (= (cell 8 7) 2) (= (cell 8 7) 3) (= (cell 8 7) 4) (= (cell 8 7) 5) (= (cell 8 7) 6) (= (cell 8 7) 7) (= (cell 8 7) 8) (= (cell 8 7) 9))\n\
	 (or (= (cell 8 8) 1) (= (cell 8 8) 2) (= (cell 8 8) 3) (= (cell 8 8) 4) (= (cell 8 8) 5) (= (cell 8 8) 6) (= (cell 8 8) 7) (= (cell 8 8) 8) (= (cell 8 8) 9))\n\
	 (or (= (cell 8 9) 1) (= (cell 8 9) 2) (= (cell 8 9) 3) (= (cell 8 9) 4) (= (cell 8 9) 5) (= (cell 8 9) 6) (= (cell 8 9) 7) (= (cell 8 9) 8) (= (cell 8 9) 9))\n\
	 (or (= (cell 9 1) 1) (= (cell 9 1) 2) (= (cell 9 1) 3) (= (cell 9 1) 4) (= (cell 9 1) 5) (= (cell 9 1) 6) (= (cell 9 1) 7) (= (cell 9 1) 8) (= (cell 9 1) 9))\n\
	 (or (= (cell 9 2) 1) (= (cell 9 2) 2) (= (cell 9 2) 3) (= (cell 9 2) 4) (= (cell 9 2) 5) (= (cell 9 2) 6) (= (cell 9 2) 7) (= (cell 9 2) 8) (= (cell 9 2) 9))\n\
	 (or (= (cell 9 3) 1) (= (cell 9 3) 2) (= (cell 9 3) 3) (= (cell 9 3) 4) (= (cell 9 3) 5) (= (cell 9 3) 6) (= (cell 9 3) 7) (= (cell 9 3) 8) (= (cell 9 3) 9))\n\
	 (or (= (cell 9 4) 1) (= (cell 9 4) 2) (= (cell 9 4) 3) (= (cell 9 4) 4) (= (cell 9 4) 5) (= (cell 9 4) 6) (= (cell 9 4) 7) (= (cell 9 4) 8) (= (cell 9 4) 9))\n\
	 (or (= (cell 9 5) 1) (= (cell 9 5) 2) (= (cell 9 5) 3) (= (cell 9 5) 4) (= (cell 9 5) 5) (= (cell 9 5) 6) (= (cell 9 5) 7) (= (cell 9 5) 8) (= (cell 9 5) 9))\n\
	 (or (= (cell 9 6) 1) (= (cell 9 6) 2) (= (cell 9 6) 3) (= (cell 9 6) 4) (= (cell 9 6) 5) (= (cell 9 6) 6) (= (cell 9 6) 7) (= (cell 9 6) 8) (= (cell 9 6) 9))\n\
	 (or (= (cell 9 7) 1) (= (cell 9 7) 2) (= (cell 9 7) 3) (= (cell 9 7) 4) (= (cell 9 7) 5) (= (cell 9 7) 6) (= (cell 9 7) 7) (= (cell 9 7) 8) (= (cell 9 7) 9))\n\
	 (or (= (cell 9 8) 1) (= (cell 9 8) 2) (= (cell 9 8) 3) (= (cell 9 8) 4) (= (cell 9 8) 5) (= (cell 9 8) 6) (= (cell 9 8) 7) (= (cell 9 8) 8) (= (cell 9 8) 9))\n\
	 (or (= (cell 9 9) 1) (= (cell 9 9) 2) (= (cell 9 9) 3) (= (cell 9 9) 4) (= (cell 9 9) 5) (= (cell 9 9) 6) (= (cell 9 9) 7) (= (cell 9 9) 8) (= (cell 9 9) 9))\n\
	 (distinct (cell 1 1) (cell 1 2) (cell 1 3) (cell 1 4) (cell 1 5) (cell 1 6) (cell 1 7) (cell 1 8) (cell 1 9))\n\
	 (distinct (cell 2 1) (cell 2 2) (cell 2 3) (cell 2 4) (cell 2 5) (cell 2 6) (cell 2 7) (cell 2 8) (cell 2 9))\n\
	 (distinct (cell 3 1) (cell 3 2) (cell 3 3) (cell 3 4) (cell 3 5) (cell 3 6) (cell 3 7) (cell 3 8) (cell 3 9))\n\
	 (distinct (cell 4 1) (cell 4 2) (cell 4 3) (cell 4 4) (cell 4 5) (cell 4 6) (cell 4 7) (cell 4 8) (cell 4 9))\n\
	 (distinct (cell 5 1) (cell 5 2) (cell 5 3) (cell 5 4) (cell 5 5) (cell 5 6) (cell 5 7) (cell 5 8) (cell 5 9))\n\
	 (distinct (cell 6 1) (cell 6 2) (cell 6 3) (cell 6 4) (cell 6 5) (cell 6 6) (cell 6 7) (cell 6 8) (cell 6 9))\n\
	 (distinct (cell 7 1) (cell 7 2) (cell 7 3) (cell 7 4) (cell 7 5) (cell 7 6) (cell 7 7) (cell 7 8) (cell 7 9))\n\
	 (distinct (cell 8 1) (cell 8 2) (cell 8 3) (cell 8 4) (cell 8 5) (cell 8 6) (cell 8 7) (cell 8 8) (cell 8 9))\n\
	 (distinct (cell 9 1) (cell 9 2) (cell 9 3) (cell 9 4) (cell 9 5) (cell 9 6) (cell 9 7) (cell 9 8) (cell 9 9))\n\
	 (distinct (cell 1 1) (cell 2 1) (cell 3 1) (cell 4 1) (cell 5 1) (cell 6 1) (cell 7 1) (cell 8 1) (cell 9 1))\n\
	 (distinct (cell 1 2) (cell 2 2) (cell 3 2) (cell 4 2) (cell 5 2) (cell 6 2) (cell 7 2) (cell 8 2) (cell 9 2))\n\
	 (distinct (cell 1 3) (cell 2 3) (cell 3 3) (cell 4 3) (cell 5 3) (cell 6 3) (cell 7 3) (cell 8 3) (cell 9 3))\n\
	 (distinct (cell 1 4) (cell 2 4) (cell 3 4) (cell 4 4) (cell 5 4) (cell 6 4) (cell 7 4) (cell 8 4) (cell 9 4))\n\
	 (distinct (cell 1 5) (cell 2 5) (cell 3 5) (cell 4 5) (cell 5 5) (cell 6 5) (cell 7 5) (cell 8 5) (cell 9 5))\n\
	 (distinct (cell 1 6) (cell 2 6) (cell 3 6) (cell 4 6) (cell 5 6) (cell 6 6) (cell 7 6) (cell 8 6) (cell 9 6))\n\
	 (distinct (cell 1 7) (cell 2 7) (cell 3 7) (cell 4 7) (cell 5 7) (cell 6 7) (cell 7 7) (cell 8 7) (cell 9 7))\n\
	 (distinct (cell 1 8) (cell 2 8) (cell 3 8) (cell 4 8) (cell 5 8) (cell 6 8) (cell 7 8) (cell 8 8) (cell 9 8))\n\
	 (distinct (cell 1 9) (cell 2 9) (cell 3 9) (cell 4 9) (cell 5 9) (cell 6 9) (cell 7 9) (cell 8 9) (cell 9 9))\n\
	 (distinct (cell 1 1) (cell 1 2) (cell 1 3) (cell 2 1) (cell 2 2) (cell 2 3) (cell 3 1) (cell 3 2) (cell 3 3))\n\
	 (distinct (cell 1 4) (cell 1 5) (cell 1 6) (cell 2 4) (cell 2 5) (cell 2 6) (cell 3 4) (cell 3 5) (cell 3 6))\n\
	 (distinct (cell 1 7) (cell 1 8) (cell 1 9) (cell 2 7) (cell 2 8) (cell 2 9) (cell 3 7) (cell 3 8) (cell 3 9))\n\
	 (distinct (cell 4 1) (cell 4 2) (cell 4 3) (cell 5 1) (cell 5 2) (cell 5 3) (cell 6 1) (cell 6 2) (cell 6 3))\n\
	 (distinct (cell 4 4) (cell 4 5) (cell 4 6) (cell 5 4) (cell 5 5) (cell 5 6) (cell 6 4) (cell 6 5) (cell 6 6))\n\
	 (distinct (cell 4 7) (cell 4 8) (cell 4 9) (cell 5 7) (cell 5 8) (cell 5 9) (cell 6 7) (cell 6 8) (cell 6 9))\n\
	 (distinct (cell 7 1) (cell 7 2) (cell 7 3) (cell 8 1) (cell 8 2) (cell 8 3) (cell 9 1) (cell 9 2) (cell 9 3))\n\
	 (distinct (cell 7 4) (cell 7 5) (cell 7 6) (cell 8 4) (cell 8 5) (cell 8 6) (cell 9 4) (cell 9 5) (cell 9 6))\n\
	 (distinct (cell 7 7) (cell 7 8) (cell 7 9) (cell 8 7) (cell 8 8) (cell 8 9) (cell 9 7) (cell 9 8) (cell 9 9))\n\
	 (= (cell 1 2) 1)\n\
	 (= (cell 1 5) 5)\n\
	 (= (cell 1 6) 8)\n\
	 (= (cell 2 3) 9)\n\
	 (= (cell 2 4) 3)\n\
	 (= (cell 2 9) 8)\n\
	 (= (cell 3 1) 8)\n\
	 (= (cell 3 8) 1)\n\
	 (= (cell 4 3) 3)\n\
	 (= (cell 4 5) 4)\n\
	 (= (cell 4 7) 5)\n\
	 (= (cell 5 1) 4)\n\
	 (= (cell 5 3) 5)\n\
	 (= (cell 5 7) 7)\n\
	 (= (cell 5 9) 1)\n\
	 (= (cell 6 3) 2)\n\
	 (= (cell 6 5) 8)\n\
	 (= (cell 6 7) 9)\n\
	 (= (cell 7 2) 6)\n\
	 (= (cell 7 9) 3)\n\
	 (= (cell 8 1) 9)\n\
	 (= (cell 8 6) 6)\n\
	 (= (cell 8 7) 8)\n\
	 (= (cell 9 4) 9)\n\
	 (= (cell 9 5) 1)\n\
	 (= (cell 9 8) 4)\n\
	))" > statement.smt2 && $(PRAXIS) claim --key player < statement.smt2
	$(PRAXIS) view trust --name "the printed puzzle" $(printed)
	$(PRAXIS) view assign $(printed) '(union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union (union px-1 px-2) px-3) px-4) px-5) px-6) px-7) px-8) px-9) px-10) px-11) px-12) px-13) px-14) px-15) px-16) px-17) px-18) px-19) px-20) px-21) px-22) px-23) px-24) px-25) px-26) px-27)'
	$(PRAXIS) work px-1 px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 px-10 px-11 px-12 px-13 px-14 px-15 px-16 px-17 px-18 px-19 px-20 px-21 px-22 px-23 px-24 px-25 px-26 px-27
	$(PRAXIS) view goal px-28
	$(PRAXIS) view trust --name "the z3 solver" $(z3)
	$(PRAXIS) view assign $(z3) '(image (converse premise) *)'

programs: keys
	$(PRAXIS) view machine machines/printed
	$(PRAXIS) view machine $(installed)/smt-decides

keys:
	$(PRAXIS) init
	$(PRAXIS) key player

.PHONY: store stated programs keys
