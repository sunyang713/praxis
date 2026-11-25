#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{machine, now, stated, store};
use crate::cas::Hash;
use crate::execution::ACQUIRE;
use crate::{Abort, Detail, End, Of, Parts, Status, Store, Work};
use rusqlite::params;
use std::num::NonZeroI32;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(10);
const SHORT: Duration = Duration::from_secs(1);
const CONTEXT: &[u8] = b"statement 19\nPeak load is 60,000\n";

fn one(name: &str, pid: u32, script: &str) -> (Store, String, String) {
    let mut store = store(name, pid);
    let claim = crate::claim(&mut store, &stated("Peak load is 60,000")).unwrap();
    let machine = machine(&store, name, &format!("#!/bin/sh\n{script}\n"));
    (store, claim, machine)
}

fn reconciled(
    store: &mut Store,
    claim: &str,
    machine: &str,
    limit: Duration,
    now: fn() -> Instant,
) -> End {
    crate::enqueue(store, &[(claim.to_owned(), machine.to_owned())]).unwrap();
    let ended = crate::reconcile(store, "test", limit, now).unwrap();
    assert_eq!(
        ended
            .iter()
            .map(|(claim, machine, _)| (claim.as_str(), machine.as_str()))
            .collect::<Vec<_>>(),
        [(claim, machine)]
    );
    ended.first().unwrap().2
}

