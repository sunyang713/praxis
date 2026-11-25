#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{gives, now, stated, store};
use crate::execution::ACQUIRE;
use crate::graph::{self, Detail, Live, Refusal, Token, Work};
use crate::{Parts, Result, Store};
use rusqlite::{OptionalExtension, params};
use std::time::Duration;

fn refused(result: Result<impl std::fmt::Debug>) -> String {
    result.unwrap_err().to_string()
}

fn count(store: &Store, table: &str) -> i64 {
    store
        .conn
        .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

fn work(machine: &str) -> Work {
    Work {
        machine: machine.to_owned(),
        context: format!("{machine}'s context"),
        trace: format!("{machine}'s trace"),
        answer: format!("{machine}'s answer"),
    }
}

fn kinds(store: &Store) -> Vec<&'static str> {
    now(store)
        .events
        .iter()
        .map(|event| event.detail.kind())
        .collect()
}

fn acquire(store: &Store, claim: &str, machine: &str, lease: Duration) -> Option<Token> {
    store
        .conn
        .query_row(
            ACQUIRE,
            params![claim, machine, "test", lease.as_secs_f64()],
            |r| r.get(0),
        )
        .optional()
        .unwrap()
        .map(|epoch| Token {
            claim: claim.to_owned(),
            machine: machine.to_owned(),
            epoch,
        })
}

const LONG: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_millis(50);

struct Fleet {
    nodes: String,
    rate: String,
    capacity: String,
    product: String,
}

fn fleet(store: &mut Store) -> Fleet {
    let nodes = graph::claim(store, &stated("The fleet has 100 nodes")).unwrap();
    let rate = graph::claim(store, &stated("Each node serves 1,000")).unwrap();
    let capacity = graph::claim(store, &stated("Capacity is 100,000")).unwrap();
    let product = graph::claim(store, &gives(&[&nodes, &rate], Some(&capacity))).unwrap();
    Fleet {
        nodes,
        rate,
        capacity,
        product,
    }
}

