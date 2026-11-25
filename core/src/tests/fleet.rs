#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{gives, machine, now, person, set, stated, store};
use crate::cas::Hash;
use crate::context::records;
use crate::{Abort, End, Graph, Point, Reason, Standing, Store, Violation};
use std::collections::BTreeSet;
use std::num::NonZeroI32;
use std::time::{Duration, Instant};

const CALCULATOR: &str = r#"#!/bin/sh
input=$(cat)
number() { printf '%s\n' "$input" | sed -n "s/^$1 \([0-9,]*\)$2\$/\1/p" | tr -d ,; }
nodes=$(number 'The fleet has' ' nodes')
rate=$(number 'Each node serves' ' requests a second')
capacity=$(number 'Capacity is' '')
peak=$(number 'Peak load is' '')
concludes=$(printf '%s\n' "$input" | grep -c '^conclusion ')
if [ -n "$nodes" ] && [ -n "$rate" ]; then
  echo "$((nodes * rate))"
  [ "$((nodes * rate))" = "$capacity" ]
elif [ -n "$capacity" ] && [ -n "$peak" ] && [ "$concludes" = 1 ]; then
  echo "$capacity against $peak"
  [ "$capacity" -ge "$peak" ]
elif [ -n "$capacity" ] && [ -n "$peak" ]; then
  echo "$capacity against $peak"
  [ "$capacity" -lt "$peak" ]
else
  exit 2
fi
"#;

const LIMIT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Serves {
    AConclusionOnly,
    AlsoAcceptedByThePerson,
}

struct Fleet {
    store: Store,
    points: [i64; 4],
    person: String,
    calculator: String,
    hundred: String,
    ten: String,
    rate: String,
    peak: String,
    capacity: String,
    less: String,
    serves: String,
    product: String,
    again: String,
    revised: String,
    margin: String,
    not: String,
}

fn fleet(name: &str, pid: u32, serves_is: Serves, clock: fn() -> Instant) -> Fleet {
    let mut store = store(name, pid);
    let calculator = machine(&store, "calculator", CALCULATOR);
    let by = person("test");
    let accept = |store: &mut Store, claim: &String| {
        crate::execute(store, claim, &by, 0, b"").unwrap();
    };
    let entry = |claim: &String| (claim.clone(), calculator.clone());
    let ended = |claim: &String, end: End| (claim.clone(), calculator.clone(), end);
    let declined = End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()));

    let hundred = crate::claim(&mut store, &stated("The fleet has 100 nodes")).unwrap();
    let rate = crate::claim(
        &mut store,
        &stated("Each node serves 1,000 requests a second"),
    )
    .unwrap();
    let peak = crate::claim(&mut store, &stated("Peak load is 60,000")).unwrap();
    let capacity = crate::claim(&mut store, &stated("Capacity is 100,000")).unwrap();
    let serves = crate::claim(&mut store, &stated("The fleet serves peak load")).unwrap();
    let product = crate::claim(&mut store, &gives(&[&hundred, &rate], Some(&capacity))).unwrap();
    let margin = crate::claim(&mut store, &gives(&[&capacity, &peak], Some(&serves))).unwrap();
    accept(&mut store, &hundred);
    accept(&mut store, &rate);
    accept(&mut store, &peak);
    (serves_is == Serves::AlsoAcceptedByThePerson).then(|| accept(&mut store, &serves));
    crate::enqueue(&mut store, &[entry(&product), entry(&margin)]).unwrap();
    assert_eq!(
        crate::reconcile(&mut store, "test", LIMIT, clock).unwrap(),
        [
            ended(&product, End::Answered),
            ended(&margin, End::Answered)
        ]
    );
    let t0 = now(&store).seq;

    let ten = crate::revise(&mut store, &stated("The fleet has 10 nodes"), &hundred).unwrap();
    accept(&mut store, &ten);
    let t1 = now(&store).seq;
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    assert_eq!(now(&store).queued, [entry(&again)]);

    assert_eq!(
        crate::reconcile(&mut store, "test", LIMIT, clock).unwrap(),
        [ended(&again, declined)]
    );
    let less = crate::claim(&mut store, &stated("Capacity is 10,000")).unwrap();
    let revised = crate::revise(&mut store, &gives(&[&ten, &rate], Some(&less)), &again).unwrap();
    crate::enqueue(&mut store, &[entry(&revised)]).unwrap();
    assert_eq!(
        crate::revise(&mut store, &stated("Capacity is 10,000"), &capacity).unwrap(),
        less
    );
    let short = gives(&[&less, &peak], Some(&serves)).id();
    assert_eq!(now(&store).queued, [entry(&revised), entry(&short)]);
    assert_eq!(
        crate::reconcile(&mut store, "test", LIMIT, clock).unwrap(),
        [ended(&revised, End::Answered), ended(&short, declined)]
    );
    let t2 = now(&store)
        .events
        .iter()
        .find(|event| event.claim == revised && event.detail.kind() == "execute")
        .unwrap()
        .seq;
    let not = crate::claim(&mut store, &gives(&[&less, &peak, &serves], None)).unwrap();
    crate::enqueue(&mut store, &[entry(&not)]).unwrap();
    assert_eq!(
        crate::reconcile(&mut store, "test", LIMIT, clock).unwrap(),
        [ended(&not, End::Answered)]
    );
    let t3 = now(&store).seq;
    assert_eq!(now(&store).queued, []);

    Fleet {
        store,
        points: [t0, t1, t2, t3],
        person: Hash::of(&records([("interface", b"test 3f9a2c".as_slice())])).to_string(),
        calculator: calculator.clone(),
        hundred,
        ten,
        rate,
        peak,
        capacity,
        less,
        serves,
        product,
        again,
        revised,
        margin,
        not,
    }
}

