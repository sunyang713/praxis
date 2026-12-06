use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn model(name: &str, script: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-oracle-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let claude = dir.join("claude");
    std::fs::write(&claude, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

fn oracle(path: &Path, context: &str) -> (Option<i32>, String) {
    let mut machine = Command::new(env!("CARGO_BIN_EXE_oracle"))
        .env("PATH", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    machine
        .stdin
        .take()
        .unwrap()
        .write_all(context.as_bytes())
        .unwrap();
    let ended = machine.wait_with_output().unwrap();
    (
        ended.status.code(),
        String::from_utf8(ended.stderr).unwrap(),
    )
}

#[test]
fn the_model_is_asked_each_shape_of_claim_with_read_only_tools_and_no_system_prompt() {
    let asked = model(
        "asked",
        "/bin/echo \"$@\" >\"$(/usr/bin/dirname \"$0\")/args\"\n\
         /bin/cat >\"$(/usr/bin/dirname \"$0\")/asked\"\necho accept",
    );
    let prompt = |context: &str| {
        assert_eq!(oracle(&asked, context), (Some(0), "accept\n".to_owned()));
        std::fs::read_to_string(asked.join("asked")).unwrap()
    };
    let stated = prompt("statement 9\n2 + 2 = 4\n");
    assert!(stated.ends_with("\n\nClaim: 2 + 2 = 4\n"), "{stated}");
    let gives = prompt("statement 0\n\npremise 1\na\npremise 1\nb\nconclusion 1\nc\n");
    assert!(
        gives.ends_with("\n\nPremise: a\nPremise: b\nConclusion: c\n"),
        "{gives}"
    );
    let not = prompt("statement 0\n\npremise 1\na\npremise 1\nb\n");
    assert!(
        not.contains("not all true together") && not.ends_with("\n\nPremise: a\nPremise: b\n"),
        "{not}"
    );
    assert_eq!(
        std::fs::read_to_string(asked.join("args")).unwrap(),
        "-p --model claude-opus-5-5 --effort low --system-prompt  --tools Read,Grep,Glob \
         --safe-mode --setting-sources  --strict-mcp-config --no-session-persistence\n"
    );
}

#[test]
fn the_models_last_line_is_the_verdict_and_any_other_reply_gives_none() {
    let rejects = model("rejects", "echo 'The file says 5.'\necho\necho ' reject '");
    assert_eq!(
        oracle(&rejects, "statement 9\n2 + 2 = 4\n"),
        (Some(1), "The file says 5.\n\n reject \n".to_owned()),
        "the model's words are the machine's trace"
    );
    let unsure = model("unsure", "echo 'accept, I think'");
    assert_eq!(oracle(&unsure, "statement 1\na\n").0, Some(2));
    let failed = model("failed", "echo accept\nexit 1");
    assert_eq!(oracle(&failed, "statement 1\na\n").0, Some(2));
    let none = model("none", "exit 0");
    std::fs::remove_file(none.join("claude")).unwrap();
    let (code, trace) = oracle(&none, "statement 1\na\n");
    assert!(
        code == Some(2) && trace.starts_with("oracle: "),
        "{code:?} {trace}"
    );
    let accepts = model("accepts", "echo accept");
    assert_eq!(
        oracle(&accepts, "premise 99\nshort\n"),
        (
            Some(2),
            "oracle judges a statement, premises with a conclusion, or a NOT\n".to_owned()
        )
    );
    assert_eq!(
        oracle(&accepts, "statement 0\n\nconclusion 1\nc\n").0,
        Some(2)
    );
}
