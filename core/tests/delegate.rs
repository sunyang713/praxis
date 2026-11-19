#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::delegate::{self, Abort, End, Status};
use std::num::NonZeroI32;
use std::process::Command;
use std::time::{Duration, Instant};

fn whole(_: &[u8]) -> std::io::Result<()> {
    Ok(())
}

fn sh(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]);
    command
}

fn end(script: &str, now: fn() -> Instant) -> End {
    delegate::run(sh(script), Vec::new(), Duration::from_secs(10), now, whole)
        .unwrap()
        .end
}

fn exit(code: i32) -> End {
    End::Unanswered(Abort::Exit(NonZeroI32::new(code).unwrap()))
}

fn probes_until_gone(stdout: &[u8]) -> Option<u32> {
    let pid = String::from_utf8_lossy(stdout).trim().to_owned();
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
fn only_exit_zero_answers() {
    assert_eq!(end("exit 0", Instant::now), End::Answered);
    assert_eq!(end("exit 1", Instant::now), exit(1));
    assert_eq!(end("exit 3", Instant::now), exit(3));
    assert_eq!(
        end("kill -9 $$", Instant::now),
        End::Unanswered(Abort::Signal(9))
    );
}

#[test]
fn stdout_is_the_answer_and_stderr_the_trace() {
    let ran = delegate::run(
        sh("printf 'the answer'; printf 'the trace' >&2"),
        Vec::new(),
        Duration::from_secs(10),
        Instant::now,
        whole,
    )
    .unwrap();
    assert_eq!(ran.stdout, b"the answer");
    assert_eq!(ran.stderr, b"the trace");
}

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
        delegate::run(
            sh(&script),
            Vec::new(),
            Duration::from_secs(10),
            Instant::now,
            |bytes| piece.send(bytes.to_vec()).map_err(std::io::Error::other),
        )
    });
    let first = pieces
        .iter()
        .try_fold(Vec::new(), |seen: Vec<u8>, bytes| {
            let seen = [seen, bytes].concat();
            if seen.len() >= b"first".len() {
                Err(seen)
            } else {
                Ok(seen)
            }
        })
        .unwrap_err();
    assert_eq!(first, b"first");
    assert!(!running.is_finished());
    std::fs::write(&go, b"").unwrap();
    let ran = running.join().unwrap().unwrap();
    assert_eq!(ran.end, End::Answered);
    assert_eq!(ran.stderr, b"firstsecond");
    assert_eq!(pieces.iter().collect::<Vec<_>>().concat(), b"second");
    std::fs::remove_file(&go).unwrap();
}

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
        Instant::now,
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
        Instant::now,
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, End::Answered);
    assert_eq!(ran.stdout, b"the context\nend\n");
}

#[test]
fn a_large_input_passes_through_whole() {
    let input: Vec<u8> = (0..1 << 20).map(|i: u32| i.to_le_bytes()[0]).collect();
    let ran = delegate::run(
        sh("tee /dev/stderr"),
        input.clone(),
        Duration::from_secs(10),
        Instant::now,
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
        Instant::now,
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, exit(1));
}

const LIMIT: Duration = Duration::from_secs(1);

#[test]
fn the_limit_ends_the_run_unanswered() {
    let started = Instant::now();
    let ran = delegate::run(
        sh("echo started; sleep 30"),
        Vec::new(),
        LIMIT,
        Instant::now,
        whole,
    )
    .unwrap();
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
        Instant::now,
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
    let ran = delegate::run(
        sh("sleep 30 & echo $!; wait"),
        Vec::new(),
        LIMIT,
        Instant::now,
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, End::Unanswered(Abort::Timeout(Status::Signal(15))));
    assert!(probes_until_gone(&ran.stdout).is_some());
}

#[test]
fn what_the_delegate_leaves_running_dies_with_it() {
    let started = Instant::now();
    let ran = delegate::run(
        sh("sleep 30 & echo $!"),
        Vec::new(),
        Duration::from_secs(10),
        Instant::now,
        whole,
    )
    .unwrap();
    assert_eq!(ran.end, End::Answered);
    assert!(probes_until_gone(&ran.stdout).is_some());
    assert!(started.elapsed() < Duration::from_secs(2));
}
