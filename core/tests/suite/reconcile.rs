use super::{
    CURRENT, Keyed, UNSIGNED, ask, assign, by, claim, gives, id, key, machine, now, revise, set,
    sign, stated, store, writer,
};
use praxis_core::{Cause, Error, Machine, Reason, Reconciliation, Revision, Store, Verdict};
use std::collections::BTreeSet;

fn accepted(read: &Reconciliation) -> BTreeSet<String> {
    ask(read, &format!("(accepted {CURRENT})"))
}

fn accept(store: &mut Store, claims: &[&String], machine: &Machine) {
    claims
        .iter()
        .for_each(|claim| drop(sign(store, claim, machine, Verdict::Accept, &writer())));
}

#[test]
fn accepted_is_the_least_set_through_and_and_or() {
    let mut store = store("reconcile-accepted", std::process::id());
    let writer = writer();
    let (person, calculator) = (machine("person"), machine("calculator"));
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|text| claim(&mut store, &stated(text)));
    let and = claim(&mut store, &gives(&[&a, &b], Some(&c)));
    let or = claim(&mut store, &gives(&[&d], Some(&c)));
    let not = claim(&mut store, &gives(&[&a, &c], None));
    accept(&mut store, &[&and, &or, &not], &calculator);
    accept(&mut store, &[&a], &person);
    let trusted = [&person, &calculator];
    assert_eq!(
        accepted(&now(&store, &trusted, &[&writer])),
        set(&[&a, &and, &or, &not]),
        "an AND with one premise accepted concludes nothing"
    );
    accept(&mut store, &[&d], &person);
    let read = now(&store, &trusted, &[&writer]);
    assert_eq!(accepted(&read), set(&[&a, &c, &d, &and, &or, &not]));
    assert_eq!(
        ask(&read, &format!("(accepted (union \"{a}\" \"{c}\"))")),
        set(&[&a]),
        "accepted among a set is computed again over the set"
    );
    assert_eq!(
        ask(
            &read,
            "(image premise (minus (intersect (minus (image (converse premise) *) \
             (image (converse conclusion) *)) (accepted *)) \
             (image (converse premise) (minus * (accepted *)))))"
        ),
        set(&[&a, &c]),
        "the NOT and each of its premises are accepted"
    );
    sign(&mut store, &d, &calculator, Verdict::Reject, &writer);
    let read = now(&store, &trusted, &[&writer]);
    assert_eq!(
        ask(
            &read,
            "(intersect (image (converse accept) (image accept *)) \
             (image (converse reject) (image reject *)))"
        ),
        set(&[&d])
    );
    assert_eq!(
        accepted(&now(&store, &[&calculator], &[&writer])),
        set(&[&and, &or, &not]),
        "a signed verdict counts only where its machine is trusted"
    );
    assert_eq!(
        accepted(&now(&store, &trusted, &[&key(2)])),
        BTreeSet::new(),
        "a signed verdict counts only where its key is trusted"
    );
    assert_eq!(accepted(&now(&store, &[], &[])), BTreeSet::new());
}