#[test]
fn one_entry_is_one_claim_named_by_its_hash() {
    let mut store = store("one-entry", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    assert_eq!(a.len(), 64);
    assert_eq!(a, stated("a").id());
    assert_eq!(graph::claim(&mut store, &stated("a")).unwrap(), a);
    assert_eq!(kinds(&store), ["claim"]);
    let b = graph::claim(&mut store, &stated("b")).unwrap();
    let c = graph::claim(&mut store, &stated("c")).unwrap();
    let and = graph::claim(&mut store, &gives(&[&a, &b], Some(&c))).unwrap();
    let not = graph::claim(&mut store, &gives(&[&a, &b], None)).unwrap();
    let one = graph::claim(&mut store, &gives(&[&a], Some(&c))).unwrap();
    assert_eq!(
        [&a, &b, &c, &and, &not, &one]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        6
    );
    assert_eq!(
        graph::claim(&mut store, &gives(&[&b, &a], Some(&c))).unwrap(),
        and
    );
    assert_eq!(
        graph::parts(&store.conn, &and).unwrap(),
        gives(&[&a, &b], Some(&c))
    );
}

#[test]
fn a_claim_is_named_by_its_number_or_its_id() {
    let mut store = store("named", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    let b = graph::claim(&mut store, &stated("b")).unwrap();
    let named = Parts {
        premises: ["px-1".to_owned(), b.clone()].into_iter().collect(),
        ..gives(&[], None)
    };
    assert_eq!(
        graph::claim(&mut store, &named).unwrap(),
        gives(&[&a, &b], None).id()
    );
    assert_eq!(
        refused(graph::claim(
            &mut store,
            &gives(&[&"px-9".to_owned()], None)
        )),
        "no claim px-9"
    );
}

#[test]
fn a_claim_whose_parts_state_nothing_is_refused_and_leaves_no_event() {
    let mut store = store("refused", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    let b = graph::claim(&mut store, &stated("b")).unwrap();
    let and = graph::claim(&mut store, &gives(&[&a], Some(&b))).unwrap();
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
        .map(|(parts, _)| refused(graph::claim(&mut store, parts)))
        .collect();
    assert_eq!(
        said,
        cases.iter().map(|(_, why)| why.clone()).collect::<Vec<_>>()
    );
    assert_eq!(
        refused(graph::revise(&mut store, &stated("a"), &a)),
        Refusal::RevisionOfItself.to_string()
    );
    assert_eq!(
        refused(graph::revise(&mut store, &stated("z"), &absent)),
        format!("no claim {absent}")
    );
    assert_eq!(kinds(&store), ["claim", "claim", "claim"]);
}

#[test]
fn the_log_is_append_only() {
    let mut store = store("append-only", std::process::id());
    let fleet = fleet(&mut store);
    graph::record(
        &mut store.conn,
        None,
        &fleet.product,
        &work("calculator"),
        0,
    )
    .unwrap();
    graph::revise(&mut store, &stated("The fleet has 10 nodes"), &fleet.nodes).unwrap();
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
    .map(|sql| store.conn.execute(&sql, []).unwrap_err().to_string())
    .collect();
    assert_eq!(said, vec!["the log is append-only"; 12]);
}

#[test]
fn a_revision_builds_each_claim_that_names_the_revised_premise_again_and_queues_it() {
    let mut store = store("built-again", std::process::id());
    let fleet = fleet(&mut store);
    graph::record(
        &mut store.conn,
        None,
        &fleet.product,
        &work("calculator"),
        0,
    )
    .unwrap();
    graph::record(&mut store.conn, None, &fleet.product, &work("abacus"), 1).unwrap();
    let ten = graph::revise(&mut store, &stated("The fleet has 10 nodes"), &fleet.nodes).unwrap();
    let again = gives(&[&ten, &fleet.rate], Some(&fleet.capacity));
    assert_eq!(
        now(&store)
            .events
            .iter()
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
        graph::live(&store.conn).unwrap(),
        Live {
            queued: vec![(again.id(), "calculator".to_owned())],
            ..Live::default()
        }
    );
    let one = graph::revise(&mut store, &stated("The fleet has 1 node"), &ten).unwrap();
    assert_eq!(
        now(&store)
            .events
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
    assert_eq!(graph::live(&store.conn).unwrap().queued.len(), 1);
}

#[test]
fn restating_an_earlier_entry_gives_the_earlier_claim() {
    let mut store = store("restated", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    let b = graph::revise(&mut store, &stated("b"), &a).unwrap();
    assert_eq!(graph::revise(&mut store, &stated("a"), &b).unwrap(), a);
    assert_eq!(kinds(&store), ["claim", "claim", "revise", "revise"]);
    assert_eq!(
        store
            .conn
            .prepare("SELECT claim, of FROM revision ORDER BY seq")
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
    let mut store = store("execution-entry", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    let first = graph::record(&mut store.conn, None, &a, &work("person"), 0).unwrap();
    let second = graph::record(&mut store.conn, None, &a, &work("checker"), 3).unwrap();
    assert_eq!(first.len(), 64);
    assert_ne!(first, second);
    let read: Vec<(String, Work, i32)> = now(&store)
        .events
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
        refused(graph::record(
            &mut store.conn,
            None,
            &absent,
            &work("person"),
            0
        )),
        format!("no claim {absent}")
    );
    assert_eq!(count(&store, "log"), 3);
}

#[test]
fn one_live_lease_per_claim_and_machine() {
    let mut store = store("one-lease", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    let token = acquire(&store, &a, "m", LONG).unwrap();
    assert_eq!(acquire(&store, &a, "m", LONG), None);
    let other = acquire(&store, &a, "n", LONG).unwrap();
    assert_eq!(
        graph::live(&store.conn).unwrap().leased,
        [(a.clone(), "m".to_owned()), (a.clone(), "n".to_owned())]
            .into_iter()
            .collect()
    );
    graph::record(&mut store.conn, Some(&token), &a, &work("m"), 0).unwrap();
    graph::record(&mut store.conn, Some(&other), &a, &work("n"), 1).unwrap();
    assert_eq!(count(&store, "log_fence"), 2);
}

#[test]
fn a_lapsed_lease_frees_the_claim_and_fences_its_holder() {
    let mut store = store("lapsed-lease", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    let lapsed = acquire(&store, &a, "m", SHORT).unwrap();
    std::thread::sleep(SHORT * 3);
    assert!(graph::live(&store.conn).unwrap().leased.is_empty());
    let live = acquire(&store, &a, "m", LONG).unwrap();
    assert_eq!((lapsed.epoch, live.epoch), (1, 2));
    assert_eq!(
        refused(graph::record(
            &mut store.conn,
            Some(&lapsed),
            &a,
            &work("m"),
            0
        )),
        "a lapsed or superseded token cannot write"
    );
    assert_eq!(count(&store, "log"), 1);
    assert_eq!(
        store
            .conn
            .execute("DELETE FROM token", [])
            .unwrap_err()
            .to_string(),
        "a token row keeps its epoch"
    );
}

#[test]
fn an_entry_is_queued_until_its_machine_starts_on_its_claim() {
    let mut store = store("queued", std::process::id());
    let a = graph::claim(&mut store, &stated("a")).unwrap();
    let b = graph::claim(&mut store, &stated("b")).unwrap();
    let entry = |claim: &String, machine: &str| (claim.clone(), machine.to_owned());
    graph::enqueue(
        &mut store,
        &[
            entry(&a, "m"),
            entry(&b, "m"),
            entry(&a, "n"),
            entry(&a, "m"),
        ],
    )
    .unwrap();
    assert_eq!(
        graph::live(&store.conn).unwrap().queued,
        [entry(&a, "m"), entry(&b, "m"), entry(&a, "n")]
    );
    acquire(&store, &a, "m", SHORT).unwrap();
    assert_eq!(
        graph::live(&store.conn).unwrap().queued,
        [entry(&b, "m"), entry(&a, "n")],
        "the other machine's entry on the claim stays"
    );
    graph::enqueue(&mut store, &[entry(&a, "m")]).unwrap();
    std::thread::sleep(SHORT * 3);
    assert_eq!(
        graph::live(&store.conn).unwrap().queued,
        [entry(&b, "m"), entry(&a, "n"), entry(&a, "m")]
    );
    let absent = stated("never claimed").id();
    assert_eq!(
        refused(graph::enqueue(&mut store, &[entry(&absent, "m")])),
        format!("no claim {absent}")
    );
    assert_eq!(
        store
            .conn
            .execute("DELETE FROM queue", [])
            .unwrap_err()
            .to_string(),
        "the queue is insert only"
    );
}
