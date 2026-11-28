use super::{
    CURRENT, UNEXECUTED, ask, assign, by, claim, execute, free, gives, id, now, revise, set,
    stated, store, worded,
};
use crate::{At, Cause, Error, Machine, Reason, Reconciliation, Revision, Store};
use std::collections::BTreeSet;
use std::time::SystemTime;

fn accepted(read: &Reconciliation) -> BTreeSet<String> {
    ask(read, &format!("(accepted {CURRENT})"))
}

fn accept(store: &mut Store, claims: &[&String], machine: &Machine) {
    claims
        .iter()
        .for_each(|claim| drop(execute(store, claim, machine, b"yes")));
}

#[test]
fn accepted_is_the_least_set_through_and_and_or() {
    let mut store = store("reconcile-accepted", std::process::id());
    let (person, calculator) = (worded("person"), worded("calculator"));
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|text| claim(&mut store, &stated(text)));
    let and = claim(&mut store, &gives(&[&a, &b], Some(&c)));
    let or = claim(&mut store, &gives(&[&d], Some(&c)));
    let not = claim(&mut store, &gives(&[&a, &c], None));
    accept(&mut store, &[&and, &or, &not], &calculator);
    accept(&mut store, &[&a], &person);
    let held = [&person, &calculator];
    assert_eq!(
        accepted(&now(&store, &held, SystemTime::now)),
        set(&[&a, &and, &or, &not]),
        "an AND with one premise accepted concludes nothing"
    );
    accept(&mut store, &[&d], &person);
    let read = now(&store, &held, SystemTime::now);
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
    execute(&mut store, &d, &calculator, b"no");
    let read = now(&store, &held, SystemTime::now);
    assert_eq!(
        ask(
            &read,
            "(intersect (image (converse accept) (image accept *)) \
             (image (converse reject) (image reject *)))"
        ),
        set(&[&d])
    );
    assert_eq!(
        accepted(&now(&store, &[&calculator], SystemTime::now)),
        set(&[&and, &or, &not]),
        "an execution counts only where its machine is held"
    );
    assert_eq!(
        accepted(&now(&store, &[], SystemTime::now)),
        BTreeSet::new()
    );
}

