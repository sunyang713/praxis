#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_graph::{Detail, Error, Live, Parts, Refusal, Work};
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

fn work(machine: &str) -> Work {
    Work {
        machine: machine.to_owned(),
        context: format!("{machine}'s context"),
        trace: format!("{machine}'s trace"),
        answer: format!("{machine}'s answer"),
    }
}

fn kinds(conn: &Connection) -> Vec<&'static str> {
    praxis_graph::log(conn)
        .unwrap()
        .iter()
        .map(|event| event.detail.kind())
        .collect()
}

const LONG: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_millis(50);

struct Fleet {
    nodes: String,
    rate: String,
    capacity: String,
    product: String,
}

fn fleet(conn: &mut Connection) -> Fleet {
    let nodes = praxis_graph::claim(conn, &stated("The fleet has 100 nodes")).unwrap();
    let rate = praxis_graph::claim(conn, &stated("Each node serves 1,000")).unwrap();
    let capacity = praxis_graph::claim(conn, &stated("Capacity is 100,000")).unwrap();
    let product = praxis_graph::claim(conn, &gives(&[&nodes, &rate], Some(&capacity))).unwrap();
    Fleet {
        nodes,
        rate,
        capacity,
        product,
    }
}

#[test]
fn one_entry_is_one_claim_named_by_its_hash() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    assert_eq!(a.len(), 64);
    assert_eq!(a, stated("a").id());
    assert_eq!(praxis_graph::claim(&mut conn, &stated("a")).unwrap(), a);
    assert_eq!(kinds(&conn), ["claim"]);
    let b = praxis_graph::claim(&mut conn, &stated("b")).unwrap();
    let c = praxis_graph::claim(&mut conn, &stated("c")).unwrap();
    let and = praxis_graph::claim(&mut conn, &gives(&[&a, &b], Some(&c))).unwrap();
    let not = praxis_graph::claim(&mut conn, &gives(&[&a, &b], None)).unwrap();
    let one = praxis_graph::claim(&mut conn, &gives(&[&a], Some(&c))).unwrap();
    assert_eq!(
        [&a, &b, &c, &and, &not, &one]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        6
    );
    assert_eq!(
        praxis_graph::claim(&mut conn, &gives(&[&b, &a], Some(&c))).unwrap(),
        and
    );
    assert_eq!(
        praxis_graph::parts(&conn, &and).unwrap(),
        gives(&[&a, &b], Some(&c))
    );
}

#[test]
fn a_claim_whose_parts_state_nothing_is_refused_and_leaves_no_event() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    let b = praxis_graph::claim(&mut conn, &stated("b")).unwrap();
    let and = praxis_graph::claim(&mut conn, &gives(&[&a], Some(&b))).unwrap();
    let absent = stated("never claimed").id();
    let cases = [
        (stated(""), Refusal::NoStatement.to_string()),
        (gives(&[], Some(&a)), Refusal::ConclusionAlone.to_string()),
        (
            Parts {
                statement: b"words".to_vec(),
                ..gives(&[&a], Some(&b))
            },
            Refusal::StatementBesidePremises.to_string(),
        ),
        (
            gives(&[&a], Some(&and)),
            Refusal::ConclusionWithPremises(and.clone()).to_string(),
        ),
        (gives(&[&absent], Some(&b)), format!("no claim {absent}")),
        (gives(&[&a], Some(&absent)), format!("no claim {absent}")),
    ];
    let said: Vec<String> = cases
        .iter()
        .map(|(parts, _)| refused(praxis_graph::claim(&mut conn, parts)))
        .collect();
    assert_eq!(
        said,
        cases.iter().map(|(_, why)| why.clone()).collect::<Vec<_>>()
    );
    assert_eq!(
        refused(praxis_graph::revise(&mut conn, &stated("a"), &a)),
        Refusal::RevisionOfItself.to_string()
    );
    assert_eq!(
        refused(praxis_graph::revise(&mut conn, &stated("z"), &absent)),
        format!("no claim {absent}")
    );
    assert_eq!(kinds(&conn), ["claim", "claim", "claim"]);
}

#[test]
fn the_log_is_append_only() {
    let mut conn = db();
    let fleet = fleet(&mut conn);
    praxis_graph::execute(&mut conn, None, &fleet.product, &work("calculator"), 0).unwrap();
    praxis_graph::revise(&mut conn, &stated("The fleet has 10 nodes"), &fleet.nodes).unwrap();
    let said: Vec<String> = [
        "log",
        "log_claim",
        "log_claim_premise",
        "log_claim_conclusion",
        "log_revise",
        "log_execute",
    ]
    .iter()
    .flat_map(|table| {
        [
            format!("UPDATE {table} SET seq = seq"),
            format!("DELETE FROM {table}"),
        ]
    })
    .map(|sql| conn.execute(&sql, []).unwrap_err().to_string())
    .collect();
    assert_eq!(said, vec!["the log is append-only"; 12]);
}

