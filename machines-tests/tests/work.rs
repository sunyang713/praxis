use std::os::unix::fs::PermissionsExt;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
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

fn keyed(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join(name);
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let home = dir.join("home");
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    (dir, home)
}

fn exiting(dir: &Path, name: &str, exit: u8) {
    let file = dir.join(name);
    std::fs::write(&file, format!("#!/bin/sh\n# {name}\nexit {exit}\n")).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
}

fn did(home: &Path, dir: &Path, args: &[&str]) -> String {
    let ran = praxis(home, dir, args);
    assert_eq!(
        (ran.0, ran.2.as_str()),
        (Some(0), ""),
        "praxis {args:?}: {ran:?}"
    );
    ran.1
}

#[test]
fn work_signs_one_exit_of_a_named_machine_and_a_named_view_takes_claims_set_aside_and_goals() {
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
    exiting(&dir, "other", 77);
    exiting(&dir, "yes", 0);
    [
        (
            "other",
            ": declined, exit 77: the machine does not check a claim of this form, and the sign \
             does not count in the named view default, which does not trust the machine\n",
        ),
        (
            "yes",
            ": proved, and the sign does not count in the named view default, which does not \
             trust the machine\n",
        ),
        ("yes", "nothing to work\n"),
    ]
    .iter()
    .for_each(|(machine, line)| {
        let (code, out, err) = praxis(&home, &dir, &["work", "px-1", "--", machine]);
        assert!(
            code == Some(0) && out.ends_with(line),
            "praxis work px-1 -- {machine}: {code:?} {out:?} {err:?}"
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
        "a named view that assigns no machine owes no run: {}",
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
        &["view", "assign", "sum"],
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
    let view = dir.join(".praxis/views/default");
    let trust = std::fs::read_to_string(&view).unwrap();
    let (_, id, _) = praxis(&home, &dir, &["claim", "2 + 2 = 4"]);
    std::fs::write(
        &view,
        format!("{trust}aside {id}goal {id}assign {}\n", "a".repeat(64)),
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
fn context_prints_the_bytes_that_a_machine_reads_on_standard_input_under_work() {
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
        let ran = praxis(&home, &dir, &["work", claim, "--", "copies"]);
        assert_eq!(ran.0, Some(0), "praxis work {claim} -- copies: {ran:?}");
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
    std::fs::create_dir_all(dir.join(".praxis/views")).unwrap();
    std::fs::write(dir.join(".praxis/views/trial"), "").unwrap();
    let did = |args: &[&str]| {
        let ran = praxis(&home, &dir, args);
        assert_eq!(ran.0, Some(0), "praxis {args:?}: {ran:?}");
        ran.1
    };
    let trusted = did(&["view", "trust", "--store", ".", "--view", "trial", "yes"]);
    let hash = trusted
        .strip_prefix("machine ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .unwrap_or_else(|| panic!("the named view's one line: {trusted:?}"));
    let key = home.join(".ssh").join("id_ed25519.pub");
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["claim", "3 + 3 = 6"],
        &["claim", "5 + 5 = 11"],
        &["view", "trust", "--view", "trial", key.to_str().unwrap()],
        &["work", "--view", "trial", "px-1", "--", "yes"],
    ]
    .iter()
    .for_each(|args| {
        did(args);
    });
    [("px-2", "0"), ("px-3", "1")]
        .iter()
        .for_each(|(claim, exit)| {
            let signed = did(&["sign", "--view", "trial", claim, hash, exit]);
            assert!(
                signed.len() == 65 && signed.ends_with('\n'),
                "praxis sign prints the action's id: {signed:?}"
            );
        });
    let read = |query: &str| did(&["query", "--view", "trial", query]);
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

#[test]
fn sign_with_no_machine_states_the_judgement_of_the_key() {
    let (dir, home) = keyed("praxis-sign-judgement");
    let stated = [
        praxis(&home, &dir, &["claim", "--store", ".", "2 + 2 = 4"]),
        praxis(&home, &dir, &["claim", "5 + 5 = 11"]),
        praxis(&home, &dir, &["sign", "px-1", "0"]),
        praxis(&home, &dir, &["sign", "px-2", "1"]),
    ];
    let accepted = praxis(&home, &dir, &["query", "accepted"]);
    let again = praxis(&home, &dir, &["sign", "px-1", "1"]);
    let listed: &str = &accepted.1;
    let refused: &str = &again.1;
    match (accepted.0, listed, again.0, refused) {
        (Some(0), "px-1 [accepted] 2 + 2 = 4\n", Some(1), "") => (),
        _ => panic!(
            "a named view with no file trusts the key, so the key's sign of exit 0 accepts \
             and its sign of exit 1 does not, and the store refuses a second judgement of \
             the key on one claim: {stated:?} {accepted:?} {again:?}"
        ),
    }
}

#[test]
fn work_runs_each_assigned_machine_on_a_claim_and_each_run_signs() {
    let (dir, home) = keyed("praxis-work-assigned");
    exiting(&dir, "yes", 0);
    exiting(&dir, "also", 0);
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["view", "trust", "yes", "also"],
        &["view", "assign", "yes", "also"],
        &["view", "goal", "px-1"],
    ]
    .iter()
    .for_each(|args| {
        did(&home, &dir, args);
    });
    let out = did(&home, &dir, &["work"]);
    assert!(
        out.lines().count() == 2
            && out
                .lines()
                .all(|line| line.starts_with("px-1 ") && line.ends_with(": proved")),
        "{out:?}"
    );
    assert_eq!(
        did(&home, &dir, &["query", "(image accept px-1)"])
            .lines()
            .count(),
        2,
        "the sign of each assigned machine is an accept"
    );
}

#[test]
fn an_exit_of_77_is_a_decline_that_the_relation_decline_shows_and_a_second_work_runs_nothing() {
    let (dir, home) = keyed("praxis-work-decline");
    exiting(&dir, "other", 77);
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["view", "trust", "other"],
        &["view", "assign", "other"],
        &["view", "goal", "px-1"],
    ]
    .iter()
    .for_each(|args| {
        did(&home, &dir, args);
    });
    let out = did(&home, &dir, &["work"]);
    assert!(
        out.lines().count() == 1
            && out.starts_with("px-1 ")
            && out.ends_with(
                ": declined, exit 77: the machine does not check a claim of this form\n"
            ),
        "{out:?}"
    );
    let declined = did(&home, &dir, &["query", "(image decline px-1)"]);
    assert!(
        declined.lines().count() == 1 && declined.starts_with("machine "),
        "{declined:?}"
    );
    assert_eq!(
        did(
            &home,
            &dir,
            &["query", "(image (converse decline) (image decline *))"]
        ),
        "px-1 [not accepted] 2 + 2 = 4\n"
    );
    assert_eq!(
        did(&home, &dir, &["query", "work-left"]),
        "",
        "the decline is the run that the assigned machine owed"
    );
    assert_eq!(did(&home, &dir, &["work"]), "nothing to work\n");
}

#[test]
fn work_in_a_named_view_that_assigns_no_machine_runs_nothing_and_prints_nothing() {
    let (dir, home) = keyed("praxis-work-unassigned");
    exiting(&dir, "yes", 0);
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["view", "trust", "yes"],
        &["view", "goal", "px-1"],
    ]
    .iter()
    .for_each(|args| {
        did(&home, &dir, args);
    });
    assert_eq!(
        praxis(&home, &dir, &["work"]),
        (Some(0), String::new(), String::new()),
        "a named view that assigns no machine has no work left"
    );
    assert_eq!(
        did(&home, &dir, &["query", "(image accept px-1)"]),
        "",
        "the work wrote no sign"
    );
    did(&home, &dir, &["view", "assign", "yes"]);
    let out = did(&home, &dir, &["work"]);
    assert!(
        out.lines().count() == 1 && out.starts_with("px-1 ") && out.ends_with(": proved\n"),
        "the assigned machine runs: {out:?}"
    );
}

#[test]
fn exits_0_and_1_of_two_trusted_machines_contest_a_claim_and_a_decline_contests_nothing() {
    let (dir, home) = keyed("praxis-work-contested");
    exiting(&dir, "yes", 0);
    exiting(&dir, "no", 1);
    exiting(&dir, "other", 77);
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["claim", "3 + 3 = 6"],
        &["view", "trust", "yes", "no", "other"],
        &["work", "px-1", "--", "yes", "no"],
        &["work", "px-2", "--", "yes", "other"],
    ]
    .iter()
    .for_each(|args| {
        did(&home, &dir, args);
    });
    assert_eq!(
        did(&home, &dir, &["query", "contested"]),
        "px-1 [accepted, contested] 2 + 2 = 4\n"
    );
    assert_eq!(
        did(&home, &dir, &["query", "accepted"]),
        "px-1 [accepted, contested] 2 + 2 = 4\npx-2 [accepted] 3 + 3 = 6\n",
        "a contested claim stays accepted, and a decline leaves an accept as it is"
    );
}

#[test]
fn a_derived_statement_is_run_by_each_assigned_machine() {
    let (dir, home) = keyed("praxis-work-derived");
    exiting(&dir, "yes", 0);
    exiting(&dir, "also", 0);
    [
        &["claim", "--store", ".", "2 + 2 = 4"][..],
        &["claim", "4 is even"],
        &["claim", "2 + 2 is even"],
        &["claim", "--premise", "px-1", "--premise", "px-2", "--conclusion", "px-3"],
        &["view", "trust", "yes", "also"],
        &["view", "assign", "yes", "also"],
        &["view", "goal", "px-3"],
        &["work", "px-1", "px-2", "px-4", "--", "yes"],
    ]
    .iter()
    .for_each(|args| {
        did(&home, &dir, args);
    });
    assert!(
        did(&home, &dir, &["query", "accepted"]).contains("px-3 [accepted] 2 + 2 is even\n")
            && did(&home, &dir, &["query", "work-left"]).contains("px-3 "),
        "px-3 is derived, and each assigned machine still owes it a run"
    );
    let out = did(&home, &dir, &["work"]);
    assert!(
        out.lines().count() == 5
            && out.lines().filter(|line| line.starts_with("px-3 ")).count() == 2,
        "each assigned machine runs on the derived px-3, and also on each claim that yes ran on: {out:?}"
    );
    assert_eq!(did(&home, &dir, &["work"]), "nothing to work\n");
}

#[test]
fn work_on_a_claim_with_a_machine_file_runs_where_no_goal_needs_the_claim() {
    let (dir, home) = keyed("praxis-work-unneeded");
    exiting(&dir, "yes", 0);
    did(&home, &dir, &["claim", "--store", ".", "2 + 2 = 4"]);
    assert_eq!(did(&home, &dir, &["query", "needed"]), "");
    let out = did(&home, &dir, &["work", "px-1", "--", "yes"]);
    assert!(
        out.starts_with("px-1 ")
            && out.ends_with(
                ": proved, and the sign does not count in the named view default, which does \
                 not trust the machine\n"
            ),
        "{out:?}"
    );
}

#[test]
fn a_machine_is_kept_once_under_its_hash_read_only_and_a_changed_file_is_a_second_machine() {
    let (dir, home) = keyed("praxis-machines-folder");
    exiting(&dir, "sum", 0);
    std::fs::create_dir_all(dir.join(".praxis/views")).unwrap();
    std::fs::write(dir.join(".praxis/views/trial"), "").unwrap();
    did(&home, &dir, &["claim", "--store", ".", "2 + 2 = 4"]);
    let assigned = |lines: String| -> Vec<String> {
        lines
            .lines()
            .filter_map(|line| line.strip_prefix("assign "))
            .map(str::to_owned)
            .collect()
    };
    let first = assigned(did(&home, &dir, &["view", "assign", "--view", "trial", "sum"]));
    let folder = dir.join(".praxis").join("machines");
    let kept = folder.join(first.first().unwrap());
    assert_eq!(
        std::fs::read(&kept).unwrap(),
        std::fs::read(dir.join("sum")).unwrap()
    );
    assert_eq!(
        std::fs::metadata(&kept).unwrap().permissions().mode() & 0o777,
        0o555,
        "the kept file is executable and read-only"
    );
    std::fs::remove_file(dir.join("sum")).unwrap();
    let out = did(&home, &dir, &["work", "px-1", "--", first.first().unwrap()]);
    assert!(
        out.starts_with("px-1 ") && out.contains(": proved"),
        "the run executes the kept file: {out:?}"
    );
    exiting(&dir, "sum", 1);
    let both = assigned(did(&home, &dir, &["view", "assign", "--view", "trial", "sum"]));
    assert_eq!(both.len(), 2, "{both:?}");
    assert_eq!(
        std::fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<BTreeSet<String>>(),
        both.iter().cloned().collect::<BTreeSet<String>>(),
        "the changed file is a second file, and the first stays"
    );
    let second = both.iter().find(|hash| *hash != first.first().unwrap()).unwrap();
    std::fs::set_permissions(folder.join(second), std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(folder.join(second), "#!/bin/sh\nexit 0\n").unwrap();
    let (code, out, err) = praxis(&home, &dir, &["work", "px-1", "--", second]);
    assert!(
        code == Some(1) && out.is_empty() && err.contains("the file's bytes are not the machine"),
        "a run refuses a kept file whose bytes are not its machine: {code:?} {out:?} {err:?}"
    );
}
