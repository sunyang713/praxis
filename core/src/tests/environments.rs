#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{
    assign, by, claim, declare, execute, gives, head, now, person, revise, set, stated, store,
};
use crate::{Machine, Reason, Revision};
use std::collections::BTreeSet;

fn pending(graph: &crate::Graph) -> Vec<(String, String)> {
    graph.pending.iter().cloned().collect()
}

#[test]
fn accepted_is_relative_to_the_executions_that_count() {
    let mut store = store("env-relative", std::process::id());
    let [p, q] = [person("p"), person("q")];
    let a = claim(&mut store, &stated("a"));
    let only_p = declare(&mut store, &[by(&p)]);
    let only_q = declare(&mut store, &[by(&q)]);
    execute(&mut store, &a, &p, 0);
    assert_eq!(now(&store, &only_p).accepted, set(&[&a]));
    assert_eq!(now(&store, &only_q).accepted, BTreeSet::new());
    let none = crate::at(&store, head(&store).first().map(String::as_str), None).unwrap();
    assert_eq!(
        (none.environment, none.accepted),
        (None, BTreeSet::new()),
        "a store read in no environment accepts nothing"
    );
    execute(&mut store, &a, &q, 1);
    assert_eq!(
        now(&store, &only_q).sets.get("contested"),
        Some(&BTreeSet::new())
    );
    let both = declare(&mut store, &[by(&p), by(&q)]);
    assert_eq!(now(&store, &both).sets.get("contested"), Some(&set(&[&a])));
}

