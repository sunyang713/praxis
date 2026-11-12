//! One test per invariant of complete-spec `:118-134` that the graph owns,
//! each driving the violation and reading the refusal, plus replay and the
//! claim mutex as a fenced lease (P13).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_graph::{Compose, End, Error, Ref, Work};
use rusqlite::Connection;
use std::time::Duration;

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    conn
}

fn refused(result: praxis_graph::Result<impl std::fmt::Debug>) -> String {
    result.unwrap_err().to_string()
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

// A work whose four hashes all derive from its answer's, so each column
// reads back as itself.
fn work(answer: &str) -> Work {
    Work {
        machine: format!("{answer}'s machine"),
        context: format!("{answer}'s context"),
        trace: format!("{answer}'s trace"),
        answer: answer.to_owned(),
    }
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

// A lease no test outlives, and one that lapses within a test's sleep.
const LONG: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_millis(50);

fn lapse() {
    std::thread::sleep(SHORT * 3);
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
fn the_log_is_append_only() {
    let mut conn = db();
    let t = tree(&mut conn);
    praxis_graph::revise(&mut conn, &t.verify, "verify X twice").unwrap();
    let held = praxis_graph::acquire(&conn, &t.implement, "runner", LONG).unwrap();
    praxis_graph::prove_holding(&mut conn, &held, &work("hash")).unwrap();
    [
        "UPDATE log SET claim = 'x'",
        "DELETE FROM log",
        "UPDATE log_claim SET request = 'x'",
        "DELETE FROM log_compose_dep",
        "UPDATE log_revise SET request = 'x'",
        "DELETE FROM log_revise",
        "DELETE FROM log_fence",
    ]
    .iter()
    .for_each(|sql| {
        assert!(
            conn.execute(sql, [])
                .unwrap_err()
                .to_string()
                .contains("the log is append-only"),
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
        .prepare("SELECT claim, type FROM log ORDER BY seq")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        log,
        [(t.root.clone(), "claim".into()), (t.root, "compose".into())]
    );
    assert_eq!(count(&conn, "log_compose_claim"), 2);
    assert_eq!(count(&conn, "log_compose_part"), 2);
    assert_eq!(count(&conn, "log_compose_dep"), 1);
}

#[test]
fn a_refused_command_leaves_no_event() {
    let mut conn = db();
    let t = tree(&mut conn);
    let before = count(&conn, "log");
    refused(praxis_graph::compose(
        &mut conn,
        &t.implement,
        &deps(&t.implement, &t.verify),
    ));
    assert_eq!(count(&conn, "log"), before);
    assert_eq!(count(&conn, "dependency"), 1);
}

#[test]
fn every_event_but_claim_names_an_existing_claim() {
    let mut conn = db();
    [
        refused(praxis_graph::prove(&mut conn, "px-9", &work("h"))),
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
    // An edge's existing end, too, names the claim it lacks.
    assert_eq!(
        refused(praxis_graph::compose(
            &mut conn,
            &root,
            &deps(&root, "px-9")
        )),
        "no claim px-9"
    );
    assert!(
        refused(praxis_graph::acquire(&conn, "px-9", "runner", LONG))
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
fn one_live_lease_per_claim() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let first = praxis_graph::acquire(&conn, &a, "runner-1", LONG).unwrap();
    assert_eq!(first.epoch(), 1);
    assert!(matches!(
        praxis_graph::acquire(&conn, &a, "runner-2", LONG),
        Err(Error::Held(id)) if id == a
    ));
    praxis_graph::release(&conn, first).unwrap();
    assert_eq!(
        praxis_graph::acquire(&conn, &a, "runner-2", LONG)
            .unwrap()
            .epoch(),
        2
    );
}

#[test]
fn active_token_blocks_accept() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let held = praxis_graph::acquire(&conn, &a, "runner", LONG).unwrap();
    assert!(refused(praxis_graph::accept(&mut conn, &a)).contains("an active token blocks accept"));
    praxis_graph::release(&conn, held).unwrap();
    praxis_graph::accept(&mut conn, &a).unwrap();
}

// A holder that stops renewing, by death or by sleep, loses the claim when
// its lease runs out, and nothing it does afterwards counts.
#[test]
fn a_lapsed_lease_frees_the_claim_and_fences_its_holder() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let stale = praxis_graph::acquire(&conn, &a, "sleeper", SHORT).unwrap();
    lapse();
    praxis_graph::accept(&mut conn, &a).unwrap();
    let live = praxis_graph::acquire(&conn, &a, "successor", LONG).unwrap();
    assert_eq!(live.epoch(), 2);
    let before = count(&conn, "log");
    assert!(
        refused(praxis_graph::prove_holding(
            &mut conn,
            &stale,
            &work("late")
        ))
        .contains("a lapsed or superseded token cannot write")
    );
    assert_eq!(count(&conn, "log"), before);
    assert!(matches!(
        praxis_graph::renew(&conn, &stale, LONG),
        Err(Error::Lapsed(_))
    ));
    assert!(matches!(
        praxis_graph::release(&conn, stale),
        Err(Error::Lapsed(_))
    ));
    praxis_graph::prove_holding(&mut conn, &live, &work("on time")).unwrap();
    let fence: i64 = conn
        .query_row("SELECT epoch FROM log_fence", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fence, 2);
}

#[test]
fn renewal_keeps_the_lease() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let held = praxis_graph::acquire(&conn, &a, "runner", SHORT).unwrap();
    praxis_graph::renew(&conn, &held, LONG).unwrap();
    lapse();
    assert!(matches!(
        praxis_graph::acquire(&conn, &a, "rival", LONG),
        Err(Error::Held(_))
    ));
    praxis_graph::prove_holding(&mut conn, &held, &work("still mine")).unwrap();
}

#[test]
fn a_token_row_keeps_its_epoch() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    praxis_graph::release(&conn, praxis_graph::acquire(&conn, &a, "r", LONG).unwrap()).unwrap();
    praxis_graph::acquire(&conn, &a, "r", LONG).unwrap();
    assert!(
        conn.execute("DELETE FROM token", [])
            .unwrap_err()
            .to_string()
            .contains("a token row keeps its epoch")
    );
    assert!(
        conn.execute("UPDATE token SET epoch = 1", [])
            .unwrap_err()
            .to_string()
            .contains("a token epoch only grows")
    );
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

// A reject takes the claim's own proof off (PD52): it is open again, a
// claim proved against its answer is stale, and the log still holds the
// prove. Others' proofs stay.
#[test]
fn reject_drops_the_claims_proof_and_leaves_its_dependents_stale() {
    let mut conn = db();
    let t = tree(&mut conn);
    praxis_graph::prove(&mut conn, &t.implement, &work("hash-a")).unwrap();
    praxis_graph::prove(&mut conn, &t.verify, &work("hash-b")).unwrap();
    assert!(praxis_graph::snapshot(&conn).unwrap().stale.is_empty());
    praxis_graph::reject(&mut conn, &t.implement).unwrap();
    let after = praxis_graph::snapshot(&conn).unwrap();
    assert_eq!(
        after.proof.keys().collect::<Vec<_>>(),
        [&t.verify],
        "implement is open again; verify keeps its proof"
    );
    assert_eq!(after.stale, [t.verify.clone()].into());
    assert_eq!(count(&conn, "log_prove"), 2);
    assert_eq!(
        count(&conn, "proof_dep"),
        1,
        "verify's record of implement's answer stays"
    );
}

#[test]
fn revise_sets_the_request_clears_truth_and_leaves_the_proof_stale() {
    let mut conn = db();
    let t = tree(&mut conn);
    praxis_graph::prove(&mut conn, &t.implement, &work("hash-a")).unwrap();
    [&t.implement, &t.verify, &t.root]
        .iter()
        .for_each(|id| praxis_graph::accept(&mut conn, id).unwrap());
    praxis_graph::revise(&mut conn, &t.implement, "implement X in Rust").unwrap();
    assert_eq!(
        praxis_graph::request(&conn, &t.implement).unwrap(),
        "implement X in Rust"
    );
    let revised = praxis_graph::snapshot(&conn).unwrap();
    // implement's truth goes, and with it verify's (it depends on implement)
    // and root's (implement is a part of it).
    assert!(revised.truth.is_empty());
    assert_eq!(revised.proof.get(&t.implement), Some(&work("hash-a")));
    assert_eq!(revised.stale, [t.implement.clone()].into());
    // A prove answers the request as it now reads.
    praxis_graph::prove(&mut conn, &t.implement, &work("hash-a2")).unwrap();
    assert!(praxis_graph::snapshot(&conn).unwrap().stale.is_empty());
    assert!(matches!(
        praxis_graph::revise(&mut conn, "px-none", "x"),
        Err(Error::NoClaim(id)) if id == "px-none"
    ));
}

#[test]
fn active_token_blocks_revise() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let held = praxis_graph::acquire(&conn, &a, "runner", LONG).unwrap();
    assert!(
        refused(praxis_graph::revise(&mut conn, &a, "b")).contains("an active token blocks revise")
    );
    praxis_graph::release(&conn, held).unwrap();
    praxis_graph::revise(&mut conn, &a, "b").unwrap();
}

#[test]
fn prove_records_the_work_and_each_dependencys_answer() {
    let mut conn = db();
    let t = tree(&mut conn);
    praxis_graph::prove(&mut conn, &t.implement, &work("hash-a1")).unwrap();
    praxis_graph::prove(&mut conn, &t.verify, &work("hash-b1")).unwrap();
    praxis_graph::prove(&mut conn, &t.implement, &work("hash-a2")).unwrap();
    let proof: Work = conn
        .query_row(
            "SELECT machine, context, trace, answer FROM proof WHERE claim = ?1",
            [&t.implement],
            |r| {
                Ok(Work {
                    machine: r.get(0)?,
                    context: r.get(1)?,
                    trace: r.get(2)?,
                    answer: r.get(3)?,
                })
            },
        )
        .unwrap();
    assert_eq!(proof, work("hash-a2"));
    // verify was proved against implement's first answer: the Merkle record
    // that the staleness predicate compares.
    let seen: String = conn
        .query_row(
            "SELECT answer FROM proof_dep WHERE claim = ?1 AND \"on\" = ?2",
            [&t.verify, &t.implement],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(seen, "hash-a1");
}

#[test]
fn rebuild_reproduces_every_projection() {
    let mut conn = db();
    let t = tree(&mut conn);
    praxis_graph::prove(&mut conn, &t.implement, &work("hash-a")).unwrap();
    praxis_graph::prove(&mut conn, &t.verify, &work("hash-b")).unwrap();
    [&t.implement, &t.verify, &t.root]
        .iter()
        .for_each(|id| praxis_graph::accept(&mut conn, id).unwrap());
    praxis_graph::reject(&mut conn, &t.verify).unwrap();
    praxis_graph::accept(&mut conn, &t.verify).unwrap();
    praxis_graph::revise(&mut conn, &t.verify, "verify X twice").unwrap();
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
    // A live lease on an accepted claim: replaying that claim's accept must
    // not trip the trigger that refuses a new accept under a live lease.
    let held = praxis_graph::acquire(&conn, &t.implement, "runner", LONG).unwrap();
    praxis_graph::record(&conn, &t.implement, &work("hash-a2"), End::Answered, 0.0).unwrap();
    praxis_graph::prove_holding(&mut conn, &held, &work("hash-a2")).unwrap();
    let dump = |conn: &Connection| -> Vec<String> {
        [
            "claim",
            "truth",
            "part",
            "dependency",
            "supersede",
            "proof",
            "proof_dep",
            "token",
            "work",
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
    assert!(before.iter().any(|row| row.starts_with("work: ")));
    praxis_graph::rebuild(&mut conn).unwrap();
    assert_eq!(dump(&conn), before);
    praxis_graph::release(&conn, held).unwrap();
}

// A work row records how its machine ended (PD44), however it ended, and
// writes no event; `work` reads each back as recorded, in order. The checks
// hold the columns to the ends `End` can name.
#[test]
fn a_work_records_how_its_machine_ended_and_writes_no_event() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, "a").unwrap();
    let before = count(&conn, "log");
    let ends = [
        End::Answered,
        End::Exit(std::num::NonZeroI32::new(3).unwrap()),
        End::Signal(9),
        End::Timeout(15),
    ];
    ends.into_iter().for_each(|end| {
        praxis_graph::record(&conn, &a, &work("w"), end, 1_700_000_000.25).unwrap()
    });
    assert_eq!(count(&conn, "log"), before);
    let rows: Vec<(String, i64, String)> = conn
        .prepare("SELECT \"end\", code, started FROM work ORDER BY id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let started = "2023-11-14T22:13:20.250Z".to_owned();
    assert_eq!(
        rows,
        [
            ("answered".into(), 0, started.clone()),
            ("exit".into(), 3, started.clone()),
            ("signal".into(), 9, started.clone()),
            ("timeout".into(), 15, started.clone()),
        ]
    );
    let read = praxis_graph::work(&conn).unwrap();
    assert_eq!(
        read.iter()
            .map(|e| (
                e.id,
                e.claim.clone(),
                e.work.clone(),
                e.end,
                e.started.clone()
            ))
            .collect::<Vec<_>>(),
        ends.into_iter()
            .zip(1..)
            .map(|(end, id)| (id, a.clone(), work("w"), end, started.clone()))
            .collect::<Vec<_>>()
    );
    // Each ended at the database's clock, after it started, in the order
    // recorded.
    assert!(read.iter().all(|e| e.started < e.ended));
    assert!(
        read.iter()
            .zip(read.iter().skip(1))
            .all(|(earlier, later)| earlier.ended <= later.ended)
    );
    [
        "INSERT INTO work (claim, machine, context, trace, answer, \"end\", code, started) VALUES ('px-1', 'm', 'c', 't', 'a', 'answered', 1, 's')",
        "INSERT INTO work (claim, machine, context, trace, answer, \"end\", code, started) VALUES ('px-1', 'm', 'c', 't', 'a', 'exit', 0, 's')",
        "INSERT INTO work (claim, machine, context, trace, answer, \"end\", code, started) VALUES ('px-1', 'm', 'c', 't', 'a', 'hung', 0, 's')",
    ]
    .iter()
    .for_each(|sql| {
        assert!(
            conn.execute(sql, [])
                .unwrap_err()
                .to_string()
                .contains("CHECK constraint failed"),
            "{sql}"
        );
    });
    assert!(
        refused(praxis_graph::record(
            &conn,
            "px-9",
            &work("w"),
            End::Answered,
            0.0
        ))
        .contains("FOREIGN KEY")
    );
}
