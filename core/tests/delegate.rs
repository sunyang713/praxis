//! The delegate subprocess of complete-spec `:159-169` and `:232-241`: input
//! on stdin (PD12), the answer on stdout and the trace on stderr, the exit
//! code whether it answered (PD41), the timeout, the grace before SIGKILL,
//! and the group.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::delegate::{self, Abort, End, Status};
use std::num::NonZeroI32;
use std::process::Command;
use std::time::{Duration, Instant};

// The trace's sink for a test that reads the trace whole, from the exit.
fn whole(_: &[u8]) -> std::io::Result<()> {
    Ok(())
}

fn sh(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]);
    command
}

fn end(script: &str) -> End {
    delegate::run(sh(script), Vec::new(), Duration::from_secs(10), whole)
        .unwrap()
        .end
}

fn exit(code: i32) -> End {
    End::Unanswered(Abort::Exit(NonZeroI32::new(code).unwrap()))
}

// A pid the script printed is gone soon after `run` returns. Its parent shell
// died too, so init reaps it; until then `kill -0` still finds the zombie.
fn gone(stdout: &[u8]) -> bool {
    let pid = String::from_utf8_lossy(stdout).trim().to_owned();
    (0..50).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        !Command::new("/bin/kill")
            .args(["-0", &pid])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    })
}

// Exit 0 answered; every other end did not, exit 1 included (PD41).
#[test]
fn only_exit_zero_answers() {
    assert_eq!(end("exit 0"), End::Answered);
    assert_eq!(end("exit 1"), exit(1));
    assert_eq!(end("exit 3"), exit(3));
    assert_eq!(end("kill -9 $$"), End::Unanswered(Abort::Signal(9)));
}

#[test]
fn stdout_is_the_answer_and_stderr_the_trace() {
    let ran = delegate::run(
        sh("printf 'the answer'; printf 'the trace' >&2"),
        Vec::new(),
        Duration::from_secs(10),
        whole,
    )
    .unwrap();
    assert_eq!(ran.stdout, b"the answer");
    assert_eq!(ran.stderr, b"the trace");
}

// Each piece of stderr reaches the sink while the delegate runs (PD55): the
// first is there before the delegate, waiting on a file the test makes, can
// write the second. The whole is in the exit too. The wait is at most 10 s,
// the limit: a test that fails leaves no delegate behind, since the
// delegate's thread ends with the test.
#[test]
fn the_trace_arrives_while_the_delegate_runs() {
    let go = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("delegate-go-{}", std::process::id()));
    let script = format!(
        "printf first >&2; i=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf second >&2",
        go.display()
    );
    let (piece, pieces) = std::sync::mpsc::channel();
    let running = std::thread::spawn(move || {
        delegate::run(sh(&script), Vec::new(), Duration::from_secs(10), |bytes| {
            piece.send(bytes.to_vec()).map_err(std::io::Error::other)
        })
    });
    let first = pieces
        .iter()
        .scan(Vec::new(), |seen, bytes| {
            seen.extend(bytes);
            Some(seen.clone())
        })
        .find(|seen| seen.len() >= b"first".len())
        .unwrap();
    assert_eq!(first, b"first");
    assert!(!running.is_finished());
    std::fs::write(&go, b"").unwrap();
    let ran = running.join().unwrap().unwrap();
    assert_eq!(ran.end, End::Answered);
    assert_eq!(ran.stderr, b"firstsecond");
    assert_eq!(pieces.iter().collect::<Vec<_>>().concat(), b"second");
    std::fs::remove_file(&go).unwrap();
}

