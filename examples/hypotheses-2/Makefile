PRAXIS := praxis
installed := $(shell $(PRAXIS) help --machines)
investigator = $(shell $(PRAXIS) key --public investigator)
review = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/review)) .praxis/views/default))
metrics = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/metrics)) .praxis/views/default))
deploys = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/deploy-log)) .praxis/views/default))
oncall = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/on-call)) .praxis/views/default))
provider = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/payment-provider)) .praxis/views/default))
balancer = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/load-balancer)) .praxis/views/default))
z3 = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 $(installed)/smt-decides)) .praxis/views/default))

store: programs
	printf "; A deploy broke the checkout service.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 1) true))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; The checkout database ran out of connections.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 2) true))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; The payment provider's service failed.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 3) true))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; The checkout service's certificate expired.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 4) true))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; No deploy broke the checkout service.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 1) false))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; The checkout database did not run out of connections.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 2) false))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; The payment provider's service did not fail.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 3) false))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; The checkout service's certificate did not expire.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (= (cause 4) false))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; The checkout service failed for exactly one of four causes: 1, a deploy; 2, the database's connections; 3, the payment provider; 4, its certificate.\n\
	(declare-fun cause (Int) Bool)\n\
	(assert (and\n\
	 (or (cause 1) (cause 2) (cause 3) (cause 4))\n\
	 (not (and (cause 1) (cause 2)))\n\
	 (not (and (cause 1) (cause 3)))\n\
	 (not (and (cause 1) (cause 4)))\n\
	 (not (and (cause 2) (cause 3)))\n\
	 (not (and (cause 2) (cause 4)))\n\
	 (not (and (cause 3) (cause 4)))\n\
	))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; Whichever of the four causes made the checkout service fail, each fact that the cause entails holds.\n\
	(declare-fun cause (Int) Bool)\n\
	(declare-fun entails (Int Int) Bool)\n\
	(assert (and\n\
	 (=> (cause 1) (entails 1 1))\n\
	 (=> (cause 1) (entails 1 2))\n\
	 (=> (cause 1) (entails 1 3))\n\
	 (=> (cause 2) (entails 2 1))\n\
	 (=> (cause 2) (entails 2 2))\n\
	 (=> (cause 2) (entails 2 3))\n\
	 (=> (cause 3) (entails 3 1))\n\
	 (=> (cause 3) (entails 3 2))\n\
	 (=> (cause 3) (entails 3 3))\n\
	 (=> (cause 4) (entails 4 1))\n\
	 (=> (cause 4) (entails 4 2))\n\
	 (=> (cause 4) (entails 4 3))\n\
	))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; A broken deploy entails a first error within 10 minutes of the last deploy.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 1 1) (<= (observed \"minutes from the last deploy to the first error\") 10)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; A broken deploy entails that a rollback ended the errors.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 1 2) (>= (observed \"rollbacks that ended the errors\") 1)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; A broken deploy entails no error on the servers that still ran the previous version.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 1 3) (= (observed \"errors on servers that ran the previous version\") 0)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; Running out of connections entails a pool of database connections in full use at the peak.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 2 1) (>= (observed \"database connections in use at the peak, percent of the pool\") 100)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; Running out of connections entails timeouts waiting for a database connection.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 2 2) (>= (observed \"timeouts waiting for a database connection\") 1)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; Running out of connections entails no error on the pages that read no database.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 2 3) (= (observed \"errors on pages that read no database\") 0)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; A failed payment provider entails an incident on its status page that day.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 3 1) (>= (observed \"incidents on the payment provider's status page that day\") 1)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; A failed payment provider entails no error on the checkouts that took no payment.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 3 2) (= (observed \"errors on checkouts that took no payment\") 0)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; A failed payment provider entails calls to it that timed out.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 3 3) (>= (observed \"calls to the payment provider that timed out\") 1)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; An expired certificate entails no day left on the certificate at the first error.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 4 1) (<= (observed \"days left on the certificate at the first error\") 0)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; An expired certificate entails failed TLS handshakes at the load balancer.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 4 2) (>= (observed \"failed TLS handshakes at the load balancer\") 1)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	printf "; An expired certificate entails that every checkout request failed.\n\
	(declare-fun entails (Int Int) Bool)\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (entails 4 3) (= (observed \"checkout requests that failed, percent\") 100)))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) view trust --name "the incident review" $(review)
	$(PRAXIS) view assign $(review) '(union (union (union (union (union (union (union (union (union (union (union (union (union px-9 px-10) px-11) px-12) px-13) px-14) px-15) px-16) px-17) px-18) px-19) px-20) px-21) px-22)'
	$(PRAXIS) work px-9 px-10 px-11 px-12 px-13 px-14 px-15 px-16 px-17 px-18 px-19 px-20 px-21 px-22
	$(PRAXIS) view trust --name "the service's metrics" $(metrics)
	$(PRAXIS) view assign $(metrics) '(union (union (union (union px-28 px-33) px-37) px-41) px-44)'
	$(PRAXIS) view trust --name "the deploy log" $(deploys)
	$(PRAXIS) view assign $(deploys) px-30
	$(PRAXIS) view trust --name "the on-call engineer" $(oncall)
	$(PRAXIS) view assign $(oncall) '(union px-31 px-42)'
	$(PRAXIS) view trust --name "the payment provider" $(provider)
	$(PRAXIS) view assign $(provider) px-35
	$(PRAXIS) view trust --name "the load balancer's log" $(balancer)
	$(PRAXIS) view assign $(balancer) px-39
	$(PRAXIS) view trust --name "the z3 solver" $(z3)
	$(PRAXIS) view assign $(z3) '(image (converse premise) *)'
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; 31 percent of checkout requests failed.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"checkout requests that failed, percent\") 31))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-28
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; The first error came 3 minutes after the last deploy.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"minutes from the last deploy to the first error\") 3))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-30
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; No rollback ended the errors.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"rollbacks that ended the errors\") 0))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-31
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; The servers that ran the previous version returned 412 errors.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"errors on servers that ran the previous version\") 412))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-33
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; The payment provider's status page showed no incident that day.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"incidents on the payment provider's status page that day\") 0))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-35
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; The checkouts that took no payment returned 57 errors.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"errors on checkouts that took no payment\") 57))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-37
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; The load balancer logged no failed TLS handshake.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"failed TLS handshakes at the load balancer\") 0))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-39
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; The database connections were in full use at the peak.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"database connections in use at the peak, percent of the pool\") 100))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-41
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; The certificate had 64 days left at the first error.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"days left on the certificate at the first error\") 64))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-42
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	printf "; No call to the payment provider timed out.\n\
	(declare-fun observed (String) Int)\n\
	(assert (= (observed \"calls to the payment provider that timed out\") 0))" > statement.smt2 && $(PRAXIS) claim --key investigator < statement.smt2
	$(PRAXIS) work px-44
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	$(installed)/refute --key investigator
	$(PRAXIS) work '(image (converse premise) *)'
	$(PRAXIS) view trust $(investigator) $(review) $(metrics) $(deploys) $(oncall) $(provider) $(balancer) $(z3)
	$(PRAXIS) view trust --name "the incident's investigator" $(investigator)
	$(PRAXIS) view trust --view sources --name "the incident review" $(review)
	$(PRAXIS) view trust --view sources --name "the service's metrics" $(metrics)
	$(PRAXIS) view trust --view sources --name "the deploy log" $(deploys)
	$(PRAXIS) view trust --view sources --name "the on-call engineer" $(oncall)
	$(PRAXIS) view trust --view sources --name "the payment provider" $(provider)
	$(PRAXIS) view trust --view sources --name "the load balancer's log" $(balancer)
	$(PRAXIS) view trust --view sources --name "the z3 solver" $(z3)

programs: keys
	$(PRAXIS) view machine machines/review
	$(PRAXIS) view machine machines/metrics
	$(PRAXIS) view machine machines/deploy-log
	$(PRAXIS) view machine machines/on-call
	$(PRAXIS) view machine machines/payment-provider
	$(PRAXIS) view machine machines/load-balancer
	$(PRAXIS) view machine $(installed)/smt-decides

keys:
	$(PRAXIS) init
	$(PRAXIS) key investigator

.PHONY: store programs keys
