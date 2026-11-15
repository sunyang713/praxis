//! The reads a runner makes before it runs a claim (the request, and each
//! dependency's request, proof, and truth), and the reads an interface
//! makes: the snapshot, the log, and the graph as of any event.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_graph::{Compose, Entry, Error, Event, Ref, Snapshot, Upstream, Work};
use rusqlite::Connection;
use std::collections::BTreeSet;

// A work whose four hashes all derive from its answer's.
fn work(answer: &str) -> Work {
    Work {
        machine: format!("{answer}'s machine"),
        context: format!("{answer}'s context"),
        trace: format!("{answer}'s trace"),
        answer: answer.to_owned(),
    }
}

#[test]
fn a_claim_reads_its_request_and_its_dependencies() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    let root = praxis_graph::claim(&mut conn, "ship X").unwrap();
    let [design, build]: [String; 2] = praxis_graph::compose(
        &mut conn,
        &root,
        &Compose {
            claims: vec!["design X".into(), "build X".into()],
            deps: vec![(Ref::New(1), Ref::New(0))],
            ..Compose::default()
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    assert_eq!(praxis_graph::request(&conn, &build).unwrap(), "build X");
    assert!(matches!(
        praxis_graph::request(&conn, "px-none"),
        Err(Error::NoClaim(id)) if id == "px-none"
    ));
    let upstream = |answer: Option<&str>, accepted| Upstream {
        claim: design.clone(),
        request: "design X".into(),
        answer: answer.map(str::to_owned),
        accepted,
    };
    assert_eq!(
        praxis_graph::dependencies(&conn, &build).unwrap(),
        [upstream(None, false)]
    );
    praxis_graph::prove(&mut conn, &design, &work("the design's hash")).unwrap();
    assert_eq!(
        praxis_graph::dependencies(&conn, &build).unwrap(),
        [upstream(Some("the design's hash"), false)]
    );
    praxis_graph::accept(&mut conn, &design).unwrap();
    assert_eq!(
        praxis_graph::dependencies(&conn, &build).unwrap(),
        [upstream(Some("the design's hash"), true)]
    );
    assert_eq!(praxis_graph::dependencies(&conn, &design).unwrap(), []);
}

#[test]
fn a_snapshot_holds_every_projection_and_survives_a_rebuild() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    assert_eq!(praxis_graph::snapshot(&conn).unwrap().seq, 0);
    let root = praxis_graph::claim(&mut conn, "ship X").unwrap();
    // Ten parts, so ids run past px-9: creation order is not text order.
    let [first, second, ..]: [String; 10] = praxis_graph::compose(
        &mut conn,
        &root,
        &Compose {
            claims: (1..=10).map(|k| format!("part {k}")).collect(),
            parts: (0..10)
                .map(|i| (Ref::New(i), Ref::Existing(root.clone())))
                .collect(),
            deps: vec![(Ref::New(1), Ref::New(0))],
            ..Compose::default()
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    praxis_graph::prove(&mut conn, &first, &work("first's hash")).unwrap();
    praxis_graph::prove(&mut conn, &second, &work("second's hash")).unwrap();
    praxis_graph::accept(&mut conn, &first).unwrap();
    let fresh = praxis_graph::snapshot(&conn).unwrap();
    assert_eq!(fresh.seq, 5);
    assert_eq!(
        fresh
            .claims
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        (1..=11).map(|k| format!("px-{k}")).collect::<Vec<_>>()
    );
    assert_eq!(
        fresh.claims.iter().map(|c| c.request.as_str()).nth(2),
        Some("part 2")
    );
    assert_eq!(fresh.part.len(), 10);
    assert_eq!(fresh.dependency, [(second.clone(), first.clone())].into());
    assert_eq!(fresh.truth, [first.clone()].into());
    assert_eq!(fresh.proof.len(), 2);
    assert!(fresh.stale.is_empty());
    assert!(fresh.leased.is_empty());

    // Re-proving what `second` was proven against leaves `second` stale.
    praxis_graph::prove(&mut conn, &first, &work("first's new hash")).unwrap();
    let token = praxis_graph::acquire(&conn, &second, "a test", std::time::Duration::from_secs(60))
        .unwrap();
    let moved = praxis_graph::snapshot(&conn).unwrap();
    assert_eq!(moved.stale, [second.clone()].into());
    assert_eq!(moved.leased, [second.clone()].into());

    praxis_graph::rebuild(&mut conn).unwrap();
    assert_eq!(praxis_graph::snapshot(&conn).unwrap(), moved);
    praxis_graph::release(&conn, token).unwrap();
    assert!(praxis_graph::snapshot(&conn).unwrap().leased.is_empty());
}

#[test]
fn the_log_reads_back_each_event_with_the_claims_it_names() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    let root = praxis_graph::claim(&mut conn, "ship X").unwrap();
    let [build]: [String; 1] = praxis_graph::compose(
        &mut conn,
        &root,
        &Compose {
            claims: vec!["build X".into()],
            parts: vec![(Ref::New(0), Ref::Existing(root.clone()))],
            ..Compose::default()
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    praxis_graph::revise(&mut conn, &build, "build X in Rust").unwrap();
    praxis_graph::prove(&mut conn, &build, &work("the build's hash")).unwrap();
    praxis_graph::accept(&mut conn, &build).unwrap();
    praxis_graph::reject(&mut conn, &build).unwrap();
    let log = praxis_graph::log(&conn).unwrap();
    assert_eq!(
        log.iter()
            .map(|entry| (entry.seq, entry.claim.as_str(), entry.event.clone()))
            .collect::<Vec<_>>(),
        [
            (
                1,
                root.as_str(),
                Event::Claim {
                    request: "ship X".into()
                }
            ),
            (
                2,
                root.as_str(),
                Event::Compose {
                    claims: vec![(build.clone(), "build X".into())],
                    parts: vec![(build.clone(), root.clone())],
                    deps: vec![],
                    supersedes: vec![],
                }
            ),
            (
                3,
                build.as_str(),
                Event::Revise {
                    request: "build X in Rust".into()
                }
            ),
            (4, build.as_str(), Event::Prove(work("the build's hash"))),
            (5, build.as_str(), Event::Accept),
            (6, build.as_str(), Event::Reject),
        ]
    );
    let history = |claim: &str| -> Vec<i64> {
        log.iter()
            .filter(|entry| entry.names().contains(claim))
            .map(|entry| entry.seq)
            .collect()
    };
    assert_eq!(history(&root), [1, 2]);
    assert_eq!(history(&build), [2, 3, 4, 5, 6]);
    assert!(log.iter().all(|entry: &Entry| entry.ts.ends_with('Z')));
    assert_eq!(
        log.get(1).map(Entry::names),
        Some(BTreeSet::from([root.as_str(), build.as_str()]))
    );
}

#[test]
fn a_prefix_of_the_log_replays_to_the_graph_as_it_stood() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    // The snapshot after each write; each holds the seq it stood at.
    let root = praxis_graph::claim(&mut conn, "ship X").unwrap();
    let after_claim = praxis_graph::snapshot(&conn).unwrap();
    let [design, build]: [String; 2] = praxis_graph::compose(
        &mut conn,
        &root,
        &Compose {
            claims: vec!["design X".into(), "build X".into()],
            parts: vec![
                (Ref::New(0), Ref::Existing(root.clone())),
                (Ref::New(1), Ref::Existing(root.clone())),
            ],
            deps: vec![(Ref::New(1), Ref::New(0))],
            ..Compose::default()
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    let after_compose = praxis_graph::snapshot(&conn).unwrap();
    let writes: [Box<dyn Fn(&mut Connection)>; 6] = [
        Box::new(|conn| praxis_graph::prove(conn, &design, &work("design 1")).unwrap()),
        Box::new(|conn| praxis_graph::accept(conn, &design).unwrap()),
        Box::new(|conn| praxis_graph::prove(conn, &build, &work("build 1")).unwrap()),
        Box::new(|conn| praxis_graph::revise(conn, &design, "design X again").unwrap()),
        Box::new(|conn| praxis_graph::prove(conn, &design, &work("design 2")).unwrap()),
        Box::new(|conn| praxis_graph::reject(conn, &root).unwrap()),
    ];
    let rest: Vec<Snapshot> = writes
        .iter()
        .map(|write| {
            write(&mut conn);
            praxis_graph::snapshot(&conn).unwrap()
        })
        .collect();
    let stood: Vec<Snapshot> = [after_claim, after_compose]
        .into_iter()
        .chain(rest)
        .collect();
    assert_eq!(stood.last().map(|s| s.seq), Some(8));
    stood.iter().for_each(|then| {
        assert_eq!(
            &praxis_graph::at(&conn, then.seq).unwrap(),
            then,
            "seq {}",
            then.seq
        );
    });
    let empty = praxis_graph::at(&conn, 0).unwrap();
    assert_eq!((empty.seq, empty.claims.len()), (0, 0));
    // The revise leaves design's proof stale; design's new answer then
    // leaves build's stale.
    let stale = |seq: i64| {
        stood
            .iter()
            .find(|then| then.seq == seq)
            .map(|then| then.stale.clone())
    };
    assert_eq!(stale(6), Some([design.clone()].into()));
    assert_eq!(stale(7), Some([build.clone()].into()));
}

// The queue (PD58): a claim is queued while its latest entry is later than
// its latest work's start, or it has no work, each at the place of its first
// entry since; a run that starts uses its entries up, a failed one too. The
// table refuses an update and a delete; a rebuild leaves it, and no past
// snapshot holds it.
#[test]
fn a_claim_is_queued_until_a_run_starts_after_its_entries() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    let [a, b, c] = ["a", "b", "c"].map(|request| praxis_graph::claim(&mut conn, request).unwrap());
    let queued = |conn: &Connection| praxis_graph::snapshot(conn).unwrap().queued;
    assert!(queued(&conn).is_empty());
    // b's second entry keeps its first one's place.
    praxis_graph::enqueue(&mut conn, &[b.clone(), a.clone()]).unwrap();
    praxis_graph::enqueue(&mut conn, &[c.clone(), b.clone()]).unwrap();
    assert_eq!(queued(&conn), [b.clone(), a.clone(), c.clone()]);
    // A run on b starts after its entries and fails.
    let started = praxis_graph::now(&conn).unwrap();
    let failed = praxis_graph::End::Exit(std::num::NonZeroI32::new(1).unwrap());
    praxis_graph::record(&conn, &b, &work("b's"), failed, started).unwrap();
    assert_eq!(queued(&conn), [a.clone(), c.clone()]);
    // Enqueued after that start, b is queued again, last; a work that began
    // before the entry, a person's prove whose prompt opened then, leaves it.
    std::thread::sleep(std::time::Duration::from_millis(5));
    praxis_graph::enqueue(&mut conn, std::slice::from_ref(&b)).unwrap();
    praxis_graph::record(
        &conn,
        &b,
        &work("b's"),
        praxis_graph::End::Answered,
        started,
    )
    .unwrap();
    assert_eq!(queued(&conn), [a.clone(), c.clone(), b.clone()]);
    // A claim that does not exist refuses the whole enqueue.
    assert!(matches!(
        praxis_graph::enqueue(&mut conn, &[a.clone(), "px-9".into()]),
        Err(Error::NoClaim(id)) if id == "px-9"
    ));
    let rows = |conn: &Connection| {
        conn.query_row("SELECT count(*) FROM queue", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(rows(&conn), 5);
    assert!(conn.execute("DELETE FROM queue", []).is_err());
    assert!(conn.execute("UPDATE queue SET ts = ''", []).is_err());
    praxis_graph::rebuild(&mut conn).unwrap();
    assert_eq!(queued(&conn), [a, c, b]);
    assert!(praxis_graph::at(&conn, 3).unwrap().queued.is_empty());
}

// A run uses up the entries before its start, its lease's start, and its
// claim is queued while it is in flight, first, by when its run started
// (PD64). A run killed before its end records nothing; once its lease lapses
// its claim is not queued, and a later lease does not bring its entries
// back. An entry made in flight outlasts the run.
#[test]
fn a_run_uses_up_the_entries_before_its_start_and_is_queued_in_flight() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    let [a, b] = ["a", "b"].map(|request| praxis_graph::claim(&mut conn, request).unwrap());
    let queued = |conn: &Connection| praxis_graph::snapshot(conn).unwrap().queued;
    let pause = || std::thread::sleep(std::time::Duration::from_millis(5));
    praxis_graph::enqueue(&mut conn, &[a.clone(), b.clone()]).unwrap();
    // In flight: queued and leased.
    let killed =
        praxis_graph::acquire(&conn, &a, "run", std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(queued(&conn), [a.clone(), b.clone()]);
    assert!(praxis_graph::snapshot(&conn).unwrap().leased.contains(&a));
    // Killed: its lease lapses with nothing recorded, and a is used up.
    std::thread::sleep(std::time::Duration::from_millis(80));
    assert_eq!(queued(&conn), [b.clone()]);
    // Queued again and taken again, at the next epoch: in flight, first; an
    // entry made in flight leaves it there once, and queues a again after
    // the run that answered.
    pause();
    praxis_graph::enqueue(&mut conn, std::slice::from_ref(&a)).unwrap();
    assert_eq!(queued(&conn), [b.clone(), a.clone()]);
    pause();
    let run = praxis_graph::acquire(&conn, &a, "run", std::time::Duration::from_secs(60)).unwrap();
    assert_eq!((killed.epoch(), run.epoch()), (1, 2));
    let started = praxis_graph::now(&conn).unwrap();
    assert_eq!(queued(&conn), [a.clone(), b.clone()]);
    pause();
    praxis_graph::enqueue(&mut conn, std::slice::from_ref(&a)).unwrap();
    assert_eq!(queued(&conn), [a.clone(), b.clone()]);
    praxis_graph::record(
        &conn,
        &a,
        &work("a's"),
        praxis_graph::End::Answered,
        started,
    )
    .unwrap();
    praxis_graph::release(&conn, run).unwrap();
    assert_eq!(queued(&conn), [b, a]);
}