// A piece the sink refuses ends the run with that refusal, and the whole
// group with it. After its trace the leader forks without pause, so the
// kill meets it inside a fork, and a child forked under a group's kill can
// miss it: seen as a `sleep 30` left in a killed group, its leader gone,
// which held another test's leaked pipe ends (std on macOS sets
// close-on-exec after `pipe`) and kept that test 30 s. The leader wrote its
// pid, the group's id, to a file before its trace.
#[test]
fn a_piece_the_sink_refuses_ends_the_delegate() {
    let pid = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("delegate-refused-{}", std::process::id()));
    let started = Instant::now();
    let refused = delegate::run(
        sh(&format!(
            "echo $$ > '{}'; printf x >&2; i=0; while [ $i -lt 200 ]; do i=$((i+1)); sleep 10 & done; wait",
            pid.display()
        )),
        Vec::new(),
        Duration::from_secs(10),
        |_| Err(std::io::Error::other("the store is full")),
    );
    assert!(
        matches!(&refused, Err(e) if e.to_string() == "the store is full"),
        "{refused:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(5));
    let group = format!(
        "-{}",
        String::from_utf8_lossy(&std::fs::read(&pid).unwrap()).trim()
    );
    let emptied = (0..50).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        !Command::new("/bin/kill")
            .args(["-0", "--", &group])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    });
    assert!(emptied, "the group {group} kept a process");
    std::fs::remove_file(&pid).unwrap();
}

#[test]
fn the_input_arrives_on_stdin_and_ends() {
    let ran = delegate::run(
        sh("cat; echo end"),
        b"the context\n".to_vec(),
        Duration::from_secs(10),
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, End::Answered);
    assert_eq!(ran.stdout, b"the context\nend\n");
}

// Larger than a pipe buffer on all three pipes: none stalls the run.
#[test]
fn a_large_input_passes_through_whole() {
    let input: Vec<u8> = (0..1 << 20).map(|i: u32| i.to_le_bytes()[0]).collect();
    let ran = delegate::run(
        sh("tee /dev/stderr"),
        input.clone(),
        Duration::from_secs(10),
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, End::Answered);
    assert_eq!(ran.stdout, input);
    assert_eq!(ran.stderr, input);
}

#[test]
fn a_delegate_may_exit_without_reading_its_input() {
    let ran = delegate::run(
        sh("exit 1"),
        vec![0; 1 << 20],
        Duration::from_secs(10),
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, exit(1));
}

// A limit long enough for `sh` to start and run its first line while the
// other tests spawn theirs; 200 ms was not (the SIGTERM came first).
const LIMIT: Duration = Duration::from_secs(1);

#[test]
fn the_limit_ends_the_run_unanswered() {
    let started = Instant::now();
    let ran = delegate::run(sh("echo started; sleep 30"), Vec::new(), LIMIT, whole).unwrap();
    assert_eq!(ran.end, End::Unanswered(Abort::Timeout(Status::Signal(15))));
    assert_eq!(ran.stdout, b"started\n");
    let took = started.elapsed();
    assert!(
        took < LIMIT + Duration::from_secs(2),
        "SIGTERM was enough: {took:?}"
    );
}

#[test]
fn a_delegate_that_ignores_sigterm_gets_sigkill_after_the_grace() {
    let started = Instant::now();
    let ran = delegate::run(
        sh("trap '' TERM; while :; do sleep 1; done"),
        Vec::new(),
        LIMIT,
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, End::Unanswered(Abort::Timeout(Status::Signal(9))));
    let took = started.elapsed();
    assert!(
        took >= LIMIT + Duration::from_secs(2) && took < LIMIT + Duration::from_secs(5),
        "{took:?}"
    );
}

#[test]
fn the_timeout_reaches_the_whole_group() {
    let ran = delegate::run(sh("sleep 30 & echo $!; wait"), Vec::new(), LIMIT, whole).unwrap();
    assert_eq!(ran.end, End::Unanswered(Abort::Timeout(Status::Signal(15))));
    assert!(gone(&ran.stdout));
}

#[test]
fn what_the_delegate_leaves_running_dies_with_it() {
    let started = Instant::now();
    let ran = delegate::run(
        sh("sleep 30 & echo $!"),
        Vec::new(),
        Duration::from_secs(10),
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, End::Answered);
    assert!(gone(&ran.stdout));
    assert!(started.elapsed() < Duration::from_secs(2));
}
