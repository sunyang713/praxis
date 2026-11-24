#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::Hash;
use praxis_core::delegate::{Abort, End, Status};
use praxis_core::run::{self, Error, Runner};
use praxis_core::standing;
use praxis_core::store::{self, Detail, Parts, Work};
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::num::NonZeroI32;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn script(name: &str, body: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn hash(machine: &Path) -> String {
    Hash::of(&std::fs::read(machine).unwrap()).to_string()
}

fn runner(limit: Duration, now: fn() -> Instant) -> Runner {
    Runner {
        holder: "test".into(),
        limit,
        now,
    }
}

const LIMIT: Duration = Duration::from_secs(10);

fn stated(statement: &str) -> Parts {
    Parts {
        statement: statement.as_bytes().to_vec(),
        ..Parts::default()
    }
}

fn graph() -> (Connection, String) {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
    let claim = store::claim(&mut conn, &stated("Peak load is 60,000")).unwrap();
    (conn, claim)
}

fn executions(conn: &Connection, claim: &str) -> Vec<(Work, i32)> {
    store::log(conn)
        .unwrap()
        .into_iter()
        .filter(|event| event.claim == claim)
        .filter_map(|event| match event.detail {
            Detail::Execute(execution) => Some((execution.work, execution.code)),
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .collect()
}

fn accepted(conn: &Connection) -> Vec<String> {
    standing::at(&store::log(conn).unwrap(), i64::MAX, &|_| true)
        .accepted
        .into_iter()
        .collect()
}

fn released(conn: &Connection, claim: &str, machine: &Path) {
    praxis_graph::acquire(conn, claim, &hash(machine), "next", Duration::from_secs(1)).unwrap();
}

const CONTEXT: &[u8] = b"statement 19\nPeak load is 60,000\n";

#[test]
fn an_exit_of_zero_is_an_execution_that_accepts_the_claim() {
    let (mut conn, claim) = graph();
    let machine = script(
        "run-accepts",
        r#"printf '%s|' "$#"; cat; printf 'the trace' >&2"#,
    );
    let exit = run::run(&mut conn, &runner(LIMIT, Instant::now), &machine, &claim).unwrap();
    let answer = [b"0|".as_slice(), CONTEXT].concat();
    let bytes = std::fs::read(&machine).unwrap();
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, answer);
    assert_eq!(exit.stderr, b"the trace");
    assert_eq!(
        executions(&conn, &claim),
        [(
            Work {
                machine: Hash::of(&bytes).to_string(),
                context: Hash::of(CONTEXT).to_string(),
                trace: Hash::of(b"the trace").to_string(),
                answer: Hash::of(&answer).to_string(),
            },
            0
        )]
    );
    [CONTEXT, b"the trace", &answer, &bytes]
        .iter()
        .for_each(|blob| {
            assert_eq!(
                praxis_cas::get(&conn, &Hash::of(blob)).unwrap(),
                blob.to_vec()
            );
        });
    assert_eq!(accepted(&conn), [claim.clone()]);
    released(&conn, &claim, &machine);
}

#[test]
fn an_exit_but_zero_is_an_execution_that_accepts_nothing() {
    let (mut conn, claim) = graph();
    let machine = script("run-declines", "printf 'partial'; printf 'why' >&2; exit 3");
    let exit = run::run(&mut conn, &runner(LIMIT, Instant::now), &machine, &claim).unwrap();
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(3).unwrap()))
    );
    assert_eq!(
        executions(&conn, &claim)
            .into_iter()
            .map(|(work, code)| (work.trace, work.answer, code))
            .collect::<Vec<_>>(),
        [(
            Hash::of(b"why").to_string(),
            Hash::of(b"partial").to_string(),
            3
        )]
    );
    assert!(accepted(&conn).is_empty());
    released(&conn, &claim, &machine);
}

#[test]
fn a_run_the_limit_ends_is_no_execution() {
    let (mut conn, claim) = graph();
    let machine = script("run-hangs", "sleep 30");
    let exit = run::run(
        &mut conn,
        &runner(Duration::from_secs(1), Instant::now),
        &machine,
        &claim,
    )
    .unwrap();
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Timeout(Status::Signal(15)))
    );
    assert!(executions(&conn, &claim).is_empty());
    released(&conn, &claim, &machine);
}

fn waits(name: &str, go: &Path) -> PathBuf {
    script(
        name,
        &format!(
            "printf first >&2; i=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf second >&2",
            go.display()
        ),
    )
}

