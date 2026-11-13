//! The runner (PD40, PD41): a claim run through one command, from its
//! dependencies' proofs to its own, through stand-in machines, each run
//! recorded as work (PD39, PD43, PD44).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::Hash;
use praxis_core::context::{self, Context, Dependency, Name};
use praxis_core::delegate::{Abort, End, Status};
use praxis_core::run::{self, Error, Runner};
use praxis_graph::{Compose, Ref, Work};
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

fn runner(limit: Duration) -> Runner {
    Runner {
        holder: "test".into(),
        limit,
    }
}

const LIMIT: Duration = Duration::from_secs(10);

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
    praxis_core::store::prove(&mut conn, &design, b"a test", b"the design", 0.0).unwrap();
    praxis_graph::accept(&mut conn, &design).unwrap();
    Graph {
        conn,
        design,
        build,
    }
}

// The claim's proof, if it has one: the work that answered it.
fn proof(conn: &Connection, claim: &str) -> Option<Work> {
    conn.query_row(
        "SELECT machine, context, trace, answer FROM proof WHERE claim = ?1",
        [claim],
        |r| {
            Ok(Work {
                machine: r.get(0)?,
                context: r.get(1)?,
                trace: r.get(2)?,
                answer: r.get(3)?,
            })
        },
    )
    .ok()
}

// The claim's work rows, oldest first: the four hashes, the end, and the
// code.
fn work(conn: &Connection, claim: &str) -> Vec<(Work, String, i64)> {
    conn.prepare(
        "SELECT machine, context, trace, answer, \"end\", code FROM work
         WHERE claim = ?1 ORDER BY id",
    )
    .unwrap()
    .query_map([claim], |r| {
        Ok((
            Work {
                machine: r.get(0)?,
                context: r.get(1)?,
                trace: r.get(2)?,
                answer: r.get(3)?,
            },
            r.get(4)?,
            r.get(5)?,
        ))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

// The lease is free again: another holder can take the claim.
fn released(g: &Graph) {
    praxis_graph::acquire(&g.conn, &g.build, "next", Duration::from_secs(1)).unwrap();
}

// The machine prints its argument count, then the context it read; its
// trace goes to stderr. The work is recorded and is the proof, its machine
// the script's bytes (PD42); the run leaves the accept to the person (PD34).
#[test]
fn an_answer_is_recorded_and_proves_the_claim_and_leaves_it_unaccepted() {
    let mut g = graph();
    let machine = script(
        "run-answers",
        r#"printf '%s|' "$#"; cat; printf 'the trace' >&2"#,
    );
    let exit = run::run(&mut g.conn, &runner(LIMIT), &machine, &g.build).unwrap();
    let context = context::encode(&Context {
        request: b"build X".to_vec(),
        dependencies: BTreeMap::from([(
            g.design.parse::<Name>().unwrap(),
            Dependency {
                request: b"design X".to_vec(),
                proof: b"the design".to_vec(),
            },
        )]),
    });
    let answer = [b"0|".as_slice(), &context].concat();
    let script = std::fs::read(&machine).unwrap();
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, answer);
    assert_eq!(exit.stderr, b"the trace");
    let done = Work {
        machine: Hash::of(&script).to_string(),
        context: Hash::of(&context).to_string(),
        trace: Hash::of(b"the trace").to_string(),
        answer: Hash::of(&answer).to_string(),
    };
    assert_eq!(
        work(&g.conn, &g.build),
        [(done.clone(), "answered".into(), 0)]
    );
    assert_eq!(proof(&g.conn, &g.build), Some(done));
    [context.as_slice(), b"the trace", &answer, &script]
        .iter()
        .for_each(|bytes| {
            assert_eq!(
                praxis_cas::get(&g.conn, &Hash::of(bytes)).unwrap(),
                bytes.to_vec()
            );
        });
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

// Exit 1 is no verdict (PD41): the machine did not answer, and its work is
// recorded all the same.
#[test]
fn an_exit_but_zero_is_recorded_and_proves_nothing() {
    let mut g = graph();
    let machine = script(
        "run-unanswered",
        "printf 'partial'; printf 'why' >&2; exit 1",
    );
    let exit = run::run(&mut g.conn, &runner(LIMIT), &machine, &g.build).unwrap();
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()))
    );
    assert_eq!(exit.stdout, b"partial");
    assert_eq!(exit.stderr, b"why");
    assert_eq!(
        work(&g.conn, &g.build)
            .into_iter()
            .map(|(work, end, code)| (work.trace, work.answer, end, code))
            .collect::<Vec<_>>(),
        [(
            Hash::of(b"why").to_string(),
            Hash::of(b"partial").to_string(),
            "exit".into(),
            1
        )]
    );
    assert_eq!(proof(&g.conn, &g.build), None);
    released(&g);
}

