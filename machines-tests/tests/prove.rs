use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const ENTAILS: &str = "entails";

const ORACLE: &str = "oracle";

const GIT: &str = "git";

const GIVES: &str = "statement 0\npremise 23\nThe fleet has 100 nodes\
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
            "#!/bin/sh\ndir=\"$(/usr/bin/dirname \"$0\")\"\n\
             for arg in \"$@\"; do echo \"$arg\"; done >\"$dir/args\"\n\
             /bin/cat >\"$dir/asked\"\n/bin/pwd >\"$dir/cwd\"\n\
             [ -f work.rs ] && /bin/cat work.rs >\"$dir/seen\"\n{reply}\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o700)).unwrap();
    dir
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
    let proving = model("proving", &replied(Answer::Proved));
    assert_eq!(
        run(ENTAILS, &proving, GIVES),
        (
            Some(0),
            "3 and 4 share no factor\nproved\nclaude-opus-5-5 at low effort: 1300 ms, turns 2\n"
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
        "-p\n--model\nclaude-opus-5-5\n--effort\nlow\n--system-prompt\n\n--tools\n\n\
         --restricted\n--safe-mode\n--setting-sources\n\n--strict-mcp-config\n--no-session-persistence\n\
         --output-format\njson\n"
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(schema).unwrap()["properties"]["proved"],
        serde_json::json!({"type": "boolean"})
    );
    let unproving = model("unproving", &replied(Answer::NotProved));
    assert_eq!(run(ENTAILS, &unproving, GIVES).0, Some(1));
}

#[test]
fn entails_asks_of_a_not_whether_its_premises_can_all_hold() {
    let unproving = model("not", &replied(Answer::NotProved));
    assert_eq!(
        run(
            ENTAILS,
            &unproving,
            "statement 0\npremise 6\nx is 2premise 6\nx is 3"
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
fn entails_gives_nothing_to_sign_on_a_claim_with_no_premises_and_asks_no_model() {
    let proving = model("unasked", &replied(Answer::Proved));
    assert_eq!(
        run(ENTAILS, &proving, "statement 9\n2 + 2 = 4"),
        (Some(2), "entails proves a claim with premises\n".to_owned())
    );
    assert!(!proving.join("asked").exists());
    assert_eq!(
        run(ENTAILS, &proving, "premise 99\nshort\n").0,
        Some(2),
        "a context off the grammar is no claim"
    );
}

#[test]
fn a_run_whose_model_gives_no_answer_gives_nothing_to_sign() {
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
        let (code, trace) = run(ENTAILS, model(name, reply), GIVES);
        assert!(
            code == Some(2) && trace.contains("no answer: claude"),
            "{name}: {code:?} {trace}"
        );
    });
    let none = model("none", "exit 0");
    std::fs::remove_file(none.join("claude")).unwrap();
    let (code, trace) = run(ENTAILS, &none, GIVES);
    assert!(
        code == Some(2) && trace.starts_with("entails: "),
        "{code:?} {trace}"
    );
}

#[test]
fn oracle_asks_the_model_with_no_tools_of_a_claim_with_a_statement() {
    let proving = model("oracle", &replied(Answer::Proved));
    assert_eq!(run(ORACLE, &proving, "statement 9\n2 + 2 = 4").0, Some(0));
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
    assert_eq!(run(ORACLE, &proving, GIVES).0, Some(0));
    assert_eq!(
        run(ORACLE, &proving, "statement 0\nconclusion 1\nc"),
        (
            Some(2),
            "oracle proves a statement, premises with a conclusion, or a NOT\n".to_owned()
        )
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

fn searched(fake: &Path, path: &std::ffi::OsStr) -> std::ffi::OsString {
    std::env::join_paths(std::iter::once(fake.to_path_buf()).chain(std::env::split_paths(path)))
        .unwrap()
}

#[test]
fn git_asks_the_model_of_the_code_at_the_premises_commit_in_a_folder_it_then_removes() {
    let path = std::env::var_os("PATH").unwrap();
    let (dir, [(first, commit), _]) = repository("premised");
    let proving = model("premised", &replied(Answer::Proved));
    let conclusion = format!(
        "In the repository at `{}`, run takes no lease",
        dir.display()
    );
    assert_eq!(
        run(
            GIT,
            searched(&proving, &path),
            &[
                record("statement", ""),
                record("premise", &commit),
                record("conclusion", &conclusion),
            ]
            .concat()
        ),
        (
            Some(0),
            "3 and 4 share no factor\nproved\nclaude-opus-5-5 at low effort: 1300 ms, turns 2\n"
                .to_owned()
        )
    );
    assert_eq!(
        std::fs::read_to_string(proving.join("seen")).unwrap(),
        "fn run() {}\n",
        "the model's folder holds the files of the premise's commit, not of master"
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
fn git_gives_nothing_to_sign_on_a_claim_that_names_no_commit_or_no_folder_that_holds_it() {
    let path = std::env::var_os("PATH").unwrap();
    let (dir, [(_, commit), _]) = repository("unfound");
    let unasked = model("unfound", &replied(Answer::Proved));
    let ran = |premise: &str, conclusion: &str| {
        run(
            GIT,
            searched(&unasked, &path),
            &[
                record("statement", ""),
                record("premise", premise),
                record("conclusion", conclusion),
            ]
            .concat(),
        )
    };
    let named = format!("In the repository at `{}`, run is safe", dir.display());
    assert_eq!(
        ran("run takes a lease", &named).0,
        Some(2),
        "no premise is a commit"
    );
    assert_eq!(
        ran(&commit, "run is safe").0,
        Some(2),
        "no words name a folder"
    );
    let (code, trace) = ran(&commit, "In the repository at `/`, run is safe");
    assert!(
        code == Some(2) && trace.starts_with("/ holds no such commit: "),
        "a folder that holds no such commit: {code:?} {trace}"
    );
    assert_eq!(
        run(
            GIT,
            searched(&unasked, &path),
            &record("statement", &commit)
        )
        .0,
        Some(2),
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
                 hold: {signed_by}\n"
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
        Some(2),
        "a statement that is no commit gets nothing to sign"
    );
    assert_eq!(
        run(COMMIT, &path, &context(&signed)),
        (
            Some(2),
            "git-commit carries no key: its file ends with no key's id, 64 hex digits\n".to_owned()
        ),
        "the file as built carries no key"
    );
}