#[test]
fn the_trace_is_in_the_store_while_the_machine_runs() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("run-live-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("praxis.db");
    let mut conn = store::open(&path).unwrap();
    let claim = store::claim(&mut conn, &stated("say first, then second")).unwrap();
    let go = dir.join("go");
    let machine = waits("run-live", &go);
    let viewer = store::open(&path).unwrap();
    let running = {
        let (machine, claim) = (machine.clone(), claim.clone());
        std::thread::spawn(move || {
            run::run(&mut conn, &runner(LIMIT, Instant::now), &machine, &claim)
        })
    };
    let seen = (0..200)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(25));
            praxis_graph::trace(&viewer, &claim)
                .unwrap()
                .filter(|seen| !seen.bytes.is_empty())
        })
        .unwrap();
    assert_eq!(
        seen,
        praxis_graph::Trace {
            machine: hash(&machine),
            epoch: 1,
            live: true,
            bytes: b"first".to_vec()
        }
    );
    assert!(executions(&viewer, &claim).is_empty());
    std::fs::write(&go, b"").unwrap();
    let exit = running.join().unwrap().unwrap();
    assert_eq!(exit.stderr, b"firstsecond");
    assert_eq!(
        praxis_graph::trace(&viewer, &claim).unwrap(),
        Some(praxis_graph::Trace {
            machine: hash(&machine),
            epoch: 1,
            live: false,
            bytes: b"firstsecond".to_vec()
        })
    );
    assert_eq!(
        executions(&viewer, &claim)
            .into_iter()
            .map(|(work, _)| work.trace)
            .collect::<Vec<_>>(),
        [Hash::of(b"firstsecond").to_string()]
    );
    std::thread::sleep(Duration::from_millis(5));
    let mut conn = store::open(&path).unwrap();
    let again = script("run-again", "printf again >&2");
    run::run(&mut conn, &runner(LIMIT, Instant::now), &again, &claim).unwrap();
    assert_eq!(
        praxis_graph::trace(&viewer, &claim).unwrap().map(|read| (
            read.machine,
            read.epoch,
            read.bytes
        )),
        Some((hash(&again), 1, b"again".to_vec())),
        "the claim's latest run, which is another machine's first"
    );
    std::fs::remove_dir_all(&dir).unwrap();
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

#[test]
fn follow_writes_the_trace_as_it_arrives_until_the_run_ends() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("run-follow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("praxis.db");
    let mut conn = store::open(&path).unwrap();
    let claim = store::claim(&mut conn, &stated("say first, then second")).unwrap();
    let go = dir.join("go");
    let machine = waits("run-follow", &go);
    let running = {
        let claim = claim.clone();
        std::thread::spawn(move || {
            run::run(&mut conn, &runner(LIMIT, Instant::now), &machine, &claim)
        })
    };
    let viewer = store::open(&path).unwrap();
    (0..200)
        .find(|_| {
            std::thread::sleep(Duration::from_millis(25));
            praxis_graph::trace(&viewer, &claim)
                .unwrap()
                .is_some_and(|seen| seen.live && !seen.bytes.is_empty())
        })
        .unwrap();
    let tick = Duration::from_millis(50);
    assert!(store::follow(&viewer, &claim, tick, Closed).is_ok());
    assert!(!running.is_finished());
    let (piece, pieces) = std::sync::mpsc::channel();
    let following = {
        let (path, claim) = (path.clone(), claim.clone());
        std::thread::spawn(move || {
            let conn = store::open(&path).unwrap();
            store::follow(&conn, &claim, tick, Sent(piece))
        })
    };
    assert_eq!(
        pieces.recv_timeout(Duration::from_secs(10)).unwrap(),
        b"first"
    );
    assert!(!running.is_finished());
    std::fs::write(&go, b"").unwrap();
    assert_eq!(pieces.iter().collect::<Vec<_>>().concat(), b"second");
    assert!(following.join().unwrap().is_ok());
    running.join().unwrap().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_machine_whose_lease_on_the_claim_is_held_does_not_run() {
    let (mut conn, claim) = graph();
    let machine = script("run-held", "cat");
    praxis_graph::acquire(
        &conn,
        &claim,
        &hash(&machine),
        "other",
        Duration::from_secs(60),
    )
    .unwrap();
    let refused = run::run(&mut conn, &runner(LIMIT, Instant::now), &machine, &claim);
    assert!(matches!(
        refused,
        Err(Error::Graph(praxis_graph::Error::Held(held))) if held == claim
    ));
    assert!(executions(&conn, &claim).is_empty());
}

#[test]
fn reconciliation_passes_over_an_entry_whose_machine_is_no_script() {
    let (mut conn, claim) = graph();
    let person = Hash::of(&store::interface("test", None)).to_string();
    store::enqueue(&mut conn, &[(claim.clone(), person.clone())]).unwrap();
    assert!(
        run::reconcile(&mut conn, &runner(LIMIT, Instant::now), &BTreeMap::new())
            .unwrap()
            .is_empty()
    );
    assert_eq!(store::live(&conn).unwrap().queued, [(claim, person)]);
}

#[test]
#[ignore = "calls the model"]
fn claude_vanilla_accepts_through_a_real_claude() {
    let (mut conn, _) = graph();
    let claim = store::claim(&mut conn, &stated("Two is an even number.")).unwrap();
    let exit = run::run(
        &mut conn,
        &runner(Duration::from_secs(600), Instant::now),
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../machines/claude-vanilla"),
        &claim,
    )
    .unwrap();
    println!("answer: {}", String::from_utf8_lossy(&exit.stdout));
    println!("trace: {} bytes", exit.stderr.len());
    let trace = String::from_utf8_lossy(&exit.stderr);
    assert_eq!(exit.end, End::Answered);
    assert!(trace.contains("\"session_id\""));
    assert!(
        trace
            .lines()
            .rev()
            .find(|line| line.starts_with('{'))
            .is_some_and(|line| line.contains("\"type\":\"result\"")),
        "{trace}"
    );
    assert_eq!(
        executions(&conn, &claim)
            .into_iter()
            .map(|(work, code)| (work.answer, code))
            .collect::<Vec<_>>(),
        [(Hash::of(&exit.stdout).to_string(), 0)]
    );
}
