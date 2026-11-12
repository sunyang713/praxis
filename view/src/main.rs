//! The view (PD57): a trace on stdin, text on stdout. It renders the lines
//! of the one format it knows, Claude Code's events, which stream-json
//! writes one to a line (PD54) and a session transcript shares, and passes
//! every other byte through unchanged. Praxis knows no format (PD17): `w`
//! pipes a trace through `~/.praxis/view`, when present, into `less -R`.
//! Each line is written as it is read, so a trace being followed shows as
//! it arrives.
//!
//! The look is a candidate, judged on screen (P29): Claude Code's marks, `⏺`
//! before the assistant's text and each tool call and `⎿` before a tool's
//! result, and the terminal's own colors. `less -R` keeps a color within one
//! line only (`less` 668: "Color escape sequences are only supported when the
//! color is changed within one line, not across lines"), so every line opens
//! and closes its own.

use serde_json::Value;
use std::io::{self, BufRead, ErrorKind, Write};
use std::process::ExitCode;

const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

// A tool call shows the first of these its input holds as a string: what
// the tool acts on, as Claude Code's tools name it (`Bash`'s `command`;
// `Read`'s, `Edit`'s, and `Write`'s `file_path`; `Agent`'s `description`;
// `Skill`'s `skill`; `WebSearch`'s and `ToolSearch`'s `query`; `WebFetch`'s
// `url`; `Glob`'s and `Grep`'s `pattern`). Any other input shows whole.
const ACTS_ON: [&str; 7] = [
    "command",
    "file_path",
    "description",
    "skill",
    "query",
    "url",
    "pattern",
];

// One line in `color`, closed on the same line.
fn paint(color: &str, text: &str) -> String {
    format!("{color}{text}{RESET}\n")
}

// `text` under `mark`: the mark before its first line, its width in spaces
// before the rest, each line in `color`.
fn marked(mark: &str, color: &str, text: &str) -> String {
    let indent = " ".repeat(mark.chars().count());
    text.split('\n')
        .enumerate()
        .map(|(at, line)| {
            paint(
                color,
                &format!("{}{line}", if at == 0 { mark } else { &indent }),
            )
        })
        .collect()
}

fn main() -> ExitCode {
    let mut stdin = io::stdin().lock();
    let mut out = io::stdout().lock();
    let viewed = std::iter::from_fn(|| {
        let mut line = Vec::new();
        stdin
            .read_until(b'\n', &mut line)
            .map(|read| (read > 0).then_some(line))
            .transpose()
    })
    .try_for_each(|line| {
        line.and_then(|line| {
            // A line that is no JSON object of a type the view knows is
            // another format's: its bytes pass as they came. The parse's
            // error says only that, so `ok()` loses nothing.
            let entry = serde_json::from_slice::<Value>(&line).ok();
            let field = |at: &str| {
                entry
                    .as_ref()
                    .and_then(|entry| entry.get(at))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            };
            let content = entry
                .as_ref()
                .and_then(|entry| entry.get("message"))
                .and_then(|message| message.get("content"));
            let blocks = content.and_then(Value::as_array);
            let rendered: Option<String> = match field("type").as_deref() {
                Some("system") => Some(paint(
                    DIM,
                    &["subtype", "session_id", "model", "cwd"]
                        .into_iter()
                        .filter_map(field)
                        .fold("system".to_owned(), |line, part| format!("{line} · {part}")),
                )),
                Some("assistant") => blocks.map(|blocks| {
                    blocks
                        .iter()
                        .map(|block| {
                            let said = |at: &str| block.get(at).and_then(Value::as_str);
                            match said("type") {
                                Some("text") => marked("⏺ ", "", said("text").unwrap_or("")),
                                Some("thinking") => {
                                    marked("✻ ", DIM, said("thinking").unwrap_or(""))
                                }
                                Some("tool_use") => {
                                    let input = block.get("input");
                                    marked(
                                        "⏺ ",
                                        "",
                                        &format!(
                                            "{BOLD}{}{RESET}({})",
                                            said("name").unwrap_or("?"),
                                            ACTS_ON
                                                .iter()
                                                .find_map(|at| {
                                                    input
                                                        .and_then(|input| input.get(*at))
                                                        .and_then(Value::as_str)
                                                        .map(str::to_owned)
                                                })
                                                .unwrap_or_else(|| {
                                                    input.map_or_else(String::new, Value::to_string)
                                                })
                                        ),
                                    )
                                }
                                _ => paint(DIM, &block.to_string()),
                            }
                        })
                        .collect()
                }),
                Some("user") => match content {
                    Some(Value::String(prompt)) => Some(marked("> ", "", prompt)),
                    _ => blocks.map(|blocks| {
                        blocks
                            .iter()
                            .map(|block| match block.get("type").and_then(Value::as_str) {
                                Some("tool_result") => marked(
                                    "  ⎿  ",
                                    if block.get("is_error").and_then(Value::as_bool) == Some(true)
                                    {
                                        RED
                                    } else {
                                        ""
                                    },
                                    &match block.get("content") {
                                        Some(Value::String(text)) => text.clone(),
                                        Some(Value::Array(parts)) => parts
                                            .iter()
                                            .map(|part| {
                                                part.get("text")
                                                    .and_then(Value::as_str)
                                                    .map_or_else(|| part.to_string(), str::to_owned)
                                            })
                                            .collect::<Vec<_>>()
                                            .join("\n"),
                                        other => other.map_or_else(String::new, Value::to_string),
                                    },
                                ),
                                Some("text") => marked(
                                    "> ",
                                    "",
                                    block.get("text").and_then(Value::as_str).unwrap_or(""),
                                ),
                                _ => paint(DIM, &block.to_string()),
                            })
                            .collect()
                    }),
                },
                Some("result") => entry.as_ref().map(|entry| {
                    let number = |at: &str| entry.get(at).and_then(Value::as_f64);
                    let failed = entry.get("is_error").and_then(Value::as_bool) == Some(true);
                    paint(
                        if failed { RED } else { DIM },
                        &[
                            field("subtype"),
                            failed.then(|| "error".to_owned()),
                            number("num_turns").map(|turns| format!("turns {turns}")),
                            number("total_cost_usd").map(|cost| format!("${cost:.4}")),
                            number("duration_ms").map(|ms| format!("{:.1} s", ms / 1000.0)),
                        ]
                        .into_iter()
                        .flatten()
                        .fold("──".to_owned(), |line, part| format!("{line} {part}")),
                    )
                }),
                _ => None,
            };
            out.write_all(&rendered.map_or(line, String::into_bytes))
        })
    });
    // A reader that left, a pager that quit, ends the view as the end of its
    // input does.
    let (code, said) = match viewed {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => (ExitCode::SUCCESS, String::new()),
        Err(e) => (ExitCode::FAILURE, format!("praxis-view: {e}\n")),
        Ok(()) => (ExitCode::SUCCESS, String::new()),
    };
    io::stderr()
        .write_all(said.as_bytes())
        .map_or(ExitCode::FAILURE, |()| code)
}
