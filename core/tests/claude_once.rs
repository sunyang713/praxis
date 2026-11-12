//! `praxis/machines/claude-once` against stand-in `claude`s on its PATH and
//! a HOME of its own: what it hands `claude`, and what it hands on, when
//! `claude` answers and when `claude` fails (P44).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::delegate::{self, Abort, End};
use std::num::NonZeroI32;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

// A folder of its own under cargo's scratch folder, holding `bin/claude`
// with `body`, and an empty HOME.
fn world(name: &str, body: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let claude = dir.join("bin/claude");
    std::fs::write(&claude, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

fn run(dir: &Path, context: &[u8]) -> delegate::Exit {
    let mut machine =
        Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../machines/claude-once"));
    machine
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", dir.join("bin").display()),
        )
        .env("HOME", dir.join("home"));
    delegate::run(machine, context.to_vec(), Duration::from_secs(10), |_| {
        Ok(())
    })
    .unwrap()
}

// The stand-in keeps what it read, writes a transcript under the session id
// it was given, and answers.
#[test]
fn an_answer_is_claudes_reply_and_the_trace_its_transcript_then_its_stderr() {
    let dir = world(
        "claude-once-answers",
        r#"while [ "$1" != --session-id ]; do shift; done
mkdir -p "$HOME/.claude/projects/-a-project"
printf '{"sessionId":"%s"}\n' "$2" > "$HOME/.claude/projects/-a-project/$2.jsonl"
cat > "$HOME/read"
printf 'the answer'
printf 'a warning' >&2"#,
    );
    let exit = run(&dir, b"request 2\nhi\n");
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, b"the answer");
    let trace = String::from_utf8(exit.stderr).unwrap();
    assert!(trace.starts_with("{\"sessionId\":\""), "{trace}");
    assert!(trace.ends_with("\"}\na warning"), "{trace}");
    let read = std::fs::read_to_string(dir.join("home/read")).unwrap();
    assert!(read.starts_with("You are a machine in Praxis, proving one claim."));
    assert!(read.ends_with("Reply with the proof alone.\n\nrequest 2\nhi\n"));
}

// A `claude` that refuses, as at a usage limit: its stdout is the answer it
// gave, its stderr the trace, its status the machine's, and no transcript.
#[test]
fn a_failing_claude_hands_on_its_output_its_stderr_and_its_status() {
    let dir = world(
        "claude-once-fails",
        "cat > /dev/null\nprintf 'a session limit'\nprintf 'why it stopped' >&2\nexit 1",
    );
    let exit = run(&dir, b"request 2\nhi\n");
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()))
    );
    assert_eq!(exit.stdout, b"a session limit");
    assert_eq!(exit.stderr, b"why it stopped");
}
