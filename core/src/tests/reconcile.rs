#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{assign, by, claim, declare, execute, gives, head, now, person, stated, store};
use crate::{Abort, End, Ended, Execution, Machine, Of, Parts, Status, Store, Term, Worker};
use std::collections::BTreeSet;
use std::num::NonZeroI32;
use std::path::Path;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(10);
const SHORT: Duration = Duration::from_secs(1);
const CONTEXT: &[u8] = b"statement 19\nPeak load is 60,000\n";

fn script(body: &str) -> Vec<u8> {
    format!("#!/bin/sh\n{body}\n").into_bytes()
}

fn one(name: &str, pid: u32, body: &str) -> (Store, String, String, String) {
    let mut store = store(name, pid);
    let claim = claim(&mut store, &stated("Peak load is 60,000"));
    let bytes = script(body);
    let machine = crate::hash(&bytes);
    assign(&mut store, &claim, &Machine::Bytes(bytes));
    let environment = declare(&mut store, &[by(&machine)]);
    (store, claim, machine, environment)
}

fn reconciled(store: &mut Store, environment: &str, query: &str, worker: &Worker) -> Vec<Ended> {
    let head = head(store);
    crate::reconcile(
        store,
        head.first().map(String::as_str),
        environment,
        &query.parse::<Term>().unwrap(),
        worker,
    )
    .unwrap()
    .ended
}

fn worker(limit: Duration, now: fn() -> Instant) -> Worker<'static> {
    Worker {
        name: "test",
        limit,
        now,
    }
}

fn ended(claim: &str, machine: &str, end: End) -> Ended {
    Ended {
        claim: claim.to_owned(),
        machine: machine.to_owned(),
        end,
    }
}

fn executions(store: &Store, environment: &str) -> Vec<Execution> {
    now(store, environment).executions
}

fn blob(store: &Store, hash: &str) -> Vec<u8> {
    let conn = rusqlite::Connection::open(store.dir.join("praxis.db")).unwrap();
    conn.query_row("SELECT content FROM blobs WHERE hash = ?1", [hash], |r| {
        r.get(0)
    })
    .unwrap()
}

#[test]
fn an_exit_of_zero_is_an_execution_that_accepts_the_claim() {
    let body = r#"printf '%s|' "$#"; cat; printf 'the trace' >&2"#;
    let (mut store, claim, machine, environment) = one("reconcile-zero", std::process::id(), body);
    let worker = worker(LIMIT, Instant::now);
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker),
        [ended(&claim, &machine, End::Answered)]
    );
    let answer = [b"0|".as_slice(), CONTEXT].concat();
    let [execution]: [Execution; 1] = executions(&store, &environment).try_into().unwrap();
    assert_eq!(
        (
            &execution.machine,
            &execution.context,
            &execution.trace,
            &execution.answer,
            execution.code
        ),
        (
            &machine,
            &crate::hash(CONTEXT),
            &crate::hash(b"the trace"),
            &crate::hash(&answer),
            0
        )
    );
    assert_eq!(blob(&store, &execution.context), CONTEXT);
    assert_eq!(blob(&store, &execution.answer), answer);
    assert_eq!(blob(&store, &machine), script(body));
    assert!(
        now(&store, &environment).accepted.contains(&claim),
        "{claim}"
    );
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker),
        [],
        "nothing is pending once the machine ran"
    );
}

#[test]
fn trace_writes_an_executions_trace_whole() {
    let (mut store, _, _, environment) = one(
        "reconcile-trace",
        std::process::id(),
        "printf 'the trace' >&2",
    );
    reconciled(&mut store, &environment, "*", &worker(LIMIT, Instant::now));
    let [execution]: [Execution; 1] = executions(&store, &environment).try_into().unwrap();
    let (piece, pieces) = std::sync::mpsc::channel();
    crate::trace(&store, &Of::Execution(execution.id), SHORT, Sent(piece)).unwrap();
    assert_eq!(pieces.iter().collect::<Vec<_>>().concat(), b"the trace");
    assert_eq!(
        crate::trace(&store, &Of::Execution("none".to_owned()), SHORT, Closed)
            .map_err(|e| e.to_string()),
        Err(crate::Error::NoExecution("none".to_owned()).to_string())
    );
}

