#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::delegate::{self, Abort, End};
use std::num::NonZeroI32;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn world(name: &str, body: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let claude = dir.join("bin/claude");
    std::fs::write(&claude, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

fn machine(dir: &Path) -> Command {
    let mut machine =
        Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../machines/claude-vanilla"));
    machine
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", dir.join("bin").display()),
        )
        .env("HOME", dir.join("home"));
    machine
}

fn run(dir: &Path, context: &[u8], now: fn() -> Instant) -> delegate::Exit {
    delegate::run(
        machine(dir),
        context.to_vec(),
        Duration::from_secs(10),
        now,
        |_| Ok(()),
    )
    .unwrap()
}

#[test]
fn an_answer_is_the_results_text_and_the_trace_the_stream_then_claudes_stderr() {
    let dir = world(
        "claude-vanilla-answers",
        r#"printf '%s\n' "$@" > "$HOME/args"
while [ "$1" != --session-id ]; do shift; done
cat > "$HOME/read"
printf '{"type":"system","subtype":"init","session_id":"%s"}\n' "$2"
printf '{"type":"result","subtype":"success","is_error":false,"result":"the reasons\\naccepted\\n","session_id":"%s"}\n' "$2"
printf 'a warning' >&2"#,
    );
    let exit = run(&dir, b"statement 2\nhi\n", Instant::now);
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, b"the reasons\naccepted\n");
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
    assert!(read.starts_with("You are a machine in Praxis, judging one claim."));
    assert!(read.ends_with("and `not accepted` otherwise.\n\nstatement 2\nhi\n"));
}

#[test]
fn a_reply_whose_last_line_is_not_accepted_exits_one_with_the_reply() {
    let dir = world(
        "claude-vanilla-declines",
        r#"cat > /dev/null
printf '{"type":"result","subtype":"success","is_error":false,"result":"10 times 1,000 is 10,000\\nnot accepted"}\n'"#,
    );
    let exit = run(&dir, b"statement 2\nhi\n", Instant::now);
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(1).unwrap()))
    );
    assert_eq!(exit.stdout, b"10 times 1,000 is 10,000\nnot accepted");
}

#[test]
fn a_failing_claude_hands_on_its_results_text_its_stream_and_its_status() {
    let dir = world(
        "claude-vanilla-fails",
        r#"cat > /dev/null
printf '{"type":"result","subtype":"success","is_error":true,"result":"a session limit"}\n'
printf 'why it stopped' >&2
exit 1"#,
    );
    let exit = run(&dir, b"request 2\nhi\n", Instant::now);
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

#[test]
fn a_stream_that_ends_on_no_result_is_no_answer() {
    let dir = world(
        "claude-vanilla-no-result",
        r#"cat > /dev/null
printf '{"type":"system","subtype":"init"}\n'"#,
    );
    let exit = run(&dir, b"request 2\nhi\n", Instant::now);
    assert_eq!(
        exit.end,
        End::Unanswered(Abort::Exit(NonZeroI32::new(4).unwrap()))
    );
    assert_eq!(exit.stdout, b"");
}

#[test]
fn the_stream_reaches_the_trace_as_claude_writes_it() {
    let dir = world(
        &format!("claude-vanilla-live-{}", std::process::id()),
        r#"cat > /dev/null
printf '{"type":"system","subtype":"init"}\n'
i=0
while [ ! -e "$HOME/go" ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done
printf '{"type":"result","subtype":"success","is_error":false,"result":"accepted"}\n'"#,
    );
    let machine = machine(&dir);
    let (piece, pieces) = std::sync::mpsc::channel();
    let running = std::thread::spawn(move || {
        delegate::run(
            machine,
            b"request 2\nhi\n".to_vec(),
            Duration::from_secs(10),
            Instant::now,
            |bytes| piece.send(bytes.to_vec()).map_err(std::io::Error::other),
        )
    });
    let init = b"{\"type\":\"system\",\"subtype\":\"init\"}\n";
    let first = pieces
        .iter()
        .try_fold(Vec::new(), |seen: Vec<u8>, bytes| {
            let seen = [seen, bytes].concat();
            if seen.len() >= init.len() {
                Err(seen)
            } else {
                Ok(seen)
            }
        })
        .unwrap_err();
    assert_eq!(first, init);
    assert!(!running.is_finished());
    std::fs::write(dir.join("home/go"), b"").unwrap();
    let exit = running.join().unwrap().unwrap();
    assert_eq!(exit.end, End::Answered);
    assert_eq!(exit.stdout, b"accepted");
    std::fs::remove_dir_all(&dir).unwrap();
}
