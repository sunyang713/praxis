use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

fn praxis(home: &Path, folder: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(std::fs::canonicalize("../target/release/praxis").unwrap())
        .args(args)
        .current_dir(folder)
        .env("HOME", home)
        .output()
        .unwrap();
    (
        status.code(),
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}

#[test]
fn run_signs_one_exit_and_a_named_view_takes_claims_set_aside_and_goals() {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join("praxis-run-one");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let home = dir.join("home");
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let claimed = praxis(&home, &dir, &["claim", "--store", ".", "2 + 2 = 4"]);
    assert_eq!(claimed.0, Some(0), "{claimed:?}");
    [("other", 77), ("yes", 0)].iter().for_each(|(name, exit)| {
        let file = dir.join(name);
        std::fs::write(&file, format!("#!/bin/sh\nexit {exit}\n")).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
    });
    [
        (
            "other",
            Some(1),
            ": no sign, exit 77: the machine does not check a claim of this form\n",
        ),
        ("yes", Some(0), ": proved\n"),
        (
            "yes",
            Some(1),
            ": no sign: your key has already signed an exit of this machine on it\n",
        ),
    ]
    .iter()
    .for_each(|(machine, exit, line)| {
        let (code, out, err) = praxis(&home, &dir, &["run", "px-1", machine]);
        assert!(
            code == *exit && out.starts_with("px-1 ") && out.ends_with(line),
            "praxis run px-1 {machine}: {code:?} {out:?} {err:?}"
        );
    });
    let read = |query: &str| praxis(&home, &dir, &["query", query]).1;
    let did = |args: &[&str]| {
        let ran = praxis(&home, &dir, args);
        assert_eq!(ran.0, Some(0), "praxis {args:?}: {ran:?}");
    };
    assert_eq!(
        read("accepted"),
        "",
        "a sign of a machine that the named view does not trust does not count"
    );
    did(&["view", "trust", "yes"]);
    assert!(
        read("accepted").starts_with("px-1 [accepted] "),
        "{}",
        read("*")
    );
    did(&["view", "aside", "px-1"]);
    assert!(
        read("accepted").is_empty() && read("aside").starts_with("px-1 [not accepted, set aside] "),
        "a claim set aside is not accepted, whatever proved it: {}",
        read("*")
    );
    did(&["view", "aside", "--remove", "px-1"]);
    did(&["view", "goal", "px-1"]);
    assert!(
        read("accepted").starts_with("px-1 ")
            && read("needed").starts_with("px-1 ")
            && read("work-left").is_empty(),
        "a goal that is accepted leaves no work: {}",
        read("*")
    );
}

#[test]
fn work_prints_each_run_on_standard_output_and_its_trace_on_standard_error() {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join("praxis-work-trace");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let home = dir.join("home");
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let sum = dir.join("sum");
    std::fs::write(&sum, "#!/bin/sh\necho 'the sum is right' >&2\nexit 0\n").unwrap();
    std::fs::set_permissions(&sum, std::fs::Permissions::from_mode(0o700)).unwrap();
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["view", "trust", "sum"],
        &["view", "goal", "px-1"],
        &["view", "order", "sum"],
    ]
    .iter()
    .for_each(|args| {
        let ran = praxis(&home, &dir, args);
        assert_eq!(ran.0, Some(0), "praxis {args:?}: {ran:?}");
    });
    let (code, out, err) = praxis(&home, &dir, &["work"]);
    let run = out
        .strip_suffix(": proved\n")
        .unwrap_or_else(|| panic!("one run's line: {out:?}"));
    assert!(
        code == Some(0) && run.starts_with("px-1 ") && run.len() == "px-1 ".len() + 8,
        "{code:?} {out:?}"
    );
    assert_eq!(err, format!("trace of {run}:\nthe sum is right\n"));
    let view = home.join(".config/praxis/views/default");
    let trust = std::fs::read_to_string(&view).unwrap();
    let (_, id, _) = praxis(&home, &dir, &["claim", "2 + 2 = 4"]);
    std::fs::write(
        &view,
        format!("{trust}aside {id}goal {id}order {}\n", "a".repeat(64)),
    )
    .unwrap();
    assert_eq!(
        praxis(&home, &dir, &["query", "(accepted *)"]),
        (Some(0), String::new(), String::new()),
        "a claim set aside is not accepted, whatever its accept"
    );
    ["aside", "goals"].iter().for_each(|name| {
        let (code, out, err) = praxis(&home, &dir, &["query", name]);
        assert!(
            code == Some(0) && out.starts_with("px-1 [not accepted"),
            "the set {name} is the named view's: {code:?} {out:?} {err:?}"
        );
    });
    std::fs::write(&view, trust).unwrap();
    std::fs::remove_dir_all(dir.join(".praxis").join("lease")).unwrap();
    let (code, out, err) = praxis(&home, &dir, &["query", "accepted"]);
    assert!(
        code == Some(0) && out.starts_with("px-1 [accepted] "),
        "a store copied without its lock files is read, and no pair in it is leased: {code:?} {out:?} {err:?}"
    );
}

