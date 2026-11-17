#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn view(input: &[u8]) -> (Vec<u8>, bool) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_praxis-view"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    (output.stdout, output.status.success())
}

#[test]
fn every_other_byte_passes_through_unchanged() {
    let input: &[u8] =
        b"[claude-code:unrecognized_model] a warning\n\xff\xfe not text\n{\"type\":\"stream_event\"}\n[1,2]\nno newline at the end";
    assert_eq!(view(input), (input.to_vec(), true));
}

#[test]
fn the_stream_renders_as_claude_codes_marks() {
    let input = concat!(
        r#"{"type":"system","subtype":"init","cwd":"/a/project","session_id":"9ad8494c","model":"opus"}"#,
        "\n",
        r#"{"type":"assistant","message":{"content":[{"type":"text","text":"There's an issue\nwith the model."}]}}"#,
        "\n",
        r#"{"type":"result","subtype":"success","is_error":true,"num_turns":1,"total_cost_usd":0,"duration_ms":348,"result":"There's an issue"}"#,
        "\n",
    );
    assert_eq!(
        String::from_utf8(view(input.as_bytes()).0).unwrap(),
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
    let input = concat!(
        r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"description":"List","command":"ls"}}]}}"#,
        "\n",
        r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"a\nb"}]}}"#,
        "\n",
        r#"{"type":"user","message":{"content":[{"type":"tool_result","is_error":true,"content":[{"type":"text","text":"no such file"}]}]}}"#,
        "\n",
    );
    assert_eq!(
        String::from_utf8(view(input.as_bytes()).0).unwrap(),
        concat!(
            "⏺ \x1b[1mBash\x1b[0m(ls)\x1b[0m\n",
            "  ⎿  a\x1b[0m\n",
            "     b\x1b[0m\n",
            "\x1b[31m  ⎿  no such file\x1b[0m\n",
        )
    );
}

#[test]
fn each_line_is_written_as_it_is_read() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_praxis-view"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    stdin.write_all(b"first\n").unwrap();
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    assert_eq!(line, "first\n");
    drop(stdin);
    assert!(child.wait().unwrap().success());
}
