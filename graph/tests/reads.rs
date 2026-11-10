//! The reads a runner makes before it runs a claim: the request, and each
//! dependency's request, material, and truth.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_graph::{Compose, Error, Ref, Upstream};
use rusqlite::Connection;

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
    let upstream = |form: Option<&str>, accepted| Upstream {
        claim: design.clone(),
        request: "design X".into(),
        form: form.map(str::to_owned),
        accepted,
    };
    assert_eq!(
        praxis_graph::dependencies(&conn, &build).unwrap(),
        [upstream(None, false)]
    );
    praxis_graph::prove(&mut conn, &design, "the design's hash").unwrap();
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
    praxis_graph::prove(&mut conn, &first, "first's hash").unwrap();
    praxis_graph::prove(&mut conn, &second, "second's hash").unwrap();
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
    assert_eq!(fresh.material.len(), 2);
    assert!(fresh.stale.is_empty());
    assert!(fresh.leased.is_empty());

    // Re-proving what `second` was proven against leaves `second` stale.
    praxis_graph::prove(&mut conn, &first, "first's new hash").unwrap();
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