// The limit ends the machine; SIGTERM ends `sh`, so the code is 15.
#[test]
fn a_timeout_is_recorded_with_the_signal_that_ended_it() {
    let mut g = graph();
    let exit = run::run(
        &mut g.conn,
        &runner(Duration::from_secs(1)),
        &script("run-hangs", "printf 'begun' >&2; sleep 30"),
        &g.build,
    )
    .unwrap();
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Timeout(Status::Signal(15)))
    );
    assert_eq!(
        work(&g.conn, &g.build)
            .into_iter()
            .map(|(work, end, code)| (work.trace, end, code))
            .collect::<Vec<_>>(),
        [(Hash::of(b"begun").to_string(), "timeout".into(), 15)]
    );
    assert_eq!(proof(&g.conn, &g.build), None);
    released(&g);
}

// The trace goes into the store as it arrives (PD55): a second connection,
// a viewer's, reads the first piece while the machine, waiting on a file the
// test makes, has written no other and no work is recorded. Joined, the
// pieces are the work's trace; the next run's trace is its own. The machine
// waits at most 10 s, `LIMIT`: a test that fails leaves no machine behind,
// since the delegate's thread ends with the test.
#[test]
fn the_trace_is_in_the_store_while_the_machine_runs() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("run-live-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("praxis.db");
    let mut conn = praxis_core::store::open(&path).unwrap();
    let claim = praxis_graph::claim(&mut conn, "say first, then second").unwrap();
    let go = dir.join("go");
    let machine = script(
        "run-live",
        &format!(
            "printf first >&2; i=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf second >&2",
            go.display()
        ),
    );
    let viewer = praxis_core::store::open(&path).unwrap();
    let running = {
        let (machine, claim) = (machine.clone(), claim.clone());
        std::thread::spawn(move || run::run(&mut conn, &runner(LIMIT), &machine, &claim))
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
            epoch: 1,
            live: true,
            bytes: b"first".to_vec()
        }
    );
    assert!(work(&viewer, &claim).is_empty());
    std::fs::write(&go, b"").unwrap();
    let exit = running.join().unwrap().unwrap();
    assert_eq!(exit.stderr, b"firstsecond");
    assert_eq!(
        praxis_graph::trace(&viewer, &claim).unwrap(),
        Some(praxis_graph::Trace {
            epoch: 1,
            live: false,
            bytes: b"firstsecond".to_vec()
        })
    );
    assert_eq!(
        work(&viewer, &claim)
            .into_iter()
            .map(|(work, _, _)| work.trace)
            .collect::<Vec<_>>(),
        [Hash::of(b"firstsecond").to_string()]
    );
    let mut conn = praxis_core::store::open(&path).unwrap();
    run::run(
        &mut conn,
        &runner(LIMIT),
        &script("run-again", "printf again >&2"),
        &claim,
    )
    .unwrap();
    assert_eq!(
        praxis_graph::trace(&viewer, &claim)
            .unwrap()
            .map(|again| (again.epoch, again.bytes)),
        Some((2, b"again".to_vec()))
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

// A writer that hands each write on as it comes, and one already closed,
// as a pager's pipe is once it quits.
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

// `follow` writes a run's trace as it arrives (PD55): what the store held
// when it began, then what came, until the run ends. A follower that came
// while the machine waited, past its first piece, writes the first piece
// before the machine writes its second, and the whole by the end. A writer
// that closed, a pager that quit, ends it while the run goes on.
#[test]
fn follow_writes_the_trace_as_it_arrives_until_the_run_ends() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("run-follow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("praxis.db");
    let mut conn = praxis_core::store::open(&path).unwrap();
    let claim = praxis_graph::claim(&mut conn, "say first, then second").unwrap();
    let go = dir.join("go");
    let machine = script(
        "run-follow",
        &format!(
            "printf first >&2; i=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf second >&2",
            go.display()
        ),
    );
    let running = {
        let claim = claim.clone();
        std::thread::spawn(move || run::run(&mut conn, &runner(LIMIT), &machine, &claim))
    };
    let viewer = praxis_core::store::open(&path).unwrap();
    (0..200)
        .find(|_| {
            std::thread::sleep(Duration::from_millis(25));
            praxis_graph::trace(&viewer, &claim)
                .unwrap()
                .is_some_and(|seen| seen.live && !seen.bytes.is_empty())
        })
        .unwrap();
    let tick = Duration::from_millis(50);
    assert!(praxis_core::store::follow(&viewer, &claim, tick, Closed).is_ok());
    assert!(!running.is_finished());
    let (piece, pieces) = std::sync::mpsc::channel();
    let following = {
        let (path, claim) = (path.clone(), claim.clone());
        std::thread::spawn(move || {
            let conn = praxis_core::store::open(&path).unwrap();
            praxis_core::store::follow(&conn, &claim, tick, Sent(piece))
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
fn an_unaccepted_dependency_blocks_the_run() {
    let mut g = graph();
    praxis_graph::reject(&mut g.conn, &g.design).unwrap();
    let refused = run::run(
        &mut g.conn,
        &runner(LIMIT),
        &script("run-blocked", "cat"),
        &g.build,
    );
    assert!(matches!(refused, Err(Error::Blocked(claim)) if claim == g.design));
    assert!(work(&g.conn, &g.build).is_empty());
    released(&g);
}

#[test]
fn a_held_claim_does_not_run() {
    let mut g = graph();
    praxis_graph::acquire(&g.conn, &g.build, "other", Duration::from_secs(60)).unwrap();
    let refused = run::run(
        &mut g.conn,
        &runner(LIMIT),
        &script("run-held", "cat"),
        &g.build,
    );
    assert!(matches!(
        refused,
        Err(Error::Graph(praxis_graph::Error::Held(claim))) if claim == g.build
    ));
    assert!(work(&g.conn, &g.build).is_empty());
}

// A store in memory with claims `first`, `then` (which depends on `first`),
// `fails`, `whole` (which has a part), and `idle`, each by its request.
fn queue() -> (Connection, BTreeMap<&'static str, String>) {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
    let mut claim = |request| praxis_graph::claim(&mut conn, request).unwrap();
    let [first, fails, whole, idle] = ["first", "fails", "whole", "idle"].map(&mut claim);
    let new = |conn: &mut Connection, on: &str, request: &str, plan: Compose| {
        praxis_graph::compose(
            conn,
            on,
            &Compose {
                claims: vec![request.into()],
                ..plan
            },
        )
        .unwrap()
        .concat()
    };
    let then = new(
        &mut conn,
        &first,
        "then",
        Compose {
            deps: vec![(Ref::New(0), Ref::Existing(first.clone()))],
            ..Compose::default()
        },
    );
    let part = new(
        &mut conn,
        &whole,
        "a part",
        Compose {
            parts: vec![(Ref::New(0), Ref::Existing(whole.clone()))],
            ..Compose::default()
        },
    );
    let ids = BTreeMap::from([
        ("first", first),
        ("then", then),
        ("fails", fails),
        ("whole", whole),
        ("part", part),
        ("idle", idle),
    ]);
    (conn, ids)
}

// A drain (PD60) runs the runnable claims (PD58) one at a time, in the order
// enqueued, and accepts each that answered. `then` comes first in the queue
// but waits on `first`, which the drain accepts; `fails` runs, fails, and its
// entry is used up; `whole` has a part, so it is no leaf and never runs; and
// `idle` was never enqueued. A second drain finds nothing to run.
#[test]
fn a_drain_runs_the_runnable_claims_in_the_order_enqueued_and_accepts_each_answer() {
    let (mut conn, ids) = queue();
    let id = |name: &str| ids.get(name).cloned().unwrap();
    let machine = script(
        "drain-answers",
        "if grep -q fails; then exit 1; fi; printf done",
    );
    praxis_graph::enqueue(&mut conn, &["then", "fails", "first", "whole"].map(id)).unwrap();
    let ran = run::drain(&mut conn, &runner(LIMIT), &machine).unwrap();
    assert_eq!(
        ran,
        [
            (
                id("fails"),
                End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()))
            ),
            (id("first"), End::Answered),
            (id("then"), End::Answered),
        ]
    );
    let snapshot = praxis_graph::snapshot(&conn).unwrap();
    assert_eq!(snapshot.truth, [id("first"), id("then")].into());
    assert_eq!(snapshot.proof.len(), 2);
    assert_eq!(snapshot.queued, [id("whole")]);
    assert!(
        run::drain(&mut conn, &runner(LIMIT), &machine)
            .unwrap()
            .is_empty()
    );
    assert_eq!(praxis_graph::work(&conn).unwrap().len(), 3);
}

// A refused run ends the drain: `then`'s dependency is true with no proof to
// hand on, so the run is blocked and leaves `then` queued, with no work.
#[test]
fn a_refused_run_ends_the_drain_and_leaves_its_claim_queued() {
    let (mut conn, ids) = queue();
    let id = |name: &str| ids.get(name).cloned().unwrap();
    praxis_graph::accept(&mut conn, &id("first")).unwrap();
    praxis_graph::enqueue(&mut conn, &[id("then")]).unwrap();
    let refused = run::drain(&mut conn, &runner(LIMIT), &script("drain-blocked", "cat"));
    assert!(matches!(refused, Err(Error::Blocked(claim)) if claim == id("first")));
    assert_eq!(praxis_graph::snapshot(&conn).unwrap().queued, [id("then")]);
    assert!(praxis_graph::work(&conn).unwrap().is_empty());
}

// `RUNNABLE` is SPEC's row for it, word for word.
#[test]
fn runnable_is_the_specs_query() {
    let spec = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../SPEC.md")).unwrap();
    assert!(
        spec.lines().any(|line| line.starts_with("| runnable")
            && line.ends_with(&format!("`{}` |", run::RUNNABLE))),
        "{}",
        run::RUNNABLE
    );
}

// `praxis/machines/claude-once` through the `claude` that PATH finds, on a
// claim of its own in a store in memory. It calls the model, so it runs only
// by name, from the HOME the model's login lives in:
// `cargo test --release -p praxis-core --test run -- --ignored --nocapture`.
#[test]
#[ignore = "calls the model"]
fn claude_once_answers_through_a_real_claude() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
    let claim = praxis_graph::claim(
        &mut conn,
        "Reply with the single word `done` and nothing else. Read no file and call no tool.",
    )
    .unwrap();
    let exit = run::run(
        &mut conn,
        &runner(Duration::from_secs(600)),
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../machines/claude-once"),
        &claim,
    )
    .unwrap();
    println!("answer: {}", String::from_utf8_lossy(&exit.stdout));
    println!("trace: {} bytes", exit.stderr.len());
    let trace = String::from_utf8_lossy(&exit.stderr);
    println!(
        "trace begins: {}",
        trace.chars().take(600).collect::<String>()
    );
    println!(
        "trace ends: {}",
        trace
            .chars()
            .rev()
            .take(600)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<String>()
    );
    assert_eq!(exit.end, End::Answered);
    // The trace is the stream-json events (PD54): the session named, the
    // `result` last.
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
        proof(&conn, &claim).map(|work| work.answer),
        Some(Hash::of(&exit.stdout).to_string())
    );
}
