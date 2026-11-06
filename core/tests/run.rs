//! The runner (automata-spec `:60`, `:74-96`): a claim run through a bound
//! machine, from its dependencies' materials to its own, through stand-in
//! delegates.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::Hash;
use praxis_core::binding::{self, Binding, Bound, Claude};
use praxis_core::context::{self, Context, Dependency, Name};
use praxis_core::delegate::Abort;
use praxis_core::run::{self, End, Error, Halt, Record, Runner};
use praxis_graph::{Compose, Ref};
use praxis_machine::{Accept, Machine, Step, Symbol, Target};
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

// An executable shell script named `name` under cargo's scratch folder.
fn script((name, body): (&str, &str)) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

// The stand-in claude answers with everything it read: the prompt, then the
// context.
fn runner(steps: usize) -> Runner {
    Runner {
        claude: Claude {
            program: script(("run-echo-claude", "cat")),
            workspace: PathBuf::from(env!("CARGO_TARGET_TMPDIR")),
        },
        holder: "test".into(),
        limit: Duration::from_secs(10),
        steps,
    }
}

const PROMPT: &[u8] = b"implement the request\n";

// Verify checks. `ONCE` rejects an implementation that has not seen a
// critique and approves one that has: implement echoes its context, so its
// second output holds verify's first one as `from 1`.
const ONCE: (&str, &str) = (
    "run-verify-once",
    "grep -q '^from 1 ' && { printf approved; exit 0; }; printf 'add tests'; exit 1",
);
const ALWAYS: (&str, &str) = ("run-verify-always", "printf 'add tests'; exit 1");
const PASS: (&str, &str) = ("run-verify-pass", "printf approved");
const BROKEN: (&str, &str) = ("run-verify-broken", "exit 3");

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

fn step(done: Option<Target>, fail: Option<Target>, see: &[usize]) -> Step<()> {
    Step {
        done,
        fail,
        see: see.iter().copied().collect(),
        bind: (),
    }
}

// implement (a prompt, sees verify) → verify (a check, sees implement);
// verify's `fail` goes back to implement.
fn implement_verify(verify: (&str, &str), accept: Accept) -> Bound {
    binding::bind(
        Machine::new(
            step(Some(Target::Step(1)), None, &[1]),
            vec![step(Some(Target::Final(0)), Some(Target::Step(0)), &[0])],
            vec![accept],
        )
        .unwrap(),
        vec![
            Binding::Prompt(PROMPT.to_vec()),
            Binding::Check(script(verify)),
        ],
    )
    .unwrap()
}

fn base(g: &Graph) -> Context {
    Context {
        request: b"build X".to_vec(),
        dependencies: BTreeMap::from([(
            g.design.parse::<Name>().unwrap(),
            Dependency {
                request: b"design X".to_vec(),
                material: b"the design".to_vec(),
            },
        )]),
        from: BTreeMap::new(),
    }
}

fn material(conn: &Connection, claim: &str) -> Option<String> {
    conn.query_row("SELECT form FROM material WHERE claim = ?1", [claim], |r| {
        r.get(0)
    })
    .ok()
}

