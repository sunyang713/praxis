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
