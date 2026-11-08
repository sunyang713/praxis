//! Bindings (PD13): a prompt runs as `claude -p` from its configured
//! directory with its text and the context on stdin, and never ends `fail`;
//! a check runs as-is and its exit code is the verdict.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::binding::{self, Binding, Claude};
use praxis_core::delegate::{Abort, Event};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

// An executable shell script named `name` under cargo's scratch folder.
fn script(name: &str, body: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn claude(program: PathBuf) -> Claude {
    Claude {
        program,
        dir: Path::new(env!("CARGO_TARGET_TMPDIR"))
            .canonicalize()
            .unwrap(),
    }
}

const LIMIT: Duration = Duration::from_secs(10);

// The stand-in claude prints its arguments, its cwd, then its stdin.
#[test]
fn a_prompt_is_claude_p_from_its_dir_with_text_then_context_on_stdin() {
    let claude = claude(script("echo-claude", r#"printf '%s|' "$#" "$@"; pwd; cat"#));
    let exit = binding::run(
        &Binding::Prompt(b"the prompt\n".to_vec()),
        &claude,
        b"the context\n".to_vec(),
        LIMIT,
    )
    .unwrap();
    assert_eq!(exit.event, Event::Done);
    assert_eq!(
        String::from_utf8(exit.stdout).unwrap(),
        format!("1|-p|{}\nthe prompt\nthe context\n", claude.dir.display())
    );
}

#[test]
fn a_prompt_never_fails() {
    let exit = binding::run(
        &Binding::Prompt(Vec::new()),
        &claude(script("failing-claude", "exit 1")),
        Vec::new(),
        LIMIT,
    )
    .unwrap();
    assert_eq!(exit.event, Event::Error(Abort::Exit(1)));
}

#[test]
fn a_checks_exit_code_is_the_verdict() {
    let unused = claude(PathBuf::from("/nonexistent"));
    let rejecting = binding::run(
        &Binding::Check(script(
            "rejecting-check",
            r#"printf '%s|' "$#"; cat; exit 1"#,
        )),
        &unused,
        b"the context".to_vec(),
        LIMIT,
    )
    .unwrap();
    assert_eq!(rejecting.event, Event::Fail);
    assert_eq!(rejecting.stdout, b"0|the context");
    let passing = binding::run(
        &Binding::Check(script("passing-check", "exit 0")),
        &unused,
        Vec::new(),
        LIMIT,
    )
    .unwrap();
    assert_eq!(passing.event, Event::Done);
}

// A prompt through a real claude, which lists the CLAUDE.md blocks it
// loaded. It calls the model, so it runs only by name, with the program and
// its directory from the environment. djs's P6 probe:
// `PRAXIS_CLAUDE=~/workspace/bin/claude PRAXIS_DIR=~/workspace
//  cargo test --release -p praxis-core --test binding -- --ignored --nocapture`.
#[test]
#[ignore = "calls the model"]
fn a_prompt_runs_through_a_real_claude() {
    let exit = binding::run(
        &Binding::Prompt(
            b"Answer from your context only; read no file and call no tool. \
              1. Quote verbatim the first line of your system prompt. \
              2. For each CLAUDE.md block and each file it imports, in the order they \
              appear in your context, print one line `<path> :: <first line, verbatim>`. \
              3. Print `Total: <count>`.\n"
                .to_vec(),
        ),
        &Claude {
            program: std::env::var_os("PRAXIS_CLAUDE")
                .expect("PRAXIS_CLAUDE names the claude program")
                .into(),
            dir: std::env::var_os("PRAXIS_DIR")
                .expect("PRAXIS_DIR names the directory claude starts in")
                .into(),
        },
        Vec::new(),
        Duration::from_secs(300),
    )
    .unwrap();
    println!("{}", String::from_utf8_lossy(&exit.stdout));
    assert_eq!(exit.event, Event::Done);
}