#[test]
fn a_pair_is_pending_where_its_machine_is_held_its_premises_accepted_and_it_has_not_run() {
    let mut store = store("env-pending", std::process::id());
    let [p, m] = [person("p"), person("machine")];
    let a = claim(&mut store, &stated("a"));
    let b = claim(&mut store, &stated("b"));
    let k = claim(&mut store, &gives(&[&a], Some(&b)));
    let held = declare(&mut store, &[by(&p), by(&m)]);
    let without = declare(&mut store, &[by(&p)]);
    assign(&mut store, &k, &by(&m));
    assert_eq!(pending(&now(&store, &held)), [], "a is not accepted");
    execute(&mut store, &a, &p, 0);
    assert_eq!(pending(&now(&store, &held)), [(k.clone(), m.clone())]);
    assert_eq!(pending(&now(&store, &without)), []);
    execute(&mut store, &k, &m, 1);
    assert_eq!(
        pending(&now(&store, &held)),
        [],
        "a pair whose machine has an execution on its claim is never pending again"
    );
    let a2 = revise(&mut store, &stated("a, revised"), &a);
    let k2 = gives(&[&a2], Some(&b)).id();
    assert_eq!(
        pending(&now(&store, &held)),
        [],
        "the claim built again needs its premise accepted"
    );
    execute(&mut store, &a2, &p, 0);
    assert_eq!(
        pending(&now(&store, &held)),
        [(k2.clone(), m.clone())],
        "a pair applies to every revision of its claim"
    );
    let assigned = now(&store, &held).pairs;
    let parents = head(&store);
    crate::unassign(
        &mut store,
        &parents,
        &assigned
            .iter()
            .map(|pair| pair.assign.clone())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    assert_eq!(pending(&now(&store, &held)), []);
    assert_eq!(
        now(&store, &held).sets.get("pending"),
        Some(&BTreeSet::new()),
        "an unassign changes what runs"
    );
}

#[test]
fn an_assign_on_another_branch_survives_the_merge_of_an_unassign() {
    let mut store = store("env-or-set", std::process::id());
    let m = person("machine");
    let a = claim(&mut store, &stated("a"));
    let environment = declare(&mut store, &[by(&m)]);
    let first = assign(&mut store, &a, &by(&m));
    let fork = head(&store);
    let removed = crate::unassign(&mut store, &fork, std::slice::from_ref(&first)).unwrap();
    let added = crate::assign(&mut store, &fork, &a, &by(&m)).unwrap();
    let read = |store: &crate::Store, event: &Option<String>| {
        crate::at(store, event.as_deref(), Some(&environment))
            .unwrap()
            .pairs
            .into_iter()
            .map(|pair| pair.assign)
            .collect::<Vec<_>>()
    };
    assert_eq!(read(&store, &removed.event), Vec::<String>::new());
    assert_eq!(
        read(&store, &added.event),
        [first.clone(), added.id.clone()]
    );
    let merged = crate::claim(
        &mut store,
        &[removed.event.unwrap(), added.event.unwrap()],
        &stated("b"),
    )
    .unwrap();
    assert_eq!(read(&store, &merged.event), [added.id]);
}

#[test]
fn a_revision_of_an_environment_or_a_machine_replaces_it_in_every_reading() {
    let mut store = store("env-revised", std::process::id());
    let [p, q] = [person("p"), person("q")];
    let a = claim(&mut store, &stated("a"));
    let first = declare(&mut store, &[by(&p)]);
    let parents = head(&store);
    let second = crate::revise(
        &mut store,
        &parents,
        &Revision::Environment(vec![by(&p), by(&q)]),
        &first,
    )
    .unwrap()
    .id;
    let graph = now(&store, &first);
    assert_eq!(
        (graph.environment, graph.environments, graph.machines),
        (
            Some(second.clone()),
            vec![second.clone()],
            [p.clone(), q.clone()].into_iter().collect()
        )
    );
    execute(&mut store, &a, &p, 0);
    let parents = head(&store);
    let script = b"#!/bin/sh\nexit 0\n".to_vec();
    let revised = crate::revise(&mut store, &parents, &Revision::Machine(script), &p)
        .unwrap()
        .id;
    let parents = head(&store);
    let third = crate::revise(
        &mut store,
        &parents,
        &Revision::Environment(vec![Machine::Hash(revised)]),
        &second,
    )
    .unwrap()
    .id;
    assert_eq!(
        now(&store, &third).accepted,
        set(&[&a]),
        "an execution counts where an environment holds a revision of its machine"
    );
}

#[test]
fn a_what_if_finds_the_contradiction_the_environment_that_acts_never_reaches() {
    let mut store = store("env-what-if", std::process::id());
    let [pharmacist, table, what_if] = [person("pharmacist"), person("table"), person("what-if")];
    let warfarin = claim(&mut store, &stated("The patient takes warfarin"));
    let aspirin = claim(&mut store, &stated("The patient takes high-dose aspirin"));
    let not = claim(&mut store, &gives(&[&warfarin, &aspirin], None));
    assign(&mut store, &not, &by(&table));
    let acts = declare(&mut store, &[by(&pharmacist), by(&table)]);
    let supposes = declare(&mut store, &[by(&pharmacist), by(&table), by(&what_if)]);
    execute(&mut store, &warfarin, &pharmacist, 0);
    execute(&mut store, &aspirin, &what_if, 0);
    assert_eq!(pending(&now(&store, &acts)), []);
    assert_eq!(
        pending(&now(&store, &supposes)),
        [(not.clone(), table.clone())]
    );
    execute(&mut store, &not, &table, 0);
    assert_eq!(
        now(&store, &supposes).sets.get("contradiction"),
        Some(&set(&[&warfarin, &aspirin]))
    );
    assert_eq!(
        now(&store, &acts).sets.get("contradiction"),
        Some(&BTreeSet::new())
    );
}

#[test]
fn a_change_in_the_fleet_reads_as_violations_with_the_revision_as_their_cause() {
    let mut store = store("env-fleet", std::process::id());
    let [person, calculator] = [person("person"), person("calculator")];
    let [nodes, rate, capacity, peak, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000 requests a second",
        "Capacity is 100,000",
        "Peak load is 60,000",
        "The fleet serves peak load",
    ]
    .map(|statement| claim(&mut store, &stated(statement)));
    let product = claim(&mut store, &gives(&[&nodes, &rate], Some(&capacity)));
    let margin = claim(&mut store, &gives(&[&capacity, &peak], Some(&serves)));
    let environment = declare(&mut store, &[by(&person), by(&calculator)]);
    [&nodes, &rate, &peak]
        .into_iter()
        .for_each(|claim| drop(execute(&mut store, claim, &person, 0)));
    [&product, &margin]
        .into_iter()
        .for_each(|claim| drop(execute(&mut store, claim, &calculator, 0)));
    let t0 = now(&store, &environment);
    assert_eq!(t0.accepted.len(), 7);
    let ten = revise(&mut store, &stated("The fleet has 10 nodes"), &nodes);
    execute(&mut store, &ten, &person, 0);
    let t1 = now(&store, &environment);
    let violations = crate::diff(&t0, &t1);
    assert_eq!(
        violations
            .iter()
            .map(|violation| (violation.claim.clone(), violation.cause.clone()))
            .collect::<Vec<_>>(),
        [&capacity, &serves]
            .into_iter()
            .map(|claim| (claim.clone(), set(&[&ten])))
            .collect::<Vec<_>>()
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>()
            .into_iter()
            .collect::<Vec<_>>()
    );
    assert_eq!(
        violations
            .iter()
            .map(|violation| violation.reason.clone())
            .collect::<Vec<_>>(),
        [Reason::NoLongerFollows, Reason::NoLongerFollows]
    );
    execute(&mut store, &serves, &person, 0);
    let ten_k = claim(&mut store, &stated("Capacity is 10,000"));
    let not = claim(&mut store, &gives(&[&ten_k, &peak, &serves], None));
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    let parents = head(&store);
    crate::revise(
        &mut store,
        &parents,
        &Revision::Claim(gives(&[&ten, &rate], Some(&ten_k))),
        &again,
    )
    .unwrap();
    let recomputed = gives(&[&ten, &rate], Some(&ten_k)).id();
    execute(&mut store, &recomputed, &calculator, 0);
    execute(&mut store, &not, &calculator, 0);
    let t3 = now(&store, &environment);
    let contradicted: Vec<(String, Reason)> = crate::diff(&t0, &t3)
        .into_iter()
        .filter(|violation| matches!(violation.reason, Reason::Contradiction { .. }))
        .map(|violation| (violation.claim, violation.reason))
        .collect();
    assert_eq!(
        contradicted,
        [&peak, &serves]
            .into_iter()
            .map(|claim| {
                (
                    claim.clone(),
                    Reason::Contradiction {
                        not: not.clone(),
                        with: set(&[&ten_k, &peak, &serves])
                            .into_iter()
                            .filter(|other| other != claim)
                            .collect(),
                    },
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>()
            .into_iter()
            .collect::<Vec<_>>()
    );
    assert_eq!(
        crate::diff(&t0, &t3)
            .into_iter()
            .find(|violation| violation.claim == serves
                && matches!(violation.reason, Reason::Contradiction { .. }))
            .map(|violation| violation.provenance.ends.contains(&ten)),
        Some(true),
        "the provenance runs down to the person's revision"
    );
}