#[test]
fn a_revision_builds_each_claim_that_names_the_revised_premise_again_and_queues_it() {
    let mut conn = db();
    let fleet = fleet(&mut conn);
    praxis_graph::execute(&mut conn, None, &fleet.product, &work("calculator"), 0).unwrap();
    praxis_graph::execute(&mut conn, None, &fleet.product, &work("abacus"), 1).unwrap();
    let ten =
        praxis_graph::revise(&mut conn, &stated("The fleet has 10 nodes"), &fleet.nodes).unwrap();
    let again = gives(&[&ten, &fleet.rate], Some(&fleet.capacity));
    let log = praxis_graph::log(&conn).unwrap();
    assert_eq!(
        log.iter()
            .skip(6)
            .map(|event| (event.claim.clone(), event.detail.clone()))
            .collect::<Vec<_>>(),
        [
            (ten.clone(), Detail::Claim(stated("The fleet has 10 nodes"))),
            (
                ten.clone(),
                Detail::Revise {
                    of: fleet.nodes.clone()
                }
            ),
            (again.id(), Detail::Claim(again.clone())),
            (
                again.id(),
                Detail::Revise {
                    of: fleet.product.clone()
                }
            ),
        ]
    );
    assert_eq!(
        praxis_graph::live(&conn).unwrap(),
        Live {
            queued: vec![(again.id(), "calculator".to_owned())],
            ..Live::default()
        }
    );
    let one = praxis_graph::revise(&mut conn, &stated("The fleet has 1 node"), &ten).unwrap();
    assert_eq!(
        praxis_graph::log(&conn)
            .unwrap()
            .iter()
            .skip(10)
            .map(|event| (event.claim.clone(), event.detail.clone()))
            .collect::<Vec<_>>(),
        [
            (one.clone(), Detail::Claim(stated("The fleet has 1 node"))),
            (one.clone(), Detail::Revise { of: ten }),
            (
                gives(&[&one, &fleet.rate], Some(&fleet.capacity)).id(),
                Detail::Claim(gives(&[&one, &fleet.rate], Some(&fleet.capacity)))
            ),
            (
                gives(&[&one, &fleet.rate], Some(&fleet.capacity)).id(),
                Detail::Revise { of: again.id() }
            ),
        ],
        "the claim built at the first revision has no accept, and the first claim has a revision"
    );
    assert_eq!(praxis_graph::live(&conn).unwrap().queued.len(), 1);
}

#[test]
fn restating_an_earlier_entry_gives_the_earlier_claim() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    let b = praxis_graph::revise(&mut conn, &stated("b"), &a).unwrap();
    assert_eq!(
        praxis_graph::revise(&mut conn, &stated("a"), &b).unwrap(),
        a
    );
    assert_eq!(kinds(&conn), ["claim", "claim", "revise", "revise"]);
    assert_eq!(
        conn.prepare("SELECT claim, of FROM revision ORDER BY seq")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<(String, String)>>>()
            .unwrap(),
        [(b.clone(), a.clone()), (a, b)]
    );
}

#[test]
fn an_execution_is_an_entry_on_the_claim_it_names() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    let first = praxis_graph::execute(&mut conn, None, &a, &work("person"), 0).unwrap();
    let second = praxis_graph::execute(&mut conn, None, &a, &work("checker"), 3).unwrap();
    assert_eq!(first.len(), 64);
    assert_ne!(first, second);
    let read: Vec<(String, Work, i32)> = praxis_graph::log(&conn)
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.detail {
            Detail::Execute(execution) => Some((execution.id, execution.work, execution.code)),
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .collect();
    assert_eq!(
        read,
        [(first, work("person"), 0), (second, work("checker"), 3)]
    );
    let absent = stated("never claimed").id();
    assert_eq!(
        refused(praxis_graph::execute(
            &mut conn,
            None,
            &absent,
            &work("person"),
            0
        )),
        format!("no claim {absent}")
    );
    assert_eq!(count(&conn, "log"), 3);
}