fn points(fleet: &Fleet) -> [Graph; 4] {
    fleet
        .points
        .map(|seq| crate::at(&fleet.store, Point::At(seq), &|_| true).unwrap())
}

fn print(graph: &Graph, violation: &Violation) -> String {
    let statement = |claim: &String| {
        graph.claims.get(claim).map_or_else(String::new, |parts| {
            String::from_utf8_lossy(&parts.statement).into_owned()
        })
    };
    let named = |claims: &BTreeSet<String>| {
        claims
            .iter()
            .map(statement)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(" · ")
    };
    format!(
        "violation: {}\n  {}\n  cause: {}\n",
        statement(&violation.claim),
        match &violation.reason {
            Reason::NoLongerFollows => String::from("no longer follows"),
            Reason::Contradiction { with, .. } => format!("cannot stand with: {}", named(with)),
        },
        named(&violation.cause)
    )
}

#[test]
fn a_conclusion_that_no_longer_follows_is_a_violation_whose_cause_is_the_revision() {
    let fleet = fleet(
        "fleet-follows",
        std::process::id(),
        Serves::AConclusionOnly,
        Instant::now,
    );
    let [t0, t1, t2, t3] = points(&fleet);
    assert_eq!(
        t0.accepted,
        set(&[
            &fleet.hundred,
            &fleet.rate,
            &fleet.peak,
            &fleet.capacity,
            &fleet.serves,
            &fleet.product,
            &fleet.margin
        ])
    );
    assert_eq!(t0.current, t0.accepted);
    assert_eq!(
        t1.accepted,
        set(&[
            &fleet.ten,
            &fleet.rate,
            &fleet.peak,
            &fleet.product,
            &fleet.margin
        ]),
        "the claim accepted at t0 is not replaced yet and concludes nothing"
    );
    assert!(t1.current.contains(&fleet.again) && !t1.current.contains(&fleet.hundred));
    assert_eq!(
        t2.accepted,
        set(&[
            &fleet.ten,
            &fleet.rate,
            &fleet.peak,
            &fleet.revised,
            &fleet.less,
            &fleet.margin
        ])
    );
    assert!(
        t2.current
            .is_disjoint(&set(&[&fleet.product, &fleet.again, &fleet.capacity])),
        "each is replaced by a revision"
    );
    assert_eq!(
        t3.accepted,
        set(&[
            &fleet.ten,
            &fleet.rate,
            &fleet.peak,
            &fleet.revised,
            &fleet.less,
            &fleet.margin,
            &fleet.not
        ])
    );
    assert_eq!(t3.sets.get("contradiction"), Some(&BTreeSet::new()));
    let accepted = Standing {
        accepted: true,
        ..Standing::default()
    };
    assert_eq!(
        (
            t0.standing.get(&fleet.serves),
            t3.standing.get(&fleet.serves)
        ),
        (Some(&accepted), Some(&Standing::default()))
    );
    assert_eq!(
        (
            t0.standing.get(&fleet.hundred),
            t3.standing.get(&fleet.hundred)
        ),
        (Some(&accepted), None)
    );
    assert_eq!(t0.standing.get(&fleet.rate), t3.standing.get(&fleet.rate));
    let violations = crate::diff(&t0, &t3);
    let printed: String = violations
        .iter()
        .map(|violation| print(&t3, violation))
        .collect();
    println!("diff t0 t3\n{printed}");
    assert_eq!(
        printed,
        "violation: The fleet serves peak load\n  no longer follows\n  cause: The fleet has 10 nodes\n"
    );
    assert_eq!(
        violations.first().unwrap().provenance.ends,
        set(&[&fleet.hundred, &fleet.rate, &fleet.peak])
    );
}