#[test]
fn a_revision_replaces_a_claim_by_the_five_cases() {
    let mut store = store("reconcile-revise", std::process::id());
    let (writer, other) = (writer(), key(2));
    let person = machine("person");
    let trusted = [&writer];
    let current = |store: &Store, trusted: &[&Keyed], of: &[&String]| -> BTreeSet<String> {
        &ask(&now(store, &[&person], trusted), CURRENT) & &set(of)
    };

    let a = claim(&mut store, &stated("candidate a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("candidate b"), &[&a], &writer);
    assert_eq!(current(&store, &trusted, &[&a, &b]), set(&[&a, &b]));
    accept(&mut store, &[&b], &person);
    assert_eq!(current(&store, &trusted, &[&a, &b]), set(&[&b]));

    let a = claim(&mut store, &stated("unseen a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("unseen b"), &[&a], &writer);
    let c = revise(&mut store, &stated("unseen c"), &[&a], &writer);
    accept(&mut store, &[&b, &c], &person);
    assert_eq!(current(&store, &trusted, &[&a, &b, &c]), set(&[&b, &c]));
    let d = revise(&mut store, &stated("unseen d"), &[&b, &c], &writer);
    accept(&mut store, &[&d], &person);
    assert_eq!(current(&store, &trusted, &[&a, &b, &c, &d]), set(&[&d]));

    let a = claim(&mut store, &stated("chain a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("chain b"), &[&a], &writer);
    let c = revise(&mut store, &stated("chain c"), &[&b], &writer);
    assert_eq!(current(&store, &trusted, &[&a, &b, &c]), set(&[&a, &c]));
    accept(&mut store, &[&c], &person);
    assert_eq!(current(&store, &trusted, &[&a, &b, &c]), set(&[&c]));

    let a = claim(&mut store, &stated("restated a"));
    let b = revise(&mut store, &stated("restated b"), &[&a], &writer);
    accept(&mut store, &[&a], &person);
    assert_eq!(current(&store, &trusted, &[&a, &b]), set(&[&a, &b]));
    revise(&mut store, &stated("restated a"), &[&b], &writer);
    assert_eq!(
        current(&store, &trusted, &[&a, &b]),
        set(&[&a]),
        "the claim that is not accepted is replaced"
    );
    accept(&mut store, &[&b], &person);
    assert_eq!(current(&store, &trusted, &[&a, &b]), set(&[&a, &b]));

    let a = claim(&mut store, &stated("another's a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("another's b"), &[&a], &other);
    accept(&mut store, &[&b], &person);
    assert_eq!(current(&store, &trusted, &[&a, &b]), set(&[&a, &b]));
    assert_eq!(current(&store, &[&writer, &other], &[&a, &b]), set(&[&b]));
}

#[test]
fn an_assignment_follows_the_revisions_of_its_claim_and_its_machine() {
    let mut store = store("reconcile-assignment", std::process::id());
    let writer = writer();
    let (first, second) = (machine("first"), machine("second"));
    let a = claim(&mut store, &stated("a"));
    assign(&mut store, &a, &first);
    accept(&mut store, &[&a], &first);
    let b = revise(&mut store, &stated("b"), &[&a], &writer);
    let Machine::Bytes(command) = &second else {
        panic!("{second:?}")
    };
    by(&writer, |by| {
        praxis_core::revise(
            &mut store,
            &Revision::Machine(command.clone()),
            &[id(&first)],
            by,
        )
    })
    .unwrap();
    let pairs = |claims: &[&String], machine: &Machine| -> BTreeSet<(String, String)> {
        claims
            .iter()
            .map(|claim| ((*claim).clone(), id(machine)))
            .collect()
    };
    let alone = now(&store, &[&first], &[&writer]);
    assert_eq!(alone.assignment, pairs(&[&a, &b], &first));
    assert_eq!(
        (accepted(&alone), ask(&alone, UNSIGNED)),
        (set(&[&a]), set(&[&b]))
    );
    let both = now(&store, &[&first, &second], &[&writer]);
    assert_eq!(both.assignment, pairs(&[&a, &b], &second));
    assert_eq!(
        (accepted(&both), ask(&both, UNSIGNED)),
        (set(&[&a]), set(&[&a, &b])),
        "the revision owes a verdict on every claim assigned to the machine it supersedes"
    );
    let later = now(&store, &[&second], &[&writer]);
    assert_eq!(later.assignment, pairs(&[&a, &b], &second));
    assert_eq!(accepted(&later), BTreeSet::new());
    by(&writer, |by| {
        praxis_core::sign(&mut store, &b, &second, Verdict::Accept, by)
    })
    .unwrap();
    assert_eq!(
        accepted(&now(&store, &[&second], &[&writer])),
        set(&[&b]),
        "a sign is under the assign of the machine and the claim that its own revise"
    );
}

#[test]
fn a_change_in_the_fleet_reads_as_its_diff() {
    let mut store = store("reconcile-fleet", std::process::id());
    let writer = writer();
    let (person, second, calculator) =
        (machine("person"), machine("second"), machine("calculator"));
    let trusted = [&person, &calculator];
    let keys = [&writer];
    let [hundred, rate, capacity, peak, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000 requests a second",
        "Capacity is 100,000",
        "Peak load is 60,000",
        "The fleet serves peak load",
    ]
    .map(|statement| claim(&mut store, &stated(statement)));
    let product = claim(&mut store, &gives(&[&hundred, &rate], Some(&capacity)));
    let margin = claim(&mut store, &gives(&[&capacity, &peak], Some(&serves)));
    [&product, &margin]
        .into_iter()
        .for_each(|claim| drop(assign(&mut store, claim, &calculator)));
    accept(&mut store, &[&hundred, &rate, &peak], &person);
    accept(&mut store, &[&serves], &second);
    accept(&mut store, &[&product, &margin], &calculator);
    let t0 = now(&store, &trusted, &keys)
        .actions
        .last()
        .unwrap()
        .id
        .clone();
    assert_eq!(
        accepted(&now(&store, &trusted, &keys)),
        set(&[
            &hundred, &rate, &capacity, &peak, &serves, &product, &margin
        ])
    );

    let ten = revise(
        &mut store,
        &stated("The fleet has 10 nodes"),
        &[&hundred],
        &writer,
    );
    accept(&mut store, &[&ten], &person);
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    let t1 = now(&store, &trusted, &keys);
    assert_eq!(accepted(&t1), set(&[&ten, &rate, &peak, &product, &margin]));
    assert_eq!(ask(&t1, UNSIGNED), set(&[&again]));
    assert_eq!(
        ask(&t1, "(accepted *)"),
        set(&[
            &hundred, &ten, &rate, &capacity, &peak, &serves, &product, &margin
        ]),
        "among every claim nothing stops being accepted"
    );

    sign(&mut store, &again, &calculator, Verdict::Reject, &writer);
    let less = revise(
        &mut store,
        &stated("Capacity is 10,000"),
        &[&capacity],
        &writer,
    );
    let smaller = revise(
        &mut store,
        &gives(&[&ten, &rate], Some(&less)),
        &[&again],
        &writer,
    );
    accept(&mut store, &[&smaller], &calculator);
    let short = gives(&[&less, &peak], Some(&serves)).id();
    let t2 = now(&store, &trusted, &keys);
    assert_eq!(
        accepted(&t2),
        set(&[&ten, &rate, &less, &peak, &smaller, &margin])
    );
    assert_eq!(ask(&t2, UNSIGNED), set(&[&short]));
    assert_eq!(
        &ask(&t2, CURRENT) & &set(&[&product, &again, &capacity]),
        BTreeSet::new(),
        "the claim accepted at t0 has an accepted revision through the rejected one"
    );

    sign(&mut store, &short, &calculator, Verdict::Reject, &writer);
    let not = claim(&mut store, &gives(&[&less, &peak, &serves], None));
    assign(&mut store, &not, &calculator);
    accept(&mut store, &[&not], &calculator);
    let at = |machines: &[&Machine]| {
        praxis_core::reconcile(
            &store,
            &BTreeSet::from([t0.clone()]),
            &BTreeSet::new(),
            &machines.iter().map(|machine| id(machine)).collect(),
            &BTreeSet::from([writer.id.clone()]),
        )
        .unwrap()
    };
    let before = at(&trusted);
    let t3 = now(&store, &trusted, &keys);
    let worse = praxis_core::diff(&before, &t3);
    assert_eq!(
        worse
            .iter()
            .map(|worse| (
                worse.claim.clone(),
                worse.reason.clone(),
                worse.cause.clone()
            ))
            .collect::<Vec<_>>(),
        [(
            serves.clone(),
            Reason::NoLongerAccepted,
            BTreeSet::from([Cause::Revision {
                revision: ten.clone(),
                superseded: hundred.clone()
            }])
        )]
    );
    assert_eq!(
        worse.first().map(|worse| worse.provenance.ends.clone()),
        Some(set(&[&hundred, &rate, &peak]))
    );
    assert_eq!(praxis_core::diff(&t3, &t3), []);

    let with = [&person, &second, &calculator];
    let believed = now(&store, &with, &keys);
    let contradicted = |worse: &[praxis_core::Worse]| -> BTreeSet<String> {
        worse
            .iter()
            .filter(|worse| {
                matches!(&worse.reason, Reason::Contradiction { not: named, .. } if *named == not)
            })
            .map(|worse| worse.claim.clone())
            .collect()
    };
    let costs = praxis_core::diff(&t3, &believed);
    assert_eq!(contradicted(&costs), set(&[&less, &peak, &serves]));
    assert_eq!(
        costs.first().map(|worse| worse.cause.clone()),
        Some(BTreeSet::from([Cause::Machine {
            claim: serves.clone(),
            machine: id(&second)
        }])),
        "what believing the second person's machine costs"
    );
    let unkeyed = praxis_core::diff(&believed, &now(&store, &with, &[]));
    assert_eq!(
        unkeyed
            .iter()
            .find(|worse| worse.claim == peak)
            .map(|worse| worse.cause.clone()),
        Some(BTreeSet::from([Cause::Key {
            claim: peak.clone(),
            machine: id(&person),
            key: writer.id.clone()
        }])),
        "what no longer trusting a key costs"
    );
    let broke = praxis_core::diff(&at(&with), &believed);
    assert_eq!(contradicted(&broke), set(&[&less, &peak, &serves]));
    assert_eq!(
        broke
            .first()
            .map(|worse| { (worse.provenance.ends.clone(), worse.cause.clone(),) }),
        Some((
            set(&[&serves, &peak, &rate, &ten]),
            BTreeSet::from([
                Cause::Revision {
                    revision: ten.clone(),
                    superseded: hundred
                },
                Cause::Verdict {
                    claim: ten,
                    machine: id(&person)
                }
            ])
        ))
    );
    assert_eq!(
        praxis_core::reconcile(
            &store,
            &BTreeSet::from(["no such action".to_owned()]),
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeSet::new()
        )
        .map(|read| read.actions.len())
        .map_err(|e| e.to_string()),
        Err(Error::NoAction("no such action".to_owned()).to_string())
    );
    assert_eq!(
        praxis_core::action(&store, &t0[..8]).map_err(|e| e.to_string()),
        Ok(t0)
    );
    assert_eq!(
        praxis_core::action(&store, "no such action").map_err(|e| e.to_string()),
        Err(Error::NoAction("no such action".to_owned()).to_string())
    );
}

#[test]
fn a_provenance_holds_the_keys_of_its_accepts_its_longest_chain_and_its_contested_claims() {
    let mut store = store("reconcile-provenance", std::process::id());
    let writer = writer();
    let (person, calculator) = (machine("person"), machine("calculator"));
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|text| claim(&mut store, &stated(text)));
    let first = claim(&mut store, &gives(&[&a], Some(&b)));
    let second = claim(&mut store, &gives(&[&b, &d], Some(&c)));
    accept(&mut store, &[&first, &second], &calculator);
    accept(&mut store, &[&a, &d], &person);
    let read = now(&store, &[&person, &calculator], &[&writer]);
    let held = praxis_core::provenance(&read, &accepted(&read), &c);
    assert_eq!(
        (held.chain, held.contested.clone()),
        (2, BTreeSet::new()),
        "the chain under c runs through b down to a, two premises long"
    );
    assert_eq!(
        held.keys,
        [
            (&a, &person),
            (&d, &person),
            (&first, &calculator),
            (&second, &calculator)
        ]
        .into_iter()
        .map(|(claim, machine)| (claim.clone(), id(machine), writer.id.clone()))
        .collect()
    );
    sign(&mut store, &a, &calculator, Verdict::Reject, &writer);
    let read = now(&store, &[&person, &calculator], &[&writer]);
    assert_eq!(
        praxis_core::provenance(&read, &accepted(&read), &c).contested,
        set(&[&a])
    );
    assert_eq!(
        praxis_core::provenance(&read, &accepted(&read), &first).chain,
        1,
        "the provenance of a claim with premises runs down to its premises"
    );
    let unsupported = claim(&mut store, &stated("e"));
    let read = now(&store, &[&person, &calculator], &[&writer]);
    assert_eq!(
        praxis_core::provenance(&read, &accepted(&read), &unsupported),
        praxis_core::Provenance::default()
    );
}
