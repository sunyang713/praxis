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
fn assign_with_no_machine_named_assigns_the_persons_own_machine() {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join("praxis-assign-own");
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
    let (code, out, err) = praxis(&home, &dir, &["assign", "px-1"]);
    assert!(
        code == Some(0) && out.trim().len() == 64,
        "the assign action's id: {code:?} {out:?} {err:?}"
    );
    let (_, read, _) = praxis(&home, &dir, &["query", "*"]);
    assert!(
        read.starts_with("px-1 [not accepted, unsigned] "),
        "the claim waits for the person's own machine: {read:?}"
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
        &["assign", "px-1", "sum"],
        &["trust", "sum"],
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
