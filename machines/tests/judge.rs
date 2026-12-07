use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const FOLLOWS: &str = env!("CARGO_BIN_EXE_follows");

const ORACLE: &str = env!("CARGO_BIN_EXE_oracle");

const GIVES: &str = "statement 0\n\npremise 23\nThe fleet has 100 nodes\n\
                     premise 22\nEach node serves 1,000\nconclusion 19\nCapacity is 100,000\n";

fn model(name: &str, reply: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-judge-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let claude = dir.join("claude");
    std::fs::write(
        &claude,
        format!(
            "#!/bin/sh\ndir=\"$(/usr/bin/dirname \"$0\")\"\n\
             for arg in \"$@\"; do echo \"$arg\"; done >\"$dir/args\"\n\
             /bin/cat >\"$dir/asked\"\n{reply}\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

fn replied(verdict: &str) -> String {
    format!(
        "echo '{{\"is_error\":false,\"structured_output\":\
         {{\"reasons\":\"3 and 4 share no factor\",\"verdict\":\"{verdict}\"}}}}'"
    )
}

fn run(machine: &str, path: &Path, context: &str) -> (Option<i32>, String) {
    let mut ran = Command::new(machine)
        .env("PATH", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    ran.stdin
        .take()
        .unwrap()
        .write_all(context.as_bytes())
        .unwrap();
    let ended = ran.wait_with_output().unwrap();
    (
        ended.status.code(),
        String::from_utf8(ended.stderr).unwrap(),
    )
}

#[test]
fn follows_asks_the_model_with_no_tools_and_reads_the_verdict_from_the_replys_schema() {
    let accepts = model("accepts", &replied("accept"));
    assert_eq!(
        run(FOLLOWS, &accepts, GIVES),
        (Some(0), "3 and 4 share no factor\naccept\n".to_owned()),
        "the model's reasons are the machine's trace"
    );
    let asked = std::fs::read_to_string(accepts.join("asked")).unwrap();
    assert!(
        asked.contains("premises give its conclusion")
            && asked.ends_with(
                "\n\nPremise: The fleet has 100 nodes\nPremise: Each node serves 1,000\n\
                 Conclusion: Capacity is 100,000\n"
            ),
        "{asked}"
    );
    let args = std::fs::read_to_string(accepts.join("args")).unwrap();
    let (named, schema) = args.rsplit_once("--json-schema\n").unwrap();
    assert_eq!(
        named,
        "-p\n--model\nclaude-opus-5-5\n--effort\nmax\n--system-prompt\n\n--tools\n\n\
         --safe-mode\n--setting-sources\n\n--strict-mcp-config\n--no-session-persistence\n\
         --output-format\njson\n"
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(schema).unwrap()["properties"]["verdict"],
        serde_json::json!({"enum": ["accept", "reject"]})
    );
    let rejects = model("rejects", &replied("reject"));
    assert_eq!(run(FOLLOWS, &rejects, GIVES).0, Some(1));
}

#[test]
fn follows_asks_of_a_not_whether_its_premises_can_all_hold() {
    let rejects = model("not", &replied("reject"));
    assert_eq!(
        run(
            FOLLOWS,
            &rejects,
            "statement 0\n\npremise 6\nx is 2\npremise 6\nx is 3\n"
        )
        .0,
        Some(1)
    );
    let asked = std::fs::read_to_string(rejects.join("asked")).unwrap();
    assert!(
        asked.contains("not all true together")
            && asked.ends_with("\n\nPremise: x is 2\nPremise: x is 3\n"),
        "{asked}"
    );
}

#[test]
fn follows_gives_no_verdict_on_a_claim_with_no_premises_and_asks_no_model() {
    let accepts = model("unasked", &replied("accept"));
    assert_eq!(
        run(FOLLOWS, &accepts, "statement 9\n2 + 2 = 4\n"),
        (Some(2), "follows judges a claim with premises\n".to_owned())
    );
    assert!(!accepts.join("asked").exists());
    assert_eq!(
        run(FOLLOWS, &accepts, "premise 99\nshort\n").0,
        Some(2),
        "a context off the grammar is no claim"
    );
}

#[test]
fn a_run_whose_model_gives_no_verdict_field_gives_no_verdict() {
    [
        ("exited", format!("{}\nexit 1", replied("accept"))),
        (
            "erred",
            "echo '{\"is_error\":true,\"structured_output\":\
             {\"reasons\":\"r\",\"verdict\":\"reject\"}}'"
                .to_owned(),
        ),
        ("prose", "echo 'API Error: 529 overloaded'".to_owned()),
    ]
    .iter()
    .for_each(|(name, reply)| {
        let (code, trace) = run(FOLLOWS, &model(name, reply), GIVES);
        assert!(
            code == Some(2) && trace.contains("no verdict: claude"),
            "{name}: {code:?} {trace}"
        );
    });
    let none = model("none", "exit 0");
    std::fs::remove_file(none.join("claude")).unwrap();
    let (code, trace) = run(FOLLOWS, &none, GIVES);
    assert!(
        code == Some(2) && trace.starts_with("follows: "),
        "{code:?} {trace}"
    );
}

#[test]
fn oracle_asks_the_model_with_no_tools_of_a_claim_with_a_statement() {
    let accepts = model("oracle", &replied("accept"));
    assert_eq!(run(ORACLE, &accepts, "statement 9\n2 + 2 = 4\n").0, Some(0));
    let asked = std::fs::read_to_string(accepts.join("asked")).unwrap();
    assert!(
        asked.contains("what the claim states is so") && asked.ends_with("\n\nClaim: 2 + 2 = 4\n"),
        "{asked}"
    );
    assert!(
        std::fs::read_to_string(accepts.join("args"))
            .unwrap()
            .contains("\n--tools\n\n--safe-mode\n")
    );
    assert_eq!(run(ORACLE, &accepts, GIVES).0, Some(0));
    assert_eq!(
        run(ORACLE, &accepts, "statement 0\n\nconclusion 1\nc\n"),
        (
            Some(2),
            "oracle judges a statement, premises with a conclusion, or a NOT\n".to_owned()
        )
    );
}