#[test]
fn an_exit_but_zero_is_an_execution_that_accepts_nothing() {
    let (mut store, claim, machine, environment) = one(
        "reconcile-three",
        std::process::id(),
        "printf 'partial'; printf 'why' >&2; exit 3",
    );
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker(LIMIT, Instant::now)),
        [ended(
            &claim,
            &machine,
            End::Unanswered(Abort::Exit(NonZeroI32::new(3).unwrap()))
        )]
    );
    assert_eq!(
        executions(&store, &environment)
            .into_iter()
            .map(|execution| (execution.trace, execution.answer, execution.code))
            .collect::<Vec<_>>(),
        [(crate::hash(b"why"), crate::hash(b"partial"), 3)]
    );
    assert_eq!(now(&store, &environment).accepted.len(), 0);
}

#[test]
fn a_machine_a_signal_ends_is_no_execution_and_stays_pending() {
    let (mut store, claim, machine, environment) =
        one("reconcile-signal", std::process::id(), "kill -9 $$");
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker(LIMIT, Instant::now)),
        [ended(&claim, &machine, End::Unanswered(Abort::Signal(9)))]
    );
    assert_eq!(executions(&store, &environment), []);
    assert_eq!(
        now(&store, &environment).pending.len(),
        1,
        "its lease was released, so the pair is pending again"
    );
}

#[test]
fn the_limit_ends_the_machine_and_leaves_no_execution() {
    let (mut store, claim, machine, environment) =
        one("reconcile-limit", std::process::id(), "sleep 2147483647");
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker(SHORT, Instant::now)),
        [ended(
            &claim,
            &machine,
            End::Unanswered(Abort::Timeout(Status::Signal(15)))
        )]
    );
    assert_eq!(executions(&store, &environment), []);
}

#[test]
fn what_a_machine_leaves_behind_dies_with_it() {
    let (mut store, claim, machine, environment) =
        one("reconcile-leaves", std::process::id(), "sleep 2147483647 &");
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker(LIMIT, Instant::now)),
        [ended(&claim, &machine, End::Answered)],
        "returned once the leftover, which holds stdout and never ends by itself, was killed"
    );
}

#[test]
fn a_large_context_passes_through_whole() {
    let mut store = store("reconcile-large", std::process::id());
    let statement: Vec<u8> = (0..1 << 20).map(|i: u32| i.to_le_bytes()[0] | 1).collect();
    let claim = claim(
        &mut store,
        &Parts {
            statement,
            ..Parts::default()
        },
    );
    let tee = script("tee /dev/stderr");
    let ignores = script("exit 1");
    assign(&mut store, &claim, &Machine::Bytes(tee.clone()));
    assign(&mut store, &claim, &Machine::Bytes(ignores.clone()));
    let environment = declare(
        &mut store,
        &[Machine::Bytes(tee.clone()), Machine::Bytes(ignores)],
    );
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker(LIMIT, Instant::now)).len(),
        2
    );
    let tee = crate::hash(&tee);
    let execution = executions(&store, &environment)
        .into_iter()
        .find(|execution| execution.machine == tee)
        .unwrap();
    assert_eq!(
        (&execution.answer, &execution.trace),
        (&execution.context, &execution.context)
    );
    assert_eq!(
        now(&store, &environment)
            .sets
            .get("contested")
            .map(BTreeSet::len),
        Some(1)
    );
}

