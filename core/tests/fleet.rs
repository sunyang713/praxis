#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::delegate::{Abort, End};
use praxis_core::run::{self, Ran, Runner};
use praxis_core::standing::{self, Graph, Reason, Standing, Violation};
use praxis_core::store::{self, Event, Parts};
use rusqlite::Connection;
use std::collections::BTreeSet;
use std::num::NonZeroI32;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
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

fn stated(statement: &str) -> Parts {
    Parts {
        statement: statement.as_bytes().to_vec(),
        ..Parts::default()
    }
}

fn gives(premises: &[&String], conclusion: Option<&String>) -> Parts {
    Parts {
        statement: Vec::new(),
        premises: premises.iter().map(|id| (*id).clone()).collect(),
        conclusion: conclusion.cloned(),
    }
}

fn set(claims: &[&String]) -> BTreeSet<String> {
    claims.iter().map(|id| (*id).clone()).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Serves {
    AConclusionOnly,
    AlsoAcceptedByThePerson,
}

struct Fleet {
    log: Vec<Event>,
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

fn fleet(name: &str, serves_is: Serves, now: fn() -> Instant) -> Fleet {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("calculator"), CALCULATOR).unwrap();
    std::fs::set_permissions(
        dir.join("calculator"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    let machines = store::machines(&dir).unwrap();
    let calculator = machines.keys().next().unwrap().clone();
    let runner = Runner {
        holder: "test".into(),
        limit: Duration::from_secs(10),
        now,
    };
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
    let interface = store::interface("test", None);
    let person = store::Hash::of(&interface).to_string();
    let accept = |conn: &mut Connection, claim: &String| {
        store::execute(conn, claim, &interface, 0, b"").unwrap()
    };
    let last = |conn: &Connection| store::log(conn).unwrap().last().unwrap().seq;
    let queued = |conn: &Connection| store::live(conn).unwrap().queued;
    let entry = |claim: &String| (claim.clone(), calculator.clone());
    let ran = |claim: &String, end: End| Ran {
        claim: claim.clone(),
        machine: calculator.clone(),
        end,
    };
    let declined = End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()));

    let hundred = store::claim(&mut conn, &stated("The fleet has 100 nodes")).unwrap();
    let rate = store::claim(
        &mut conn,
        &stated("Each node serves 1,000 requests a second"),
    )
    .unwrap();
    let peak = store::claim(&mut conn, &stated("Peak load is 60,000")).unwrap();
    let capacity = store::claim(&mut conn, &stated("Capacity is 100,000")).unwrap();
    let serves = store::claim(&mut conn, &stated("The fleet serves peak load")).unwrap();
    let product = store::claim(&mut conn, &gives(&[&hundred, &rate], Some(&capacity))).unwrap();
    let margin = store::claim(&mut conn, &gives(&[&capacity, &peak], Some(&serves))).unwrap();
    accept(&mut conn, &hundred);
    accept(&mut conn, &rate);
    accept(&mut conn, &peak);
    (serves_is == Serves::AlsoAcceptedByThePerson).then(|| accept(&mut conn, &serves));
    store::enqueue(&mut conn, &[entry(&product), entry(&margin)]).unwrap();
    assert_eq!(
        run::reconcile(&mut conn, &runner, &machines).unwrap(),
        [ran(&product, End::Answered), ran(&margin, End::Answered)]
    );
    let t0 = last(&conn);

    let ten = store::revise(&mut conn, &stated("The fleet has 10 nodes"), &hundred).unwrap();
    accept(&mut conn, &ten);
    let t1 = last(&conn);
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    assert_eq!(queued(&conn), [entry(&again)]);

    assert_eq!(
        run::reconcile(&mut conn, &runner, &machines).unwrap(),
        [ran(&again, declined)]
    );
    let less = store::claim(&mut conn, &stated("Capacity is 10,000")).unwrap();
    let revised = store::revise(&mut conn, &gives(&[&ten, &rate], Some(&less)), &again).unwrap();
    store::enqueue(&mut conn, &[entry(&revised)]).unwrap();
    assert_eq!(
        store::revise(&mut conn, &stated("Capacity is 10,000"), &capacity).unwrap(),
        less
    );
    let short = gives(&[&less, &peak], Some(&serves)).id();
    assert_eq!(queued(&conn), [entry(&revised), entry(&short)]);
    assert_eq!(
        run::reconcile(&mut conn, &runner, &machines).unwrap(),
        [ran(&revised, End::Answered), ran(&short, declined)]
    );
    let t2 = store::log(&conn)
        .unwrap()
        .iter()
        .find(|event| event.claim == revised && event.detail.kind() == "execute")
        .unwrap()
        .seq;
    let not = store::claim(&mut conn, &gives(&[&less, &peak, &serves], None)).unwrap();
    store::enqueue(&mut conn, &[entry(&not)]).unwrap();
    assert_eq!(
        run::reconcile(&mut conn, &runner, &machines).unwrap(),
        [ran(&not, End::Answered)]
    );
    let t3 = last(&conn);
    assert_eq!(queued(&conn), []);

    Fleet {
        log: store::log(&conn).unwrap(),
        points: [t0, t1, t2, t3],
        person,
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
        .map(|seq| standing::at(&fleet.log, seq, &|_| true))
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
    let fleet = fleet("fleet-follows", Serves::AConclusionOnly, Instant::now);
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
    assert_eq!(standing::contradictions(&t3), BTreeSet::new());
    let accepted = Standing {
        accepted: true,
        ..Standing::default()
    };
    let diff = standing::diff(&t0, &t3);
    assert_eq!(
        diff.get(&fleet.serves),
        Some(&(Some(accepted), Some(Standing::default())))
    );
    assert_eq!(diff.get(&fleet.hundred), Some(&(Some(accepted), None)));
    assert_eq!(diff.get(&fleet.rate), None);
    let violations = standing::violations(&t0, &t3);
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
    assert_eq!(standing::contradictions(&t2), BTreeSet::new());
    assert_eq!(standing::contradictions(&t3), set(&[&fleet.not]));
    assert_eq!(
        standing::diff(&t0, &t3).get(&fleet.serves),
        Some(&(
            Some(Standing {
                accepted: true,
                ..Standing::default()
            }),
            Some(Standing {
                accepted: true,
                contradiction: true,
                ..Standing::default()
            })
        ))
    );
    let violations = standing::violations(&t0, &t3);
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
fn every_machine_queued_on_a_claim_runs_and_their_executions_may_leave_it_contested() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fleet-contested");
    std::fs::create_dir_all(&dir).unwrap();
    let machines: Vec<String> = [
        ("yes", "#!/bin/sh\nexit 0\n"),
        ("no", "#!/bin/sh\nexit 1\n"),
    ]
    .into_iter()
    .map(|(name, script)| {
        std::fs::write(dir.join(name), script).unwrap();
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
        store::Hash::of(script.as_bytes()).to_string()
    })
    .collect();
    let [yes, no]: [String; 2] = machines.try_into().unwrap();
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
    let claim = store::claim(&mut conn, &stated("The fleet has 100 nodes")).unwrap();
    store::enqueue(
        &mut conn,
        &[(claim.clone(), yes.clone()), (claim.clone(), no.clone())],
    )
    .unwrap();
    let runner = Runner {
        holder: "test".into(),
        limit: Duration::from_secs(10),
        now: Instant::now,
    };
    let ran = run::reconcile(&mut conn, &runner, &store::machines(&dir).unwrap()).unwrap();
    assert_eq!(
        ran.iter()
            .map(|ran| (ran.machine.clone(), ran.end == End::Answered))
            .collect::<Vec<_>>(),
        [(yes, true), (no, false)],
        "the second machine runs on a claim the first accepted"
    );
    let graph = standing::at(&store::log(&conn).unwrap(), i64::MAX, &|_| true);
    assert_eq!(graph.accepted, set(&[&claim]));
    assert_eq!(standing::contested(&graph), set(&[&claim]));
    assert_eq!(store::live(&conn).unwrap().queued, []);
}

#[test]
fn accepted_is_relative_to_the_executions_that_count() {
    let fleet = fleet("fleet-counts", Serves::AConclusionOnly, Instant::now);
    let [t0, ..] = fleet.points;
    let calculator_only = standing::at(&fleet.log, t0, &|execution| {
        execution.work.machine != fleet.person
    });
    assert_eq!(
        calculator_only.accepted,
        set(&[&fleet.product, &fleet.margin]),
        "no premise is accepted, so nothing follows"
    );
}