fn accepted(conn: &Connection, claim: &str) -> bool {
    conn.query_row(
        "SELECT count(*) FROM truth WHERE claim = ?1",
        [claim],
        |r| r.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

// The lease is free again: another holder can take the claim.
fn released(g: &Graph) {
    praxis_graph::acquire(&g.conn, &g.build, "next", Duration::from_secs(1)).unwrap();
}

#[test]
fn implement_verify_retries_once_then_proves_and_accepts() {
    let mut g = graph();
    let trace = run::run(
        &mut g.conn,
        &runner(10),
        &implement_verify(ONCE, Accept::Auto),
        &g.build,
    )
    .unwrap();
    let symbols: Vec<(usize, Symbol)> = trace
        .records
        .iter()
        .map(|record| (record.step, record.symbol))
        .collect();
    assert_eq!(
        symbols,
        [
            (0, Symbol::Done),
            (1, Symbol::Fail),
            (0, Symbol::Done),
            (1, Symbol::Done)
        ]
    );
    // implement first sees the request and the dependency, and no output.
    let first = [PROMPT, &context::encode(&base(&g))].concat();
    // On the retry it sees verify's critique and not its own first try.
    let retry = [
        PROMPT,
        &context::encode(&Context {
            from: BTreeMap::from([(Name::from(1), b"add tests".to_vec())]),
            ..base(&g)
        }),
    ]
    .concat();
    let outputs: Vec<Vec<u8>> = trace
        .records
        .iter()
        .map(|record| praxis_cas::get(&g.conn, &record.output).unwrap())
        .collect();
    assert_eq!(
        outputs,
        [first, b"add tests".to_vec(), retry, b"approved".to_vec()]
    );
    let approved = Hash::of(b"approved");
    assert_eq!(
        trace.end,
        End::Proved {
            index: 0,
            material: approved,
            accept: Accept::Auto
        }
    );
    assert_eq!(material(&g.conn, &g.build), Some(approved.to_string()));
    assert!(accepted(&g.conn, &g.build));
}

#[test]
fn a_hold_final_proves_without_accepting() {
    let mut g = graph();
    let trace = run::run(
        &mut g.conn,
        &runner(10),
        &implement_verify(PASS, Accept::Hold),
        &g.build,
    )
    .unwrap();
    assert_eq!(
        trace.end,
        End::Proved {
            index: 0,
            material: Hash::of(b"approved"),
            accept: Accept::Hold
        }
    );
    assert_eq!(
        material(&g.conn, &g.build),
        Some(Hash::of(b"approved").to_string())
    );
    assert!(!accepted(&g.conn, &g.build));
    released(&g);
}

#[test]
fn an_error_halts_the_run_without_a_prove() {
    let mut g = graph();
    let trace = run::run(
        &mut g.conn,
        &runner(10),
        &implement_verify(BROKEN, Accept::Auto),
        &g.build,
    )
    .unwrap();
    assert_eq!(trace.records.len(), 1);
    assert_eq!(
        trace.end,
        End::Halted(Halt::Abort {
            step: 1,
            abort: Abort::Exit(3)
        })
    );
    assert_eq!(material(&g.conn, &g.build), None);
    released(&g);
}

#[test]
fn a_loop_that_never_passes_halts_at_the_step_limit() {
    let mut g = graph();
    let trace = run::run(
        &mut g.conn,
        &runner(5),
        &implement_verify(ALWAYS, Accept::Auto),
        &g.build,
    )
    .unwrap();
    assert_eq!(trace.records.len(), 5);
    assert_eq!(trace.end, End::Halted(Halt::Limit));
    assert_eq!(material(&g.conn, &g.build), None);
    released(&g);
}

#[test]
fn an_undefined_transition_halts_the_run() {
    let mut g = graph();
    let bound = binding::bind(
        Machine::new(
            step(Some(Target::Final(0)), None, &[]),
            Vec::new(),
            vec![Accept::Auto],
        )
        .unwrap(),
        vec![Binding::Check(script(("run-check-rejects", "exit 1")))],
    )
    .unwrap();
    let trace = run::run(&mut g.conn, &runner(10), &bound, &g.build).unwrap();
    assert_eq!(
        trace.records,
        [Record {
            step: 0,
            symbol: Symbol::Fail,
            output: Hash::of(b"")
        }]
    );
    assert_eq!(
        trace.end,
        End::Halted(Halt::Stuck {
            step: 0,
            symbol: Symbol::Fail
        })
    );
    released(&g);
}

#[test]
fn an_unaccepted_dependency_blocks_the_run() {
    let mut g = graph();
    praxis_graph::reject(&mut g.conn, &g.design).unwrap();
    let refused = run::run(
        &mut g.conn,
        &runner(10),
        &implement_verify(PASS, Accept::Auto),
        &g.build,
    );
    assert!(matches!(refused, Err(Error::Blocked(claim)) if claim == g.design));
    released(&g);
}

#[test]
fn a_held_claim_does_not_run() {
    let mut g = graph();
    praxis_graph::acquire(&g.conn, &g.build, "other", Duration::from_secs(60)).unwrap();
    let refused = run::run(
        &mut g.conn,
        &runner(10),
        &implement_verify(PASS, Accept::Auto),
        &g.build,
    );
    assert!(matches!(
        refused,
        Err(Error::Graph(praxis_graph::Error::Held(claim))) if claim == g.build
    ));
}