#[test]
fn one_live_lease_per_claim_and_machine_and_a_renewal_keeps_it() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    let token = praxis_graph::acquire(&conn, &a, "m", "first", SHORT * 2).unwrap();
    assert!(matches!(
        praxis_graph::acquire(&conn, &a, "m", "second", LONG),
        Err(Error::Held(_))
    ));
    let other = praxis_graph::acquire(&conn, &a, "n", "second", LONG).unwrap();
    praxis_graph::renew(&conn, &token, LONG).unwrap();
    std::thread::sleep(SHORT * 3);
    assert_eq!(
        praxis_graph::live(&conn).unwrap().leased,
        [(a.clone(), "m".to_owned()), (a.clone(), "n".to_owned())]
            .into_iter()
            .collect()
    );
    praxis_graph::execute(&mut conn, Some(&token), &a, &work("m"), 0).unwrap();
    praxis_graph::execute(&mut conn, Some(&other), &a, &work("n"), 1).unwrap();
    praxis_graph::release(&conn, token).unwrap();
    praxis_graph::release(&conn, other).unwrap();
    assert!(praxis_graph::live(&conn).unwrap().leased.is_empty());
}

#[test]
fn a_lapsed_lease_frees_the_claim_and_fences_its_holder() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    let lapsed = praxis_graph::acquire(&conn, &a, "m", "first", SHORT).unwrap();
    std::thread::sleep(SHORT * 3);
    let live = praxis_graph::acquire(&conn, &a, "m", "second", LONG).unwrap();
    assert_eq!((lapsed.epoch(), live.epoch()), (1, 2));
    assert_eq!(
        refused(praxis_graph::execute(
            &mut conn,
            Some(&lapsed),
            &a,
            &work("m"),
            0
        )),
        "a lapsed or superseded token cannot write"
    );
    assert!(matches!(
        praxis_graph::renew(&conn, &lapsed, LONG),
        Err(Error::Lapsed(_))
    ));
    assert_eq!(count(&conn, "log"), 1);
    assert_eq!(
        conn.execute("DELETE FROM token", [])
            .unwrap_err()
            .to_string(),
        "a token row keeps its epoch"
    );
}

#[test]
fn an_entry_is_queued_until_its_machine_starts_on_its_claim() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    let b = praxis_graph::claim(&mut conn, &stated("b")).unwrap();
    let entry = |claim: &String, machine: &str| (claim.clone(), machine.to_owned());
    praxis_graph::enqueue(
        &mut conn,
        &[
            entry(&a, "m"),
            entry(&b, "m"),
            entry(&a, "n"),
            entry(&a, "m"),
        ],
    )
    .unwrap();
    assert_eq!(
        praxis_graph::live(&conn).unwrap().queued,
        [entry(&a, "m"), entry(&b, "m"), entry(&a, "n")]
    );
    let token = praxis_graph::acquire(&conn, &a, "m", "runner", LONG).unwrap();
    assert_eq!(
        praxis_graph::live(&conn).unwrap().queued,
        [entry(&b, "m"), entry(&a, "n")],
        "the other machine's entry on the claim stays"
    );
    praxis_graph::enqueue(&mut conn, &[entry(&a, "m")]).unwrap();
    praxis_graph::release(&conn, token).unwrap();
    assert_eq!(
        praxis_graph::live(&conn).unwrap().queued,
        [entry(&b, "m"), entry(&a, "n"), entry(&a, "m")]
    );
    let absent = stated("never claimed").id();
    assert_eq!(
        refused(praxis_graph::enqueue(&mut conn, &[entry(&absent, "m")])),
        format!("no claim {absent}")
    );
    assert_eq!(
        conn.execute("DELETE FROM queue", [])
            .unwrap_err()
            .to_string(),
        "the queue is insert only"
    );
}

#[test]
fn a_trace_reads_the_pieces_of_the_claims_last_lease() {
    let mut conn = db();
    let a = praxis_graph::claim(&mut conn, &stated("a")).unwrap();
    assert_eq!(praxis_graph::trace(&conn, &a).unwrap(), None);
    let token = praxis_graph::acquire(&conn, &a, "m", "runner", LONG).unwrap();
    praxis_graph::stream(&conn, &token, b"be").unwrap();
    praxis_graph::stream(&conn, &token, b"gun").unwrap();
    let read = praxis_graph::trace(&conn, &a).unwrap().unwrap();
    assert_eq!(
        (read.epoch, read.live, read.bytes),
        (1, true, b"begun".to_vec())
    );
    praxis_graph::release(&conn, token).unwrap();
    assert!(!praxis_graph::trace(&conn, &a).unwrap().unwrap().live);
}