#[test]
fn a_claim_newly_in_a_contradiction_is_a_violation_whose_cause_is_the_revision() {
    let fleet = fleet(
        "fleet-contradiction",
        std::process::id(),
        Serves::AlsoAcceptedByThePerson,
        Instant::now,
    );
    let [t0, t1, t2, t3] = points(&fleet);
    assert!(
        [&t0, &t1, &t2, &t3]
            .iter()
            .all(|graph| graph.accepted.contains(&fleet.serves)),
        "the person's accept stands at every point"
    );
    assert_eq!(t2.sets.get("contradiction"), Some(&BTreeSet::new()));
    assert_eq!(
        t3.sets.get("contradiction"),
        Some(&set(&[&fleet.less, &fleet.peak, &fleet.serves]))
    );
    assert_eq!(
        t3.standing.get(&fleet.serves),
        Some(&Standing {
            accepted: true,
            contradiction: true,
            ..Standing::default()
        })
    );
    let violations = crate::diff(&t0, &t3);
    assert_eq!(
        violations
            .iter()
            .map(|violation| violation.claim.clone())
            .collect::<BTreeSet<_>>(),
        set(&[&fleet.serves, &fleet.peak]),
        "each premise of the NOT that was accepted at t0"
    );
    let narrowed = violations
        .iter()
        .find(|violation| violation.claim == fleet.serves)
        .unwrap();
    let printed = print(&t3, narrowed);
    println!("diff t0 t3\n{printed}");
    assert_eq!(
        printed,
        "violation: The fleet serves peak load\n  cannot stand with: Capacity is 10,000 · Peak load is 60,000\n  cause: The fleet has 10 nodes\n"
    );
    assert_eq!(
        narrowed.provenance.ends,
        set(&[&fleet.serves, &fleet.peak, &fleet.rate, &fleet.ten])
    );
    assert_eq!(
        narrowed.provenance.accepts,
        [
            (&fleet.not, &fleet.calculator),
            (&fleet.revised, &fleet.calculator),
            (&fleet.serves, &fleet.person),
            (&fleet.peak, &fleet.person),
            (&fleet.rate, &fleet.person),
            (&fleet.ten, &fleet.person),
        ]
        .into_iter()
        .map(|(claim, machine)| (claim.clone(), machine.clone()))
        .collect(),
        "each accept on the provenance names its claim and its machine"
    );
}

#[test]
fn every_machine_queued_on_a_claim_executes_and_their_executions_may_leave_it_contested() {
    let mut store = store("fleet-contested", std::process::id());
    let yes = machine(&store, "yes", "#!/bin/sh\nexit 0\n");
    let no = machine(&store, "no", "#!/bin/sh\nexit 1\n");
    let claim = crate::claim(&mut store, &stated("The fleet has 100 nodes")).unwrap();
    crate::enqueue(
        &mut store,
        &[(claim.clone(), yes.clone()), (claim.clone(), no.clone())],
    )
    .unwrap();
    let ended = crate::reconcile(&mut store, "test", LIMIT, Instant::now).unwrap();
    assert_eq!(
        ended
            .iter()
            .map(|(_, machine, end)| (machine.clone(), *end == End::Answered))
            .collect::<Vec<_>>(),
        [(yes, true), (no, false)],
        "the second machine executes on a claim the first accepted"
    );
    let graph = now(&store);
    assert_eq!(graph.accepted, set(&[&claim]));
    assert_eq!(graph.sets.get("contested"), Some(&set(&[&claim])));
    assert_eq!(graph.queued, []);
}

#[test]
fn accepted_is_relative_to_the_executions_that_count() {
    let fleet = fleet(
        "fleet-counts",
        std::process::id(),
        Serves::AConclusionOnly,
        Instant::now,
    );
    let [t0, ..] = fleet.points;
    let calculator_only = crate::at(&fleet.store, Point::At(t0), &|execution| {
        execution.work.machine != fleet.person
    })
    .unwrap();
    assert_eq!(
        calculator_only.accepted,
        set(&[&fleet.product, &fleet.margin]),
        "no premise is accepted, so nothing follows"
    );
}