#[test]
fn reconciliation_runs_what_an_execution_makes_pending_and_only_what_the_query_names() {
    let mut store = store("reconcile-follows", std::process::id());
    let accepts = script("exit 0");
    let machine = crate::hash(&accepts);
    let a = claim(&mut store, &stated("a"));
    let b = claim(&mut store, &stated("b"));
    let k = claim(&mut store, &gives(&[&a], Some(&b)));
    let other = claim(&mut store, &stated("other"));
    [&a, &k, &other]
        .into_iter()
        .for_each(|claim| drop(assign(&mut store, claim, &Machine::Bytes(accepts.clone()))));
    let environment = declare(&mut store, &[by(&machine)]);
    let query = format!("(union \"{a}\" \"{k}\")");
    let before = head(&store);
    let reconciled_two = crate::reconcile(
        &mut store,
        before.first().map(String::as_str),
        &environment,
        &query.parse::<Term>().unwrap(),
        &worker(LIMIT, Instant::now),
    )
    .unwrap();
    assert_eq!(
        reconciled_two.ended,
        [
            ended(&a, &machine, End::Answered),
            ended(&k, &machine, End::Answered)
        ]
    );
    let graph = crate::at(&store, reconciled_two.event.as_deref(), Some(&environment)).unwrap();
    assert_eq!(
        (graph.accepted.contains(&b), graph.accepted.contains(&other)),
        (true, false)
    );
    assert_eq!(
        graph
            .events
            .iter()
            .rev()
            .take(2)
            .map(|event| event.act.word())
            .collect::<Vec<_>>(),
        ["execute", "execute"],
        "each execute is written after the event reconciliation read"
    );
}

#[test]
fn reconciliation_passes_over_a_leased_pair_and_a_machine_with_no_bytes() {
    let (mut store, claim, machine, _) = one("reconcile-passes", std::process::id(), "cat");
    let somebody = person("somebody");
    assign(&mut store, &claim, &by(&somebody));
    let environment = declare(&mut store, &[by(&machine), by(&somebody)]);
    let conn = rusqlite::Connection::open(store.dir.join("praxis.db")).unwrap();
    conn.execute(
        "INSERT INTO lease (claim, machine, holder, token, expires, started)
         VALUES (?1, ?2, 'other', 1, unixepoch('subsec') + 60, 'now')",
        [&claim, &machine],
    )
    .unwrap();
    assert_eq!(
        reconciled(&mut store, &environment, "*", &worker(LIMIT, Instant::now)),
        []
    );
    let graph = now(&store, &environment);
    assert_eq!(
        (
            graph.pending.len(),
            graph.sets.get("leased").map(BTreeSet::len)
        ),
        (2, Some(1)),
        "the person's pair stays pending for the person"
    );
    execute(&mut store, &claim, &somebody, 0);
    assert_eq!(now(&store, &environment).pending.len(), 1);
}

#[test]
#[ignore = "calls the model"]
fn claude_vanilla_accepts_through_a_real_claude() {
    let mut store = store("claude-vanilla", std::process::id());
    let claim = claim(&mut store, &stated("Two is an even number."));
    let vanilla =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../machines/claude-vanilla"))
            .unwrap();
    assign(&mut store, &claim, &Machine::Bytes(vanilla.clone()));
    let environment = declare(&mut store, &[Machine::Bytes(vanilla)]);
    let ran = reconciled(
        &mut store,
        &environment,
        "*",
        &worker(Duration::from_secs(600), Instant::now),
    );
    assert_eq!(
        ran.into_iter().map(|ended| ended.end).collect::<Vec<_>>(),
        [End::Answered]
    );
    let [execution]: [Execution; 1] = executions(&store, &environment).try_into().unwrap();
    let trace = String::from_utf8_lossy(&blob(&store, &execution.trace)).into_owned();
    println!(
        "answer: {}",
        String::from_utf8_lossy(&blob(&store, &execution.answer))
    );
    assert!(trace.contains("system · init · "), "{trace}");
    assert!(trace.contains("── success"), "{trace}");
}

struct Sent(std::sync::mpsc::Sender<Vec<u8>>);
struct Closed;

impl std::io::Write for Sent {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .send(bytes.to_vec())
            .map(|()| bytes.len())
            .map_err(std::io::Error::other)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl std::io::Write for Closed {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::ErrorKind::BrokenPipe.into())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
