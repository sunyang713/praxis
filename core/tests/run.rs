//! The runner (PD40, PD41): a claim run through one command, from its
//! dependencies' proofs to its own, through stand-in machines.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::Hash;
use praxis_core::context::{self, Context, Dependency, Name};
use praxis_core::delegate::{Abort, End};
use praxis_core::run::{self, Error, Runner};
use praxis_graph::{Compose, Ref};
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::num::NonZeroI32;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

// An executable shell script named `name` under cargo's scratch folder.
fn script(name: &str, body: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn runner() -> Runner {
    Runner {
        holder: "test".into(),
        limit: Duration::from_secs(10),
    }
}

// A claim "build X" that depends on "design X", which is proven with
// "the design" and accepted.
struct Graph {
    conn: Connection,
    design: String,
    build: String,
}

fn graph() -> Graph {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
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
    let form = praxis_cas::put(&conn, b"the design").unwrap();
    praxis_graph::prove(&mut conn, &design, &form.to_string()).unwrap();
    praxis_graph::accept(&mut conn, &design).unwrap();
    Graph {
        conn,
        design,
        build,
    }
}

fn proof(conn: &Connection, claim: &str) -> Option<String> {
    conn.query_row("SELECT form FROM proof WHERE claim = ?1", [claim], |r| {
        r.get(0)
    })
    .ok()
}

// The lease is free again: another holder can take the claim.
fn released(g: &Graph) {
    praxis_graph::acquire(&g.conn, &g.build, "next", Duration::from_secs(1)).unwrap();
}

// The machine prints its argument count, then the context it read; its
// trace goes to stderr. The run proves and leaves the accept to the person
// (PD34).
#[test]
fn an_answer_proves_the_claim_and_leaves_it_unaccepted() {
    let mut g = graph();
    let exit = run::run(
        &mut g.conn,
        &runner(),
        &script(
            "run-answers",
            r#"printf '%s|' "$#"; cat; printf 'the trace' >&2"#,
        ),
        &g.build,
    )
    .unwrap();
    let answer = [
        b"0|".as_slice(),
        &context::encode(&Context {
            request: b"build X".to_vec(),
            dependencies: BTreeMap::from([(
                g.design.parse::<Name>().unwrap(),
                Dependency {
                    request: b"design X".to_vec(),
                    proof: b"the design".to_vec(),
                },
            )]),
        }),
    ]
    .concat();
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, answer);
    assert_eq!(exit.stderr, b"the trace");
    assert_eq!(
        proof(&g.conn, &g.build),
        Some(Hash::of(&answer).to_string())
    );
    assert_eq!(
        praxis_cas::get(&g.conn, &Hash::of(&answer)).unwrap(),
        answer
    );
    assert_eq!(
        g.conn
            .query_row(
                "SELECT count(*) FROM truth WHERE claim = ?1",
                [&g.build],
                |r| r.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
    released(&g);
}

// Exit 1 is no verdict (PD41): the machine did not answer.
#[test]
fn an_exit_but_zero_proves_nothing() {
    let mut g = graph();
    let exit = run::run(
        &mut g.conn,
        &runner(),
        &script(
            "run-unanswered",
            "printf 'partial'; printf 'why' >&2; exit 1",
        ),
        &g.build,
    )
    .unwrap();
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()))
    );
    assert_eq!(exit.stdout, b"partial");
    assert_eq!(exit.stderr, b"why");
    assert_eq!(proof(&g.conn, &g.build), None);
    released(&g);
}

#[test]
fn an_unaccepted_dependency_blocks_the_run() {
    let mut g = graph();
    praxis_graph::reject(&mut g.conn, &g.design).unwrap();
    let refused = run::run(
        &mut g.conn,
        &runner(),
        &script("run-blocked", "cat"),
        &g.build,
    );
    assert!(matches!(refused, Err(Error::Blocked(claim)) if claim == g.design));
    released(&g);
}

#[test]
fn a_held_claim_does_not_run() {
    let mut g = graph();
    praxis_graph::acquire(&g.conn, &g.build, "other", Duration::from_secs(60)).unwrap();
    let refused = run::run(&mut g.conn, &runner(), &script("run-held", "cat"), &g.build);
    assert!(matches!(
        refused,
        Err(Error::Graph(praxis_graph::Error::Held(claim))) if claim == g.build
    ));
}
