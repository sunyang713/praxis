//! `praxis/machines/claude-once` against stand-in `claude`s on its PATH and
//! a HOME of its own: what it hands `claude`, and what it hands on, when
//! `claude` answers and when `claude` fails (P44). The stand-ins write
//! stream-json as `claude` 2.1.311 did for a run on an unknown model: a
//! `system` `init` line first, a `result` line last (PD54, P47).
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

// `claude-once`, with the world's `bin` first on its PATH and its HOME.
fn machine(dir: &Path) -> Command {
    let mut machine =
        Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../machines/claude-once"));
    machine
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", dir.join("bin").display()),
        )
        .env("HOME", dir.join("home"));
    machine
}

fn run(dir: &Path, context: &[u8]) -> delegate::Exit {
    delegate::run(
        machine(dir),
        context.to_vec(),
        Duration::from_secs(10),
        |_| Ok(()),
    )
    .unwrap()
}

// The stand-in keeps its arguments and what it read, and answers under the
// session id it was given: the trace is the stream, then its stderr; the
// answer is the `result` line's text, its bytes as they are.
#[test]
fn an_answer_is_the_results_text_and_the_trace_the_stream_then_claudes_stderr() {
    let dir = world(
        "claude-once-answers",
        r#"printf '%s\n' "$@" > "$HOME/args"
while [ "$1" != --session-id ]; do shift; done
cat > "$HOME/read"
printf '{"type":"system","subtype":"init","session_id":"%s"}\n' "$2"
printf '{"type":"result","subtype":"success","is_error":false,"result":"the answer\\n","session_id":"%s"}\n' "$2"
printf 'a warning' >&2"#,
    );
    let exit = run(&dir, b"request 2\nhi\n");
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, b"the answer\n");
    let trace = String::from_utf8(exit.stderr).unwrap();
    let lines: Vec<&str> = trace.lines().collect();
    assert!(
        matches!(
            lines.as_slice(),
            [init, result, "a warning"]
                if init.starts_with(r#"{"type":"system","subtype":"init","session_id":""#)
                    && result.starts_with(r#"{"type":"result","subtype":"success""#)
        ),
        "{trace}"
    );
    let args = std::fs::read_to_string(dir.join("home/args")).unwrap();
    assert!(
        args.starts_with("-p\n--session-id\n")
            && args.ends_with("\n--output-format\nstream-json\n--verbose\n"),
        "{args}"
    );
    let read = std::fs::read_to_string(dir.join("home/read")).unwrap();
    assert!(read.starts_with("You are a machine in Praxis, proving one claim."));
    assert!(read.ends_with("Reply with the proof alone.\n\nrequest 2\nhi\n"));
}

// A `claude` that fails inside the run, as on an unknown model or at a
// usage limit, still ends its stream on a `result`, `is_error` set: its text
// is the answer, the stream and its stderr the trace, its status the
// machine's.
#[test]
fn a_failing_claude_hands_on_its_results_text_its_stream_and_its_status() {
    let dir = world(
        "claude-once-fails",
        r#"cat > /dev/null
printf '{"type":"result","subtype":"success","is_error":true,"result":"a session limit"}\n'
printf 'why it stopped' >&2
exit 1"#,
    );
    let exit = run(&dir, b"request 2\nhi\n");
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()))
    );
    assert_eq!(exit.stdout, b"a session limit");
    assert_eq!(
        exit.stderr,
        b"{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":true,\"result\":\"a session limit\"}\nwhy it stopped"
    );
}

// A `claude` that exits 0 with no `result` last has given no answer: the
// machine exits with `jq -e`'s 4, "no valid result was ever produced".
#[test]
fn a_stream_that_ends_on_no_result_is_no_answer() {
    let dir = world(
        "claude-once-no-result",
        r#"cat > /dev/null
printf '{"type":"system","subtype":"init"}\n'"#,
    );
    let exit = run(&dir, b"request 2\nhi\n");
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(4).unwrap()))
    );
    assert_eq!(exit.stdout, b"");
}

// The events reach the trace as `claude` writes them (PD54): the `init` line
// is there while `claude`, waiting on a file the test makes, has not yet
// written its `result`. The wait gives up after 10 s, the run's limit.
#[test]
fn the_stream_reaches_the_trace_as_claude_writes_it() {
    // A folder of this process's own: a concurrent run of the same test
    // would make and take away the same `go`.
    let dir = world(
        &format!("claude-once-live-{}", std::process::id()),
        r#"cat > /dev/null
printf '{"type":"system","subtype":"init"}\n'
i=0
while [ ! -e "$HOME/go" ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done
printf '{"type":"result","subtype":"success","is_error":false,"result":"done"}\n'"#,
    );
    let machine = machine(&dir);
    let (piece, pieces) = std::sync::mpsc::channel();
    let running = std::thread::spawn(move || {
        delegate::run(
            machine,
            b"request 2\nhi\n".to_vec(),
            Duration::from_secs(10),
            |bytes| piece.send(bytes.to_vec()).map_err(std::io::Error::other),
        )
    });
    let init = b"{\"type\":\"system\",\"subtype\":\"init\"}\n";
    let first = pieces
        .iter()
        .scan(Vec::new(), |seen, bytes| {
            seen.extend(bytes);
            Some(seen.clone())
        })
        .find(|seen| seen.len() >= init.len())
        .unwrap();
    assert_eq!(first, init);
    assert!(!running.is_finished());
    std::fs::write(dir.join("home/go"), b"").unwrap();
    let exit = running.join().unwrap().unwrap();
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, b"done");
    std::fs::remove_dir_all(&dir).unwrap();
}
