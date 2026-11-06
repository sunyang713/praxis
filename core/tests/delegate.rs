//! The delegate subprocess of complete-spec `:159-169` and `:232-241`: input
//! on stdin (PD12), exit codes to events, the timeout, the grace before
//! SIGKILL, and the group.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::delegate::{self, Abort, Event};
use std::process::Command;
use std::time::{Duration, Instant};

fn sh(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]);
    command
}

fn event(script: &str) -> Event {
    delegate::run(sh(script), Vec::new(), Duration::from_secs(10))
        .unwrap()
        .event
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

#[test]
fn exit_codes_map_to_events() {
    assert_eq!(event("exit 0"), Event::Done);
    assert_eq!(event("exit 1"), Event::Fail);
    assert_eq!(event("exit 3"), Event::Error(Abort::Exit(3)));
    assert!(matches!(
        event("kill -9 $$"),
        Event::Error(Abort::Signaled(_))
    ));
}

#[test]
fn stdout_is_the_output() {
    let exit = delegate::run(
        sh("printf 'the material'"),
        Vec::new(),
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(exit.stdout, b"the material");
}

#[test]
fn the_input_arrives_on_stdin_and_ends() {
    let exit = delegate::run(
        sh("cat; echo end"),
        b"the context\n".to_vec(),
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(exit.event, Event::Done);
    assert_eq!(exit.stdout, b"the context\nend\n");
}

// Larger than a pipe buffer in both directions: neither pipe stalls the run.
#[test]
fn a_large_input_passes_through_whole() {
    let input: Vec<u8> = (0..1 << 20).map(|i: u32| i.to_le_bytes()[0]).collect();
    let exit = delegate::run(sh("cat"), input.clone(), Duration::from_secs(10)).unwrap();
    assert_eq!(exit.event, Event::Done);
    assert_eq!(exit.stdout, input);
}

#[test]
fn a_delegate_may_exit_without_reading_its_input() {
    let exit = delegate::run(sh("exit 1"), vec![0; 1 << 20], Duration::from_secs(10)).unwrap();
    assert_eq!(exit.event, Event::Fail);
}

// A limit long enough for `sh` to start and run its first line while the
// other tests spawn theirs; 200 ms was not (the SIGTERM came first).
const LIMIT: Duration = Duration::from_secs(1);

#[test]
fn the_limit_ends_the_run_as_an_error() {
    let started = Instant::now();
    let exit = delegate::run(sh("echo started; sleep 30"), Vec::new(), LIMIT).unwrap();
    assert_eq!(exit.event, Event::Error(Abort::Timeout));
    assert_eq!(exit.stdout, b"started\n");
    let took = started.elapsed();
    assert!(
        took < LIMIT + Duration::from_secs(2),
        "SIGTERM was enough: {took:?}"
    );
}

#[test]
fn a_delegate_that_ignores_sigterm_gets_sigkill_after_the_grace() {
    let started = Instant::now();
    let exit = delegate::run(
        sh("trap '' TERM; while :; do sleep 1; done"),
        Vec::new(),
        LIMIT,
    )
    .unwrap();
    assert_eq!(exit.event, Event::Error(Abort::Timeout));
    let took = started.elapsed();
    assert!(
        took >= LIMIT + Duration::from_secs(2) && took < LIMIT + Duration::from_secs(5),
        "{took:?}"
    );
}

#[test]
fn the_timeout_reaches_the_whole_group() {
    let exit = delegate::run(sh("sleep 30 & echo $!; wait"), Vec::new(), LIMIT).unwrap();
    assert_eq!(exit.event, Event::Error(Abort::Timeout));
    assert!(gone(&exit.stdout));
}

#[test]
fn what_the_delegate_leaves_running_dies_with_it() {
    let started = Instant::now();
    let exit = delegate::run(
        sh("sleep 30 & echo $!"),
        Vec::new(),
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(exit.event, Event::Done);
    assert!(gone(&exit.stdout));
    assert!(started.elapsed() < Duration::from_secs(2));
}