#[test]
fn a_revision_replaces_a_claim_by_the_five_cases() {
    let mut store = store("reconcile-revise", std::process::id());
    let (free, person, other) = (free(), worded("person"), worded("other"));
    let held = [&free, &person];
    let current = |store: &Store, held: &[&Machine], of: &[&String]| -> BTreeSet<String> {
        &ask(&now(store, held, SystemTime::now), CURRENT) & &set(of)
    };

    let a = claim(&mut store, &stated("candidate a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("candidate b"), &[&a], &free);
    assert_eq!(current(&store, &held, &[&a, &b]), set(&[&a, &b]));
    accept(&mut store, &[&b], &person);
    assert_eq!(current(&store, &held, &[&a, &b]), set(&[&b]));

    let a = claim(&mut store, &stated("unseen a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("unseen b"), &[&a], &free);
    let c = revise(&mut store, &stated("unseen c"), &[&a], &free);
    accept(&mut store, &[&b, &c], &person);
    assert_eq!(current(&store, &held, &[&a, &b, &c]), set(&[&b, &c]));
    let d = revise(&mut store, &stated("unseen d"), &[&b, &c], &free);
    accept(&mut store, &[&d], &person);
    assert_eq!(current(&store, &held, &[&a, &b, &c, &d]), set(&[&d]));

    let a = claim(&mut store, &stated("chain a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("chain b"), &[&a], &free);
    let c = revise(&mut store, &stated("chain c"), &[&b], &free);
    assert_eq!(current(&store, &held, &[&a, &b, &c]), set(&[&a, &c]));
    accept(&mut store, &[&c], &person);
    assert_eq!(current(&store, &held, &[&a, &b, &c]), set(&[&c]));

    let a = claim(&mut store, &stated("restated a"));
    let b = revise(&mut store, &stated("restated b"), &[&a], &free);
    accept(&mut store, &[&a], &person);
    assert_eq!(current(&store, &held, &[&a, &b]), set(&[&a, &b]));
    revise(&mut store, &stated("restated a"), &[&b], &free);
    assert_eq!(
        current(&store, &held, &[&a, &b]),
        set(&[&a]),
        "the claim that is not accepted is replaced"
    );
    accept(&mut store, &[&b], &person);
    assert_eq!(current(&store, &held, &[&a, &b]), set(&[&a, &b]));

    let a = claim(&mut store, &stated("another's a"));
    accept(&mut store, &[&a], &person);
    let b = revise(&mut store, &stated("another's b"), &[&a], &other);
    accept(&mut store, &[&b], &person);
    assert_eq!(current(&store, &held, &[&a, &b]), set(&[&a, &b]));
    assert_eq!(
        current(&store, &[&free, &person, &other], &[&a, &b]),
        set(&[&b])
    );
}

#[test]
fn an_assignment_follows_the_revisions_of_its_claim_and_its_machine() {
    let mut store = store("reconcile-assignment", std::process::id());
    let (free, first, second) = (free(), worded("first"), worded("second"));
    let a = claim(&mut store, &stated("a"));
    assign(&mut store, &a, &first);
    accept(&mut store, &[&a], &first);
    let b = revise(&mut store, &stated("b"), &[&a], &free);
    let Machine::Bytes(command) = &second else {
        panic!("{second:?}")
    };
    crate::revise(
        &mut store,
        &Revision::Machine(command.clone()),
        &[id(&first)],
        &by(&free),
    )
    .unwrap();
    let pairs = |claims: &[&String], machine: &Machine| -> BTreeSet<(String, String)> {
        claims
            .iter()
            .map(|claim| ((*claim).clone(), id(machine)))
            .collect()
    };
    let alone = now(&store, &[&free, &first], SystemTime::now);
    assert_eq!(alone.assignment, pairs(&[&a, &b], &first));
    assert_eq!(
        (accepted(&alone), ask(&alone, UNEXECUTED)),
        (set(&[&a]), set(&[&b]))
    );
    let both = now(&store, &[&free, &first, &second], SystemTime::now);
    assert_eq!(both.assignment, pairs(&[&a, &b], &second));
    assert_eq!(
        (accepted(&both), ask(&both, UNEXECUTED)),
        (set(&[&a]), set(&[&a, &b])),
        "the revision owes an execution on every claim assigned to the machine it supersedes"
    );
    let later = now(&store, &[&free, &second], SystemTime::now);
    assert_eq!(later.assignment, pairs(&[&a, &b], &second));
    assert_eq!(accepted(&later), BTreeSet::new());
}

#[test]
fn a_change_in_the_fleet_reads_as_its_diff() {
    let mut store = store("reconcile-fleet", std::process::id());
    let (free, person, second, calculator) = (
        free(),
        worded("person"),
        worded("second"),
        worded("calculator"),
    );
    let held = [&free, &person, &calculator];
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
    let t0 = now(&store, &held, SystemTime::now)
        .actions
        .last()
        .unwrap()
        .id
        .clone();
    assert_eq!(
        accepted(&now(&store, &held, SystemTime::now)),
        set(&[
            &hundred, &rate, &capacity, &peak, &serves, &product, &margin
        ])
    );

    let ten = revise(
        &mut store,
        &stated("The fleet has 10 nodes"),
        &[&hundred],
        &free,
    );
    accept(&mut store, &[&ten], &person);
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    let t1 = now(&store, &held, SystemTime::now);
    assert_eq!(accepted(&t1), set(&[&ten, &rate, &peak, &product, &margin]));
    assert_eq!(ask(&t1, UNEXECUTED), set(&[&again]));
    assert_eq!(
        ask(&t1, "(accepted *)"),
        set(&[
            &hundred, &ten, &rate, &capacity, &peak, &serves, &product, &margin
        ]),
        "among every claim nothing stops being accepted"
    );

    execute(&mut store, &again, &calculator, b"no");
    let less = revise(
        &mut store,
        &stated("Capacity is 10,000"),
        &[&capacity],
        &free,
    );
    let smaller = revise(
        &mut store,
        &gives(&[&ten, &rate], Some(&less)),
        &[&again],
        &free,
    );
    accept(&mut store, &[&smaller], &calculator);
    let short = gives(&[&less, &peak], Some(&serves)).id();
    let t2 = now(&store, &held, SystemTime::now);
    assert_eq!(
        accepted(&t2),
        set(&[&ten, &rate, &less, &peak, &smaller, &margin])
    );
    assert_eq!(ask(&t2, UNEXECUTED), set(&[&short]));
    assert_eq!(
        &ask(&t2, CURRENT) & &set(&[&product, &again, &capacity]),
        BTreeSet::new(),
        "the claim accepted at t0 has an accepted revision through the rejected one"
    );

    execute(&mut store, &short, &calculator, b"no");
    let not = claim(&mut store, &gives(&[&less, &peak, &serves], None));
    assign(&mut store, &not, &calculator);
    accept(&mut store, &[&not], &calculator);
    let before = crate::reconcile(
        &store,
        &At::Action(&t0),
        &held.iter().map(|machine| id(machine)).collect(),
    )
    .unwrap();
    let t3 = now(&store, &held, SystemTime::now);
    let worse = crate::diff(&before, &t3);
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
    assert_eq!(crate::diff(&t3, &t3), []);

    let with = [&free, &person, &second, &calculator];
    let believed = now(&store, &with, SystemTime::now);
    let contradicted = |worse: &[crate::Worse]| -> BTreeSet<String> {
        worse
            .iter()
            .filter(|worse| {
                matches!(&worse.reason, Reason::Contradiction { not: named, .. } if *named == not)
            })
            .map(|worse| worse.claim.clone())
            .collect()
    };
    let costs = crate::diff(&t3, &believed);
    assert_eq!(contradicted(&costs), set(&[&less, &peak, &serves]));
    assert_eq!(
        costs.first().map(|worse| worse.cause.clone()),
        Some(BTreeSet::from([Cause::Machine {
            claim: serves.clone(),
            machine: id(&second)
        }])),
        "what believing the second person costs"
    );
    let earlier = crate::reconcile(
        &store,
        &At::Action(&t0),
        &with.iter().map(|machine| id(machine)).collect(),
    )
    .unwrap();
    let broke = crate::diff(&earlier, &believed);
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
                Cause::Execution {
                    claim: ten,
                    machine: id(&person)
                }
            ])
        ))
    );
    assert_eq!(
        crate::reconcile(&store, &At::Action("no such action"), &BTreeSet::new())
            .map(|read| read.actions.len())
            .map_err(|e| e.to_string()),
        Err(Error::NoAction("no such action".to_owned()).to_string())
    );
}
