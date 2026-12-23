use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const ENTAILS: &str = "entails";

const ORACLE: &str = "oracle";

const GIT_ENTAILS: &str = "git-entails";

const GIVES: &str = "premise 23\nThe fleet has 100 nodes\
                     premise 22\nEach node serves 1,000conclusion 19\nCapacity is 100,000";

fn built(machine: &str) -> PathBuf {
    std::fs::canonicalize(Path::new("../target/release").join(machine)).expect("the built machine")
}

fn scratch(name: &str) -> PathBuf {
    std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join(name)
}

fn model(name: &str, reply: &str) -> PathBuf {
    let dir = scratch(&format!("praxis-prove-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let claude = dir.join("claude");
    std::fs::write(
        &claude,
        format!(
            "#!/bin/sh\ndir=\"$(dirname \"$0\")\"\n\
             for arg in \"$@\"; do echo \"$arg\"; done >\"$dir/args\"\n\
             cat >\"$dir/asked\"\npwd >\"$dir/cwd\"\n\
             [ -f work.rs ] && cat work.rs >\"$dir/seen\"\n{reply}\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

fn searched(fake: &Path, path: &std::ffi::OsStr) -> std::ffi::OsString {
    std::env::join_paths(std::iter::once(fake.to_path_buf()).chain(std::env::split_paths(path)))
        .unwrap()
}

enum Answer {
    Proved,
    NotProved,
}

fn replied(answer: Answer) -> String {
    format!(
        "echo '{{\"is_error\":false,\"duration_ms\":1300,\"num_turns\":2,\"structured_output\":\
         {{\"reasons\":\"3 and 4 share no factor\",\"proved\":{}}}}}'",
        match answer {
            Answer::Proved => "true",
            Answer::NotProved => "false",
        }
    )
}

fn within(found: &str, sought: &str) -> usize {
    let (found, sought) = (Vec::from(found.to_owned()), Vec::from(sought.to_owned()));
    found
        .windows(sought.len())
        .filter(|window| *window == sought.as_slice())
        .count()
}

fn run(machine: &str, path: impl AsRef<std::ffi::OsStr>, context: &str) -> (Option<i32>, String) {
    let mut ran = Command::new(built(machine))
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
fn entails_asks_the_model_with_no_tools_and_reads_whether_it_proved_from_the_replys_schema() {
    let path = std::env::var_os("PATH").unwrap();
    let proving = model("proving", &replied(Answer::Proved));
    assert_eq!(
        run(ENTAILS, searched(&proving, &path), GIVES),
        (
            Some(0),
            "3 and 4 share no factor\nproved\nclaude-haiku-5-5 at low effort: 1300 ms, turns 2\n"
                .to_owned()
        ),
        "the model's reasons are the machine's trace"
    );
    let asked = std::fs::read_to_string(proving.join("asked")).unwrap();
    assert!(
        asked.contains("premises give its conclusion")
            && asked.ends_with(
                "\n\nPremise: The fleet has 100 nodes\nPremise: Each node serves 1,000\n\
                 Conclusion: Capacity is 100,000\n"
            ),
        "{asked}"
    );
    let args = std::fs::read_to_string(proving.join("args")).unwrap();
    let (named, schema) = args.rsplit_once("--json-schema\n").unwrap();
    assert_eq!(
        named,
        "-p\n--model\nclaude-haiku-5-5\n--effort\nlow\n--system-prompt\n\n--tools\n\n\
         --restricted\n--safe-mode\n--setting-sources\n\n--strict-mcp-config\n--no-session-persistence\n\
         --output-format\njson\n"
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(schema).unwrap()["properties"]["proved"],
        serde_json::json!({"type": "boolean"})
    );
    let unproving = model("unproving", &replied(Answer::NotProved));
    assert_eq!(run(ENTAILS, searched(&unproving, &path), GIVES).0, Some(1));
}

#[test]
fn entails_asks_of_a_not_whether_its_premises_can_all_be_true() {
    let path = std::env::var_os("PATH").unwrap();
    let unproving = model("not", &replied(Answer::NotProved));
    assert_eq!(
        run(
            ENTAILS,
            searched(&unproving, &path),
            "premise 6\nx is 2premise 6\nx is 3"
        )
        .0,
        Some(1)
    );
    let asked = std::fs::read_to_string(unproving.join("asked")).unwrap();
    assert!(
        asked.contains("not all true together")
            && asked.ends_with("\n\nPremise: x is 2\nPremise: x is 3\n"),
        "{asked}"
    );
}

#[test]
fn entails_does_not_prove_a_claim_with_no_premises_and_asks_no_model() {
    let path = std::env::var_os("PATH").unwrap();
    let proving = model("unasked", &replied(Answer::Proved));
    assert_eq!(
        run(ENTAILS, searched(&proving, &path), "statement 9\n2 + 2 = 4"),
        (Some(1), "entails proves a claim with premises\n".to_owned())
    );
    assert!(!proving.join("asked").exists());
    assert_eq!(
        run(ENTAILS, searched(&proving, &path), "premise 99\nshort\n").0,
        Some(1),
        "a context off the grammar is no claim"
    );
}

#[test]
fn a_run_whose_model_gives_no_answer_does_not_prove_the_claim() {
    let path = std::env::var_os("PATH").unwrap();
    [
        ("exited", format!("{}\nexit 1", replied(Answer::Proved))),
        (
            "erred",
            "echo '{\"is_error\":true,\"duration_ms\":28,\"num_turns\":1,\"structured_output\":\
             {\"reasons\":\"r\",\"proved\":false}}'"
                .to_owned(),
        ),
        ("prose", "echo 'API Error: 529 overloaded'".to_owned()),
    ]
    .iter()
    .for_each(|(name, reply)| {
        let (code, trace) = run(ENTAILS, searched(&model(name, reply), &path), GIVES);
        assert!(
            code == Some(1) && within(&trace, "no answer: claude") > 0,
            "{name}: {code:?} {trace}"
        );
    });
    let none = model("none", "exit 0");
    std::fs::remove_file(none.join("claude")).unwrap();
    let (code, trace) = run(ENTAILS, &none, GIVES);
    assert!(
        code == Some(1) && Vec::from(trace.clone()).starts_with(b"entails: "),
        "a PATH whose one folder contains no claude: {code:?} {trace}"
    );
}

#[test]
fn oracle_asks_the_model_with_no_tools_of_a_claim_with_a_statement() {
    let path = std::env::var_os("PATH").unwrap();
    let proving = model("oracle", &replied(Answer::Proved));
    assert_eq!(
        run(ORACLE, searched(&proving, &path), "statement 9\n2 + 2 = 4").0,
        Some(0)
    );
    let asked = std::fs::read_to_string(proving.join("asked")).unwrap();
    assert!(
        asked.contains("what the claim states is so") && asked.ends_with("\n\nClaim: 2 + 2 = 4\n"),
        "{asked}"
    );
    assert!(
        std::fs::read_to_string(proving.join("args"))
            .unwrap()
            .contains("\n--tools\n\n--restricted\n--safe-mode\n")
    );
    assert_eq!(run(ORACLE, searched(&proving, &path), GIVES).0, Some(0));
    assert_eq!(
        run(ORACLE, searched(&proving, &path), "conclusion 1\nc"),
        (
            Some(1),
            "oracle proves a statement, premises with a conclusion, or a NOT\n".to_owned()
        )
    );
}

const SOLVER: &str = "solver";

fn translated(declarations: &str, assertions: &[&str]) -> String {
    format!(
        "echo '{}'",
        serde_json::json!({
            "is_error": false,
            "duration_ms": 900,
            "num_turns": 2,
            "structured_output": {"declarations": declarations, "assertions": assertions},
        })
    )
}

fn unrun(dir: &Path) -> PathBuf {
    let z3 = dir.join("z3");
    std::fs::write(&z3, "#!/bin/sh\n/usr/bin/touch \"$0.ran\"\n").unwrap();
    std::fs::set_permissions(&z3, std::fs::Permissions::from_mode(0o700)).unwrap();
    dir.join("z3.ran")
}

#[test]
fn solver_asks_for_a_translation_and_proves_a_not_whose_assertions_the_solver_cannot_satisfy() {
    let path = std::env::var_os("PATH").unwrap();
    let dir = model(
        "solver-not",
        &translated("(declare-const x Int)", &["(= x 2)", "(= x 3)"]),
    );
    let ran = unrun(&dir);
    let (code, trace) = run(
        SOLVER,
        searched(&dir, &path),
        "premise 6\nx is 2premise 6\nx is 3",
    );
    assert!(
        code == Some(0)
            && trace.starts_with("proved\ncannot all be true together:\n")
            && trace.contains("\npremise 1: x is 2\n")
            && trace.contains("\npremise 2: x is 3\n")
            && trace.contains("\nclaude-haiku-5-5 at low effort: 900 ms, turns 2\n")
            && trace.contains(
                "(declare-const x Int)\n(assert (! (= x 2) :named s1))\n\
                 (assert (! (= x 3) :named s2))\n(check-sat)\n"
            ),
        "{code:?} {trace}"
    );
    assert!(!ran.exists(), "solver ran the z3 that PATH names");
    let asked = std::fs::read_to_string(dir.join("asked")).unwrap();
    assert!(asked.ends_with("\n\n1. x is 2\n2. x is 3\n"), "{asked}");
}

#[test]
fn solver_denies_the_conclusion_and_does_not_prove_a_claim_the_solver_can_satisfy() {
    let path = std::env::var_os("PATH").unwrap();
    let dir = model(
        "solver-gives",
        &translated("(declare-const y Int)", &["(> y 1)", "(< y 9)", "(= y 4)"]),
    );
    let ran = unrun(&dir);
    let (code, trace) = run(
        SOLVER,
        searched(&dir, &path),
        &[
            record("premise", "y is above 1"),
            record("premise", "y is below 9"),
            record("conclusion", "y is 4"),
        ]
        .concat(),
    );
    assert!(
        code == Some(1)
            && trace.starts_with("not proved\nclaude-haiku-5-5")
            && trace.contains("(assert (! (not (= y 4)) :named s3))\n"),
        "{code:?} {trace}"
    );
    assert!(!ran.exists(), "solver ran the z3 that PATH names");
}

#[test]
fn solver_does_not_prove_on_an_error_before_the_result_a_short_translation_or_no_premises() {
    let path = std::env::var_os("PATH").unwrap();
    let not = "premise 6\nx is 2premise 6\nx is 3";
    let erred = model(
        "solver-erred",
        &translated("(declare-const x Int)", &["(= x 2", "(= x 3)"]),
    );
    let (code, trace) = run(SOLVER, searched(&erred, &path), not);
    assert!(
        code == Some(1) && within(&trace, "(error ") > 0,
        "{code:?} {trace}"
    );
    let short = model("solver-short", &translated("", &["(= 1 2)"]));
    let (code, trace) = run(SOLVER, searched(&short, &path), not);
    assert!(
        code == Some(1)
            && within(&trace, "the translation gives 1 assertions for 2 statements") > 0
            && within(&trace, "z3 said") == 0,
        "z3 is not asked: {code:?} {trace}"
    );
    assert_eq!(
        run(SOLVER, searched(&short, &path), "statement 9\n2 + 2 = 4"),
        (Some(1), "solver proves a claim with premises\n".to_owned())
    );
}

fn record(head: &str, value: &str) -> String {
    format!("{head} {}\n{value}", value.len())
}

fn repository(name: &str) -> (PathBuf, [(String, String); 2]) {
    let dir = scratch(&format!("praxis-repository-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| -> String {
        let ran = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args([
                "-c",
                "user.name=praxis",
                "-c",
                "user.email=praxis@example.com",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(ran.status.success(), "git {args:?}: {ran:?}");
        String::from_utf8(ran.stdout).unwrap().trim().to_owned()
    };
    let committed = |text: &str| {
        std::fs::write(dir.join("work.rs"), text).unwrap();
        git(&["add", "work.rs"]);
        git(&["commit", "-q", "-m", text]);
        let commit = git(&["cat-file", "commit", "HEAD"]) + "\n";
        (
            git(&["rev-parse", "HEAD"]),
            format!("commit {}\0{commit}", commit.len()),
        )
    };
    git(&["init", "-q", "-b", "master"]);
    let first = committed("fn run() {}\n");
    let second = committed("fn run() { lease(); }\n");
    (dir, [first, second])
}

#[test]
fn git_entails_asks_the_model_of_the_code_at_the_premises_commit_in_a_folder_it_then_removes() {
    let path = std::env::var_os("PATH").unwrap();
    let (dir, [(first, commit), _]) = repository("premised");
    let proving = model("premised", &replied(Answer::Proved));
    let conclusion = format!(
        "In the repository at `{}`, run takes no lease",
        dir.display()
    );
    assert_eq!(
        run(
            GIT_ENTAILS,
            searched(&proving, &path),
            &[
                record("premise", &commit),
                record("conclusion", &conclusion),
            ]
            .concat()
        ),
        (
            Some(0),
            "3 and 4 share no factor\nproved\nclaude-haiku-5-5 at low effort: 1300 ms, turns 2\n"
                .to_owned()
        )
    );
    assert_eq!(
        std::fs::read_to_string(proving.join("seen")).unwrap(),
        "fn run() {}\n",
        "the model's folder contains the files of the premise's commit, not of master"
    );
    let folder = std::fs::read_to_string(proving.join("cwd")).unwrap();
    assert!(!Path::new(folder.trim()).exists(), "{folder}");
    let args = std::fs::read_to_string(proving.join("args")).unwrap();
    assert!(
        args.contains("\n--tools\nRead,Grep,Glob\n--restricted\n"),
        "{args}"
    );
    let asked = std::fs::read_to_string(proving.join("asked")).unwrap();
    assert!(
        asked.contains(&format!("files of commit {first}"))
            && asked.ends_with(&format!("\n\nConclusion: {conclusion}\n")),
        "{asked}"
    );
}

#[test]
fn git_entails_does_not_prove_a_claim_that_names_no_commit_or_no_folder_that_contains_it()
{
    let path = std::env::var_os("PATH").unwrap();
    let (dir, [(_, commit), _]) = repository("unfound");
    let unasked = model("unfound", &replied(Answer::Proved));
    let ran = |premise: &str, conclusion: &str| {
        run(
            GIT_ENTAILS,
            searched(&unasked, &path),
            &[record("premise", premise), record("conclusion", conclusion)].concat(),
        )
    };
    let named = format!("In the repository at `{}`, run is safe", dir.display());
    assert_eq!(
        ran("run takes a lease", &named).0,
        Some(1),
        "no premise is a commit"
    );
    assert_eq!(
        ran(&commit, "run is safe").0,
        Some(1),
        "no words name a folder"
    );
    let (code, trace) = ran(&commit, "In the repository at `/`, run is safe");
    assert!(
        code == Some(1) && Vec::from(trace.clone()).starts_with(b"no such commit in /: "),
        "a folder that contains no such commit: {code:?} {trace}"
    );
    assert_eq!(
        run(
            GIT_ENTAILS,
            searched(&unasked, &path),
            &record("statement", &commit)
        )
        .0,
        Some(1),
        "a commit alone is the commit machine's to prove"
    );
    assert!(!unasked.join("asked").exists());
}

const COMMIT: &str = "git-commit";

#[test]
fn git_commit_proves_a_commit_that_the_key_its_file_ends_with_signed() {
    let path = std::env::var_os("PATH").unwrap();
    let dir = scratch("praxis-commit");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let repository = dir.join("repository");
    std::fs::create_dir_all(&repository).unwrap();
    let keyed = |name: &str| -> (PathBuf, String) {
        let file = dir.join(name);
        let made = Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
            .arg(&file)
            .status()
            .unwrap();
        assert!(made.success(), "ssh-keygen: {made}");
        let public = std::fs::read_to_string(file.with_extension("pub")).unwrap();
        let id = ssh_key::PublicKey::from_openssh(&public)
            .unwrap()
            .fingerprint(ssh_key::HashAlg::Sha256)
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        (file, id)
    };
    let (factory, signed_by) = keyed("factory");
    let (_, other) = keyed("other");
    let git = |args: &[&str]| -> Vec<u8> {
        let ran = Command::new("git")
            .arg("-C")
            .arg(&repository)
            .args(["-c", "user.name=praxis"])
            .args(["-c", "user.email=praxis@example.com"])
            .args(["-c", "gpg.format=ssh", "-c"])
            .arg(format!("user.signingkey={}", factory.display()))
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(ran.status.success(), "git {args:?}: {ran:?}");
        ran.stdout
    };
    git(&["init", "-q", "-b", "master", "--object-format=sha256"]);
    std::fs::write(repository.join("work.rs"), "fn run() {}\n").unwrap();
    git(&["add", "work.rs"]);
    git(&["commit", "-q", "-S", "-m", "Run."]);
    let signed = String::from_utf8(git(&["cat-file", "commit", "HEAD"])).unwrap();
    git(&[
        "commit",
        "-q",
        "--allow-empty",
        "--no-gpg-sign",
        "-m",
        "Go.",
    ]);
    let unsigned = String::from_utf8(git(&["cat-file", "commit", "HEAD"])).unwrap();
    let context = |commit: &str| record("statement", &format!("commit {}\0{commit}", commit.len()));
    let machine = |name: &str, key: &str| -> String {
        let file = dir.join(name);
        std::fs::write(
            &file,
            [
                std::fs::read(built(COMMIT)).unwrap(),
                key.as_bytes().to_vec(),
            ]
            .concat(),
        )
        .unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        file.to_str().unwrap().to_owned()
    };
    let factorys = machine("factorys", &signed_by);
    assert_eq!(
        run(&factorys, &path, &context(&signed)),
        (Some(0), format!("the key {signed_by} signed the commit\n"))
    );
    assert_eq!(
        run(&machine("others", &other), &path, &context(&signed)),
        (
            Some(1),
            format!(
                "the key {other} did not sign the commit; the keys whose SSH signatures on it \
                 are valid: {signed_by}\n"
            )
        ),
        "another key's machine does not prove the commit"
    );
    assert_eq!(
        run(&factorys, &path, &context(&unsigned)).0,
        Some(1),
        "a commit with no signature is not proved"
    );
    assert_eq!(
        run(&factorys, &path, &context(&signed.replace("Run.", "Ran."))).0,
        Some(1),
        "a signature over other bytes does not hold"
    );
    assert_eq!(
        run(&factorys, &path, &record("statement", "2 + 2 = 4")).0,
        Some(1),
        "a statement that is no commit is not proved"
    );
    assert_eq!(
        run(COMMIT, &path, &context(&signed)),
        (
            Some(1),
            "git-commit carries no key: its file ends with no key's id, 64 hex digits\n".to_owned()
        ),
        "the file as built carries no key"
    );
}