#[test]
fn context_prints_the_bytes_that_a_machine_reads_on_standard_input_under_run() {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join("praxis-context");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let home = dir.join("home");
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let read = dir.join("read");
    let copies = dir.join("copies");
    std::fs::write(
        &copies,
        format!("#!/bin/sh\ncat >'{}'\nexit 0\n", read.display()),
    )
    .unwrap();
    std::fs::set_permissions(&copies, std::fs::Permissions::from_mode(0o700)).unwrap();
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["claim", "4 is even,\nand 4 is a square"],
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
    ]
    .iter()
    .for_each(|args| {
        let ran = praxis(&home, &dir, args);
        assert_eq!(ran.0, Some(0), "praxis {args:?}: {ran:?}");
    });
    ["px-1", "px-3"].iter().for_each(|claim| {
        let ran = praxis(&home, &dir, &["run", claim, "copies"]);
        assert_eq!(ran.0, Some(0), "praxis run {claim} copies: {ran:?}");
        assert_eq!(
            praxis(&home, &dir, &["context", claim]),
            (
                Some(0),
                std::fs::read_to_string(&read).unwrap(),
                String::new()
            ),
            "praxis context {claim} prints the bytes that the machine read"
        );
    });
}

#[test]
fn sign_of_a_trusted_machines_hash_counts_as_a_run_of_that_machine_does() {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join("praxis-sign");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let home = dir.join("home");
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let yes = dir.join("yes");
    std::fs::write(&yes, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&yes, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(dir.join("view"), "").unwrap();
    let did = |args: &[&str]| {
        let ran = praxis(&home, &dir, args);
        assert_eq!(ran.0, Some(0), "praxis {args:?}: {ran:?}");
        ran.1
    };
    let trusted = did(&["view", "trust", "--view", "./view", "yes"]);
    let hash = trusted
        .strip_prefix("machine ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .unwrap_or_else(|| panic!("the named view's one line: {trusted:?}"));
    let key = home.join(".ssh").join("id_ed25519.pub");
    [
        &["view", "trust", "--view", "./view", key.to_str().unwrap()][..],
        &["claim", "--store", ".", "2 + 2 = 4"],
        &["claim", "3 + 3 = 6"],
        &["claim", "5 + 5 = 11"],
        &["run", "--view", "./view", "px-1", "yes"],
    ]
    .iter()
    .for_each(|args| {
        did(args);
    });
    [("px-2", "0"), ("px-3", "1")]
        .iter()
        .for_each(|(claim, exit)| {
            let signed = did(&["sign", "--view", "./view", claim, hash, exit]);
            assert!(
                signed.len() == 65 && signed.ends_with('\n'),
                "praxis sign prints the action's id: {signed:?}"
            );
        });
    let read = |query: &str| did(&["query", "--view", "./view", query]);
    assert_eq!(
        read("accepted"),
        "px-1 [accepted] 2 + 2 = 4\npx-2 [accepted] 3 + 3 = 6\n",
        "a sign of exit 0 accepts as the run of the machine does: {}",
        read("*")
    );
    assert_eq!(
        [
            read("(image accept \"px-1\")"),
            read("(image accept \"px-2\")"),
            read("(image reject \"px-3\")")
        ],
        [
            format!("machine {hash}\n"),
            format!("machine {hash}\n"),
            format!("machine {hash}\n")
        ],
        "the sign of exit 0 is an accept of the machine, as the run's is, and of exit 1 a reject"
    );
}