fn executions(store: &Store, claim: &str) -> Vec<(String, Work, i32)> {
    now(store)
        .events
        .into_iter()
        .filter(|event| event.claim == claim)
        .filter_map(|event| match event.detail {
            Detail::Execute(execution) => Some((execution.id, execution.work, execution.code)),
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .collect()
}

fn blob(store: &Store, hash: &str) -> Vec<u8> {
    store
        .conn
        .query_row("SELECT content FROM blobs WHERE hash = ?1", [hash], |r| {
            r.get(0)
        })
        .unwrap()
}

fn exit(code: i32) -> End {
    End::Unanswered(Abort::Exit(NonZeroI32::new(code).unwrap()))
}

fn probes_until_gone(pid: &[u8]) -> Option<u32> {
    let pid = String::from_utf8_lossy(pid).trim().to_owned();
    (1..=50).find(|_| {
        std::thread::sleep(Duration::from_millis(20));
        !Command::new("/bin/kill")
            .args(["-0", &pid])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    })
}

#[test]
fn an_exit_of_zero_is_an_execution_that_accepts_the_claim() {
    let script = r#"printf '%s|' "$#"; cat; printf 'the trace' >&2"#;
    let (mut store, claim, machine) = one("exit-zero", std::process::id(), script);
    assert_eq!(
        reconciled(&mut store, &claim, &machine, LIMIT, Instant::now),
        End::Answered
    );
    let answer = [b"0|".as_slice(), CONTEXT].concat();
    let [(_, work, code)]: [(String, Work, i32); 1] =
        executions(&store, &claim).try_into().unwrap();
    assert_eq!(
        (work.clone(), code),
        (
            Work {
                machine: machine.clone(),
                context: Hash::of(CONTEXT).to_string(),
                trace: Hash::of(b"the trace").to_string(),
                answer: Hash::of(&answer).to_string(),
            },
            0
        )
    );
    assert_eq!(blob(&store, &work.context), CONTEXT);
    assert_eq!(blob(&store, &work.answer), answer);
    assert_eq!(
        blob(&store, &machine),
        format!("#!/bin/sh\n{script}\n").as_bytes()
    );
    assert!(now(&store).accepted.contains(&claim));
}

#[test]
fn trace_writes_an_executions_trace_whole() {
    let (mut store, claim, machine) =
        one("trace-whole", std::process::id(), "printf 'the trace' >&2");
    reconciled(&mut store, &claim, &machine, LIMIT, Instant::now);
    let [(id, _, _)]: [(String, Work, i32); 1] = executions(&store, &claim).try_into().unwrap();
    let (piece, pieces) = std::sync::mpsc::channel();
    crate::trace(&store, &Of::Execution(id), SHORT, Sent(piece)).unwrap();
    assert_eq!(pieces.iter().collect::<Vec<_>>().concat(), b"the trace");
    assert!(matches!(
        crate::trace(&store, &Of::Execution("none".to_owned()), SHORT, Closed),
        Err(crate::Error::Missing(_))
    ));
}

#[test]
fn an_exit_but_zero_is_an_execution_that_accepts_nothing() {
    let (mut store, claim, machine) = one(
        "exit-three",
        std::process::id(),
        "printf 'partial'; printf 'why' >&2; exit 3",
    );
    assert_eq!(
        reconciled(&mut store, &claim, &machine, LIMIT, Instant::now),
        exit(3)
    );
    assert_eq!(
        executions(&store, &claim)
            .into_iter()
            .map(|(_, work, code)| (work.trace, work.answer, code))
            .collect::<Vec<_>>(),
        [(
            Hash::of(b"why").to_string(),
            Hash::of(b"partial").to_string(),
            3
        )]
    );
    assert!(now(&store).accepted.is_empty());
}

#[test]
fn a_machine_a_signal_ends_is_no_execution() {
    let (mut store, claim, machine) = one("signalled", std::process::id(), "kill -9 $$");
    assert_eq!(
        reconciled(&mut store, &claim, &machine, LIMIT, Instant::now),
        End::Unanswered(Abort::Signal(9))
    );
    assert!(executions(&store, &claim).is_empty());
}

#[test]
fn a_large_context_passes_through_whole() {
    let mut store = store("large", std::process::id());
    let statement: Vec<u8> = (0..1 << 20).map(|i: u32| i.to_le_bytes()[0] | 1).collect();
    let claim = crate::claim(
        &mut store,
        &Parts {
            statement,
            ..Parts::default()
        },
    )
    .unwrap();
    let tee = machine(&store, "tee", "#!/bin/sh\ntee /dev/stderr\n");
    assert_eq!(
        reconciled(&mut store, &claim, &tee, LIMIT, Instant::now),
        End::Answered
    );
    let [(_, work, _)]: [(String, Work, i32); 1] = executions(&store, &claim).try_into().unwrap();
    assert_eq!(work.answer, work.context);
    assert_eq!(work.trace, work.context);
    let ignores = machine(&store, "ignores", "#!/bin/sh\nexit 1\n");
    assert_eq!(
        reconciled(&mut store, &claim, &ignores, LIMIT, Instant::now),
        exit(1)
    );
}

#[test]
fn the_limit_ends_the_machine_and_leaves_no_execution() {
    let (mut store, claim, machine) = one("limit", std::process::id(), "echo started; sleep 30");
    let started = Instant::now();
    assert_eq!(
        reconciled(&mut store, &claim, &machine, SHORT, Instant::now),
        End::Unanswered(Abort::Timeout(Status::Signal(15)))
    );
    let took = started.elapsed();
    assert!(
        took < SHORT + Duration::from_secs(2),
        "SIGTERM was enough: {took:?}"
    );
    assert!(executions(&store, &claim).is_empty());
}

#[test]
fn a_machine_that_ignores_sigterm_gets_sigkill_after_the_grace_as_its_lease_ends() {
    let (mut store, claim, machine) = one(
        "grace",
        std::process::id(),
        "trap '' TERM; while :; do sleep 1; done",
    );
    crate::enqueue(&mut store, &[(claim.clone(), machine)]).unwrap();
    let limit = SHORT * 3;
    let started = Instant::now();
    let reconciled = crate::reconcile(&mut store, "test", limit, Instant::now);
    assert!(
        matches!(
            reconciled.as_deref(),
            Ok([(_, _, End::Unanswered(Abort::Timeout(Status::Signal(9))))])
        ) || matches!(&reconciled, Err(crate::Error::Lapsed(lapsed)) if *lapsed == claim),
        "the release races the lease's end at limit + GRACE until the lease renews (P65): {reconciled:?}"
    );
    let took = started.elapsed();
    assert!(
        took >= limit + Duration::from_secs(2) && took < limit + Duration::from_secs(5),
        "{took:?}"
    );
    assert!(executions(&store, &claim).is_empty());
}

#[test]
fn the_limit_reaches_the_machines_whole_group() {
    let (mut store, claim, _) = one("group-limit", std::process::id(), "true");
    let pid = store.dir.join("pid");
    let machine = machine(
        &store,
        "group",
        &format!(
            "#!/bin/sh\nsleep 30 & echo $! > '{}'; wait\n",
            pid.display()
        ),
    );
    assert_eq!(
        reconciled(&mut store, &claim, &machine, SHORT * 3, Instant::now),
        End::Unanswered(Abort::Timeout(Status::Signal(15)))
    );
    assert!(probes_until_gone(&std::fs::read(&pid).unwrap()).is_some());
}

#[test]
fn what_a_machine_leaves_behind_dies_with_it() {
    let (mut store, claim, machine) = one("leaves", std::process::id(), "sleep 30 & echo $!");
    let started = Instant::now();
    assert_eq!(
        reconciled(&mut store, &claim, &machine, LIMIT, Instant::now),
        End::Answered
    );
    let [(_, work, _)]: [(String, Work, i32); 1] = executions(&store, &claim).try_into().unwrap();
    assert!(probes_until_gone(&blob(&store, &work.answer)).is_some());
    assert!(started.elapsed() < Duration::from_secs(5));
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
fn trace_follows_a_machine_at_work_until_it_ends() {
    let mut store = store("follow", std::process::id());
    let claim = crate::claim(&mut store, &stated("say first, then second")).unwrap();
    let go = store.dir.join("go");
    let waits = machine(
        &store,
        "waits",
        &format!(
            "#!/bin/sh\nprintf first >&2; i=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf second >&2\n",
            go.display()
        ),
    );
    let root = store.dir.parent().unwrap().to_owned();
    let viewer = crate::open(crate::Place::At(&root)).unwrap();
    let working = {
        let (claim, waits) = (claim.clone(), waits.clone());
        std::thread::spawn(move || reconciled(&mut store, &claim, &waits, LIMIT, Instant::now))
    };
    let tick = Duration::from_millis(50);
    (0..200)
        .find(|_| {
            std::thread::sleep(Duration::from_millis(25));
            now(&viewer)
                .leased
                .contains(&(claim.clone(), waits.clone()))
        })
        .unwrap();
    assert!(crate::trace(&viewer, &Of::Claim(claim.clone()), tick, Closed).is_ok());
    assert!(!working.is_finished());
    assert!(executions(&viewer, &claim).is_empty());
    let (piece, pieces) = std::sync::mpsc::channel();
    let following = {
        let (root, claim) = (root.clone(), claim.clone());
        std::thread::spawn(move || {
            let store = crate::open(crate::Place::At(&root)).unwrap();
            crate::trace(&store, &Of::Claim(claim), tick, Sent(piece))
        })
    };
    assert_eq!(
        pieces.recv_timeout(Duration::from_secs(10)).unwrap(),
        b"first"
    );
    assert!(!working.is_finished());
    std::fs::write(&go, b"").unwrap();
    assert_eq!(pieces.iter().collect::<Vec<_>>().concat(), b"second");
    assert!(following.join().unwrap().is_ok());
    assert_eq!(working.join().unwrap(), End::Answered);
    assert_eq!(
        executions(&viewer, &claim)
            .into_iter()
            .map(|(_, work, _)| work.trace)
            .collect::<Vec<_>>(),
        [Hash::of(b"firstsecond").to_string()]
    );
    let mut store = crate::open(crate::Place::At(&root)).unwrap();
    let again = machine(&store, "again", "#!/bin/sh\nprintf again >&2\n");
    reconciled(&mut store, &claim, &again, LIMIT, Instant::now);
    let (piece, pieces) = std::sync::mpsc::channel();
    crate::trace(&viewer, &Of::Claim(claim), tick, Sent(piece)).unwrap();
    assert_eq!(
        pieces.iter().collect::<Vec<_>>().concat(),
        b"again",
        "the claim's latest work, which is another machine's first"
    );
}

#[test]
fn reconciliation_passes_over_an_entry_whose_lease_is_held_or_whose_machine_is_no_script() {
    let (mut store, claim, machine) = one("passes-over", std::process::id(), "cat");
    store
        .conn
        .query_row(ACQUIRE, params![claim, machine, "other", 60.0], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap();
    let absent = Hash::of(b"no script").to_string();
    crate::enqueue(
        &mut store,
        &[
            (claim.clone(), machine.clone()),
            (claim.clone(), absent.clone()),
        ],
    )
    .unwrap();
    assert!(
        crate::reconcile(&mut store, "test", LIMIT, Instant::now)
            .unwrap()
            .is_empty()
    );
    assert!(executions(&store, &claim).is_empty());
    assert_eq!(
        now(&store).queued,
        [(claim.clone(), machine), (claim, absent)],
        "an entry made after the lease was taken stays queued"
    );
}

#[test]
#[ignore = "calls the model"]
fn claude_vanilla_accepts_through_a_real_claude() {
    let mut store = store("claude-vanilla", std::process::id());
    let claim = crate::claim(&mut store, &stated("Two is an even number.")).unwrap();
    let script = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../machines/claude-vanilla"),
    )
    .unwrap();
    let vanilla = machine(&store, "claude-vanilla", &script);
    assert_eq!(
        reconciled(
            &mut store,
            &claim,
            &vanilla,
            Duration::from_secs(600),
            Instant::now
        ),
        End::Answered
    );
    let [(_, work, _)]: [(String, Work, i32); 1] = executions(&store, &claim).try_into().unwrap();
    let trace = String::from_utf8_lossy(&blob(&store, &work.trace)).into_owned();
    println!(
        "answer: {}",
        String::from_utf8_lossy(&blob(&store, &work.answer))
    );
    assert!(trace.contains("system · init · "), "{trace}");
    assert!(trace.contains("── success"), "{trace}");
}
