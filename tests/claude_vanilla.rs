use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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
        Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("machines/claude-vanilla"));
    machine
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", dir.join("bin").display()),
        )
        .env("HOME", dir.join("home"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    machine
}

fn run(dir: &Path, context: &[u8]) -> Output {
    let mut child = machine(dir).spawn().unwrap();
    child.stdin.take().unwrap().write_all(context).unwrap();
    child.wait_with_output().unwrap()
}

fn trace(name: &str, stream: &str) -> String {
    let body = format!("cat > /dev/null\ncat <<'STREAM'\n{stream}STREAM");
    String::from_utf8(run(&world(name, &body), b"statement 2\nhi\n").stderr).unwrap()
}

#[test]
fn an_answer_is_the_results_text_and_the_trace_the_stream_rendered_then_claudes_stderr() {
    let dir = world(
        "claude-vanilla-answers",
        r#"printf '%s\n' "$@" > "$HOME/args"
while [ "$1" != --session-id ]; do shift; done
cat > "$HOME/read"
printf '{"type":"system","subtype":"init","session_id":"%s"}\n' "$2"
printf '{"type":"result","subtype":"success","is_error":false,"result":"the reasons\\naccepted\\n","session_id":"%s"}\n' "$2"
printf 'a warning' >&2"#,
    );
    let output = run(&dir, b"statement 2\nhi\n");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"the reasons\naccepted\n");
    let trace = String::from_utf8(output.stderr).unwrap();
    let lines: Vec<&str> = trace.lines().collect();
    assert!(
        matches!(
            lines.as_slice(),
            [init, "\x1b[2m── success\x1b[0m", "a warning"]
                if init.starts_with("\x1b[2msystem · init · ") && init.ends_with("\x1b[0m")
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
    assert!(
        read.starts_with("You are a machine in Praxis, judging one claim."),
        "{read}"
    );
    assert!(
        read.ends_with("and `not accepted` otherwise.\n\nstatement 2\nhi\n"),
        "{read}"
    );
}

#[test]
fn a_reply_whose_last_line_is_not_accepted_exits_one_with_the_reply() {
    let dir = world(
        "claude-vanilla-declines",
        r#"cat > /dev/null
printf '{"type":"result","subtype":"success","is_error":false,"result":"10 times 1,000 is 10,000\\nnot accepted"}\n'"#,
    );
    let output = run(&dir, b"statement 2\nhi\n");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"10 times 1,000 is 10,000\nnot accepted");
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
    let output = run(&dir, b"statement 2\nhi\n");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"a session limit");
    assert_eq!(
        output.stderr,
        "\x1b[31m── success error\x1b[0m\nwhy it stopped".as_bytes()
    );
}

#[test]
fn a_stream_that_ends_on_no_result_is_no_answer() {
    let dir = world(
        "claude-vanilla-no-result",
        r#"cat > /dev/null
printf '{"type":"system","subtype":"init"}\n'"#,
    );
    let output = run(&dir, b"statement 2\nhi\n");
    assert_eq!(output.status.code(), Some(4));
    assert_eq!(output.stdout, b"");
}

#[test]
fn the_stream_renders_as_claude_codes_marks() {
    assert_eq!(
        trace(
            "claude-vanilla-marks",
            concat!(
                r#"{"type":"system","subtype":"init","cwd":"/a/project","session_id":"9ad8494c","model":"opus"}"#,
                "\n",
                r#"{"type":"assistant","message":{"content":[{"type":"text","text":"There's an issue\nwith the model."}]}}"#,
                "\n",
                r#"{"type":"result","subtype":"success","is_error":true,"num_turns":1,"total_cost_usd":0,"duration_ms":348,"result":"There's an issue"}"#,
                "\n",
            )
        ),
        concat!(
            "\x1b[2msystem · init · 9ad8494c · opus · /a/project\x1b[0m\n",
            "⏺ There's an issue\x1b[0m\n",
            "  with the model.\x1b[0m\n",
            "\x1b[31m── success error turns 1 $0.0000 0.3 s\x1b[0m\n",
        )
    );
}

#[test]
fn a_tool_call_shows_what_it_acts_on_and_its_result_under_it() {
    assert_eq!(
        trace(
            "claude-vanilla-tools",
            concat!(
                r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"description":"List","command":"ls"}}]}}"#,
                "\n",
                r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"a\nb"}]}}"#,
                "\n",
                r#"{"type":"user","message":{"content":[{"type":"tool_result","is_error":true,"content":[{"type":"text","text":"no such file"}]}]}}"#,
                "\n",
                r#"{"type":"result","subtype":"success","num_turns":3,"total_cost_usd":0.12345,"duration_ms":12050}"#,
                "\n",
            )
        ),
        concat!(
            "⏺ \x1b[1mBash\x1b[0m(ls)\x1b[0m\n",
            "  ⎿  a\x1b[0m\n",
            "     b\x1b[0m\n",
            "\x1b[31m  ⎿  no such file\x1b[0m\n",
            "\x1b[2m── success turns 3 $0.1235 12.1 s\x1b[0m\n",
        )
    );
}

#[test]
fn a_line_that_is_no_event_passes_as_it_came() {
    let lines = "[claude-code:unrecognized_model] a warning\n{\"type\":\"stream_event\"}\n[1,2]\n";
    assert_eq!(
        trace(
            "claude-vanilla-passes",
            &format!("{lines}{{\"type\":\"result\",\"subtype\":\"success\"}}\n")
        ),
        format!("{lines}\x1b[2m── success\x1b[0m\n")
    );
}

#[test]
fn the_trace_arrives_as_claude_writes_it() {
    let dir = world(
        &format!("claude-vanilla-live-{}", std::process::id()),
        r#"cat > /dev/null
printf '{"type":"system","subtype":"init"}\n'
i=0
while [ ! -e "$HOME/go" ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done
printf '{"type":"result","subtype":"success","is_error":false,"result":"accepted"}\n'"#,
    );
    let mut child = machine(&dir).spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"statement 2\nhi\n")
        .unwrap();
    let mut trace = BufReader::new(child.stderr.take().unwrap());
    let mut first = String::new();
    trace.read_line(&mut first).unwrap();
    assert_eq!(first, "\x1b[2msystem · init\x1b[0m\n");
    assert_eq!(child.try_wait().unwrap(), None);
    std::fs::write(dir.join("home/go"), b"").unwrap();
    let mut rest = String::new();
    trace.read_to_string(&mut rest).unwrap();
    assert_eq!(rest, "\x1b[2m── success\x1b[0m\n");
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"accepted");
    std::fs::remove_dir_all(&dir).unwrap();
}
