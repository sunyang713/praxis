//! One test per invariant of complete-spec `:118-134` that the graph owns,
//! each driving the violation and reading the refusal, plus replay.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_graph::{Compose, Error, Ref};
use rusqlite::Connection;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    conn
}

fn open(path: &Path) -> Connection {
    let conn = Connection::open(path).unwrap();
    praxis_graph::init(&conn).unwrap();
    conn
}

// Tokens need a database file: their flocks live in a folder beside it. One
// folder per test process, one file per test.
fn file_db(name: &str) -> Connection {
    let dir = std::env::temp_dir().join(format!("praxis-graph-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    open(&dir.join(format!("{name}.db")))
}

fn refused(result: praxis_graph::Result<impl std::fmt::Debug>) -> String {
    result.unwrap_err().to_string()
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

fn existing(id: &str) -> Ref {
    Ref::Existing(id.to_owned())
}

fn deps(claim: &str, on: &str) -> Compose {
    Compose {
        deps: vec![(existing(claim), existing(on))],
        ..Compose::default()
    }
}

struct Tree {
    root: String,
    implement: String,
    verify: String,
}

// A root with two new parts, verify depending on implement.
fn tree(conn: &mut Connection) -> Tree {
    let root = praxis_graph::claim(conn, "ship X").unwrap();
    let [implement, verify]: [String; 2] = praxis_graph::compose(
        conn,
        &root,
        &Compose {
            claims: vec!["implement X".into(), "verify X".into()],
            parts: vec![
                (Ref::New(0), existing(&root)),
                (Ref::New(1), existing(&root)),
            ],
            deps: vec![(Ref::New(1), Ref::New(0))],
            supersedes: vec![],
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    Tree {
        root,
        implement,
        verify,
    }
}

#[test]
fn proof_log_is_append_only() {
    let mut conn = db();
    tree(&mut conn);
    [
        "UPDATE proof SET claim = 'x'",
        "DELETE FROM proof",
        "UPDATE proof_claim SET request = 'x'",
        "DELETE FROM proof_compose_dep",
    ]
    .iter()
    .for_each(|sql| {
        assert!(
            conn.execute(sql, [])
                .unwrap_err()
                .to_string()
                .contains("proof is append-only"),
            "{sql}"
        );
    });
}

#[test]
fn one_command_writes_one_event_with_typed_detail() {
    let mut conn = db();
    let t = tree(&mut conn);
    assert_eq!([&t.implement, &t.verify], ["px-2", "px-3"]);
    let log: Vec<(String, String)> = conn
        .prepare("SELECT claim, type FROM proof ORDER BY seq")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        log,
        [(t.root.clone(), "claim".into()), (t.root, "compose".into())]
    );
    assert_eq!(count(&conn, "proof_compose_claim"), 2);
    assert_eq!(count(&conn, "proof_compose_part"), 2);
    assert_eq!(count(&conn, "proof_compose_dep"), 1);
}

#[test]
fn a_refused_command_leaves_no_event() {
    let mut conn = db();
    let t = tree(&mut conn);
    let before = count(&conn, "proof");
    refused(praxis_graph::compose(
        &mut conn,
        &t.implement,
        &deps(&t.implement, &t.verify),
    ));
    assert_eq!(count(&conn, "proof"), before);
    assert_eq!(count(&conn, "dependency"), 1);
}

#[test]
fn every_event_but_claim_names_an_existing_claim() {
    let mut conn = db();
    [
        refused(praxis_graph::prove(&mut conn, "px-9", "h")),
        refused(praxis_graph::accept(&mut conn, "px-9")),
        refused(praxis_graph::reject(&mut conn, "px-9")),
        refused(praxis_graph::compose(
            &mut conn,
            "px-9",
            &Compose::default(),
        )),
    ]
    .iter()
    .for_each(|e| assert_eq!(e, "no claim px-9"));
    let root = praxis_graph::claim(&mut conn, "r").unwrap();
    assert!(
        refused(praxis_graph::compose(
            &mut conn,
            &root,
            &deps(&root, "px-9")
        ))
        .contains("FOREIGN KEY constraint failed")
    );
    assert!(matches!(
        praxis_graph::compose(
            &mut conn,
            &root,
            &Compose {
                deps: vec![(Ref::New(0), existing(&root))],
                ..Compose::default()
            }
        ),
        Err(Error::NoNewClaim(0))
    ));
}

#[test]
fn no_self_dependencies() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    assert!(
        refused(praxis_graph::compose(&mut conn, &a, &deps(&a, &a)))
            .contains("CHECK constraint failed")
    );
}

#[test]
fn one_parent_per_claim() {
    let mut conn = db();
    let t = tree(&mut conn);
    let other = praxis_graph::claim(&mut conn, "other").unwrap();
    assert!(
        refused(praxis_graph::compose(
            &mut conn,
            &other,
            &Compose {
                parts: vec![(existing(&t.implement), existing(&other))],
                ..Compose::default()
            }
        ))
        .contains("UNIQUE constraint failed: part.claim")
    );
}

#[test]
fn linear_version_chain_without_self_supersession() {
    let mut conn = db();
    let old = praxis_graph::claim(&mut conn, "v1").unwrap();
    let supersede = |claim: &str, of: &str| Compose {
        supersedes: vec![(existing(claim), existing(of))],
        ..Compose::default()
    };
    let new = praxis_graph::compose(
        &mut conn,
        &old,
        &Compose {
            claims: vec!["v2".into()],
            supersedes: vec![(Ref::New(0), existing(&old))],
            ..Compose::default()
        },
    )
    .unwrap()
    .concat();
    let rival = praxis_graph::claim(&mut conn, "v2 again").unwrap();
    let third = praxis_graph::claim(&mut conn, "v0").unwrap();
    assert!(
        refused(praxis_graph::compose(
            &mut conn,
            &rival,
            &supersede(&rival, &old)
        ))
        .contains("UNIQUE constraint failed: supersede.of")
    );
    assert!(
        refused(praxis_graph::compose(
            &mut conn,
            &new,
            &supersede(&new, &third)
        ))
        .contains("UNIQUE constraint failed: supersede.claim")
    );
    assert!(
        refused(praxis_graph::compose(
            &mut conn,
            &third,
            &supersede(&third, &third)
        ))
        .contains("CHECK constraint failed")
    );
}

#[test]
fn dag_acyclicity_across_all_three_edge_types() {
    let mut conn = db();
    let t = tree(&mut conn);
    // verify -> implement exists; implement -> verify closes a dependency cycle.
    assert!(matches!(
        praxis_graph::compose(&mut conn, &t.implement, &deps(&t.implement, &t.verify)),
        Err(Error::Cycle)
    ));
    // implement is a part of root; root depending on implement closes a
    // cycle through a part edge and a dependency edge.
    assert!(matches!(
        praxis_graph::compose(&mut conn, &t.root, &deps(&t.root, &t.implement)),
        Err(Error::Cycle)
    ));
}

#[test]
fn one_token_per_claim() {
    let mut conn = file_db("one_token");
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let held = praxis_graph::acquire(&conn, &a, "runner-1").unwrap();
    assert!(matches!(
        praxis_graph::acquire(&conn, &a, "runner-2"),
        Err(Error::Held(id)) if id == a
    ));
    praxis_graph::release(&conn, held).unwrap();
    praxis_graph::acquire(&conn, &a, "runner-2").unwrap();
}

#[test]
fn active_token_blocks_accept() {
    let mut conn = file_db("active_token");
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let held = praxis_graph::acquire(&conn, &a, "runner").unwrap();
    assert!(matches!(
        praxis_graph::accept(&mut conn, &a),
        Err(Error::Locked(id)) if id == a
    ));
    praxis_graph::release(&conn, held).unwrap();
    praxis_graph::accept(&mut conn, &a).unwrap();
}

#[test]
fn an_in_memory_database_has_no_tokens() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    assert!(matches!(
        praxis_graph::acquire(&conn, &a, "runner"),
        Err(Error::NoLockDir)
    ));
}

// Dropping a token without `release` closes its flock's descriptor, as the
// kernel does when the holder exits: the row stays, and nothing honors it.
#[test]
fn a_row_whose_flock_is_free_is_a_dead_holders() {
    let mut conn = file_db("dead_row");
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    drop(praxis_graph::acquire(&conn, &a, "runner-1").unwrap());
    assert_eq!(count(&conn, "token"), 1);
    let held = praxis_graph::acquire(&conn, &a, "runner-2").unwrap();
    let holder: String = conn
        .query_row("SELECT holder FROM token WHERE claim = ?1", [&a], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(holder, "runner-2");
    drop(held);
    praxis_graph::accept(&mut conn, &a).unwrap();
    assert_eq!(count(&conn, "token"), 0);
}

// Run only as the child of `a_killed_holder_frees_its_claim`: holds px-1 of
// the database it is given, says so, and waits to be killed.
#[test]
#[ignore = "child process of a_killed_holder_frees_its_claim"]
fn holder() {
    let conn = open(Path::new(&std::env::var("PRAXIS_HOLDER_DB").unwrap()));
    let _token = praxis_graph::acquire(&conn, "px-1", "child").unwrap();
    println!("held");
    std::io::stdin().read_line(&mut String::new()).unwrap();
}

#[test]
fn a_killed_holder_frees_its_claim() {
    let mut conn = file_db("killed");
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "holder", "--nocapture"])
        .env("PRAXIS_HOLDER_DB", conn.path().unwrap())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    assert!(
        BufReader::new(child.stdout.take().unwrap())
            .lines()
            .map(Result::unwrap)
            .any(|line| line == "held")
    );
    assert!(matches!(
        praxis_graph::acquire(&conn, &a, "parent"),
        Err(Error::Held(_))
    ));
    assert!(matches!(
        praxis_graph::accept(&mut conn, &a),
        Err(Error::Locked(_))
    ));
    // SIGKILL: the child runs no cleanup and never calls `release`.
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(count(&conn, "token"), 1);
    praxis_graph::accept(&mut conn, &a).unwrap();
    assert_eq!(count(&conn, "token"), 0);
    praxis_graph::acquire(&conn, &a, "parent").unwrap();
}

#[test]
fn unresolved_dependencies_and_parts_block_accept() {
    let mut conn = db();
    let t = tree(&mut conn);
    assert!(
        refused(praxis_graph::accept(&mut conn, &t.verify))
            .contains("unresolved dependencies block accept")
    );
    praxis_graph::accept(&mut conn, &t.implement).unwrap();
    assert!(
        refused(praxis_graph::accept(&mut conn, &t.root)).contains("unresolved parts block accept")
    );
    praxis_graph::accept(&mut conn, &t.verify).unwrap();
    praxis_graph::accept(&mut conn, &t.root).unwrap();
    assert_eq!(count(&conn, "truth"), 3);
}

#[test]
fn reject_clears_truth_up_parts_and_forward_dependencies() {
    let mut conn = db();
    let t = tree(&mut conn);
    let lone = praxis_graph::claim(&mut conn, "unrelated").unwrap();
    [&t.implement, &t.verify, &t.root, &lone]
        .iter()
        .for_each(|id| praxis_graph::accept(&mut conn, id).unwrap());
    praxis_graph::reject(&mut conn, &t.implement).unwrap();
    let truth: Vec<String> = conn
        .prepare("SELECT claim FROM truth")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(truth, [lone]);
}

#[test]
fn prove_records_material_and_dependency_forms() {
    let mut conn = db();
    let t = tree(&mut conn);
    praxis_graph::prove(&mut conn, &t.implement, "hash-a1").unwrap();
    praxis_graph::prove(&mut conn, &t.verify, "hash-b1").unwrap();
    praxis_graph::prove(&mut conn, &t.implement, "hash-a2").unwrap();
    let form: String = conn
        .query_row(
            "SELECT form FROM material WHERE claim = ?1",
            [&t.implement],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(form, "hash-a2");
    // verify was proved against implement's first form: the Merkle record
    // that the staleness predicate compares.
    let seen: String = conn
        .query_row(
            "SELECT form FROM material_dep WHERE claim = ?1 AND \"on\" = ?2",
            [&t.verify, &t.implement],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(seen, "hash-a1");
}

#[test]
fn rebuild_reproduces_every_projection() {
    let mut conn = file_db("rebuild");
    let t = tree(&mut conn);
    praxis_graph::prove(&mut conn, &t.implement, "hash-a").unwrap();
    praxis_graph::prove(&mut conn, &t.verify, "hash-b").unwrap();
    [&t.implement, &t.verify, &t.root]
        .iter()
        .for_each(|id| praxis_graph::accept(&mut conn, id).unwrap());
    praxis_graph::reject(&mut conn, &t.verify).unwrap();
    praxis_graph::accept(&mut conn, &t.verify).unwrap();
    praxis_graph::compose(
        &mut conn,
        &t.root,
        &Compose {
            claims: vec!["ship X, again".into()],
            supersedes: vec![(Ref::New(0), existing(&t.root))],
            ..Compose::default()
        },
    )
    .unwrap();
    let held = praxis_graph::acquire(&conn, &t.implement, "runner").unwrap();
    let dump = |conn: &Connection| -> Vec<String> {
        [
            "claim",
            "truth",
            "part",
            "dependency",
            "supersede",
            "material",
            "material_dep",
            "token",
        ]
        .iter()
        .flat_map(|table| {
            conn.prepare(&format!("SELECT * FROM {table} ORDER BY 1, 2"))
                .unwrap()
                .query_map([], |r| {
                    Ok(format!(
                        "{table}: {:?}",
                        (0..r.as_ref().column_count())
                            .map(|i| r.get::<_, rusqlite::types::Value>(i).unwrap())
                            .collect::<Vec<_>>()
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        })
        .collect()
    };
    let before = dump(&conn);
    assert!(before.iter().any(|row| row.starts_with("truth: ")));
    praxis_graph::rebuild(&mut conn).unwrap();
    assert_eq!(dump(&conn), before);
    praxis_graph::release(&conn, held).unwrap();
}
