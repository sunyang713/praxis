use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CONTEXT: &str = "statement 0\n\npremise 23\nThe fleet has 100 nodes\n\
                       premise 22\nEach node serves 1,000\nconclusion 19\nCapacity is 100,000\n";

fn model(name: &str, script: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-follows-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let claude = dir.join("claude");
    std::fs::write(&claude, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

fn follows(path: &Path, context: &str) -> (Option<i32>, String) {
    let mut machine = Command::new(env!("CARGO_BIN_EXE_follows"))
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
fn the_models_last_line_is_the_verdict() {
    let asked = model(
        "asked",
        "/bin/cat >\"$(/usr/bin/dirname \"$0\")/asked\"\necho accept",
    );
    let (code, trace) = follows(&asked, CONTEXT);
    assert_eq!((code, trace.as_str()), (Some(0), "accept\n"));
    let prompt = std::fs::read_to_string(asked.join("asked")).unwrap();
    assert!(
        prompt.ends_with(
            "\n\nPremise: The fleet has 100 nodes\nPremise: Each node serves 1,000\n\
             Conclusion: Capacity is 100,000\n"
        ),
        "{prompt}"
    );
    let rejects = model(
        "rejects",
        "echo 'The product is 100,000.'\necho\necho ' reject '",
    );
    assert_eq!(
        follows(&rejects, CONTEXT),
        (Some(1), "The product is 100,000.\n\n reject \n".to_owned()),
        "the model's words are the machine's trace"
    );
}

#[test]
fn any_other_reply_and_any_other_claim_give_no_verdict() {
    let unsure = model("unsure", "echo 'accept, I think'");
    assert_eq!(follows(&unsure, CONTEXT).0, Some(2));
    let failed = model("failed", "echo accept\nexit 1");
    assert_eq!(follows(&failed, CONTEXT).0, Some(2));
    let none = model("none", "exit 0");
    std::fs::remove_file(none.join("claude")).unwrap();
    let (code, trace) = follows(&none, CONTEXT);
    assert!(
        code == Some(2) && trace.starts_with("follows: "),
        "{code:?} {trace}"
    );
    let accepts = model("accepts", "echo accept");
    assert_eq!(
        follows(&accepts, "statement 9\n2 + 2 = 4\n"),
        (
            Some(2),
            "follows judges a claim with premises and a conclusion\n".to_owned()
        )
    );
    assert_eq!(
        follows(&accepts, "statement 0\n\npremise 1\na\npremise 1\nb\n").0,
        Some(2),
        "a NOT has no conclusion to follow"
    );
    assert_eq!(follows(&accepts, "premise 99\nshort\n").0, Some(2));
}
