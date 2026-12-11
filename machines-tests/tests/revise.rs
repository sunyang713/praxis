use std::path::PathBuf;
use std::process::Command;

struct Scratch {
    home: PathBuf,
    target: PathBuf,
}

fn scratch(name: &str) -> Scratch {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let home = target.join("tmp").join(name);
    home.exists()
        .then(|| std::fs::remove_dir_all(&home).unwrap());
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    Scratch { home, target }
}

fn praxis(scratch: &Scratch, args: &[&str]) -> Vec<String> {
    let ran = Command::new(scratch.target.join("release").join("praxis"))
        .args(args)
        .current_dir(&scratch.home)
        .env("HOME", &scratch.home)
        .output()
        .unwrap();
    assert!(ran.status.success(), "praxis {args:?}: {ran:?}");
    String::from_utf8(ran.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn labels(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter_map(|line| line.split_once(' ').map(|(label, _)| label))
        .collect()
}

#[test]
fn revise_writes_the_revision_and_builds_no_claim_again() {
    let made = scratch("praxis-revise-one");
    praxis(&made, &["init"]);
    praxis(&made, &["claim", "The fleet has 100 nodes"]);
    praxis(&made, &["claim", "The fleet serves its peak load"]);
    praxis(
        &made,
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
    );
    praxis(
        &made,
        &["revise", "The fleet has 10 nodes", "--revises", "px-1"],
    );
    assert_eq!(
        labels(&praxis(&made, &["query", "*"])),
        ["px-1", "px-2", "px-3", "px-4"]
    );
    assert_eq!(
        labels(&praxis(&made, &["query", "(image (converse premise) *)"])),
        ["px-3"],
        "the claim with premises names px-1 still, and no claim names px-4"
    );
    assert_eq!(labels(&praxis(&made, &["query", "revised"])), ["px-1"]);
}

#[test]
fn an_accepted_not_named_as_the_revision_of_its_premise_makes_that_premise_revised() {
    let made = scratch("praxis-revise-not");
    let what_if = made.target.join("release").join("what-if");
    let what_if = what_if.to_str().unwrap();
    praxis(&made, &["init"]);
    praxis(&made, &["trust", what_if]);
    praxis(&made, &["claim", "Deploys run only on weekdays"]);
    praxis(&made, &["claim", "The payments deploy runs on Saturday"]);
    praxis(&made, &["claim", "--premise", "px-1", "--premise", "px-2"]);
    ["px-1", "px-2", "px-3"].iter().for_each(|claim| {
        praxis(&made, &["assign", claim, what_if]);
    });
    praxis(&made, &["work", "(union \"px-1\" \"px-2\")"]);
    praxis(
        &made,
        &[
            "revise",
            "--premise",
            "px-1",
            "--premise",
            "px-2",
            "--revises",
            "px-1",
        ],
    );
    assert_eq!(
        labels(&praxis(&made, &["query", "revised"])),
        Vec::<&str>::new(),
        "the NOT is not accepted, so its revision of the accepted px-1 does not count yet"
    );
    assert_eq!(
        labels(&praxis(&made, &["query", "*"])),
        ["px-1", "px-2", "px-3"]
    );
    praxis(&made, &["work"]);
    assert_eq!(
        labels(&praxis(&made, &["query", "accepted"])),
        ["px-2", "px-3"]
    );
    assert_eq!(labels(&praxis(&made, &["query", "revised"])), ["px-1"]);
    assert_eq!(
        labels(&praxis(&made, &["query", "contradiction"])),
        Vec::<&str>::new(),
        "with px-1 revised, the NOT's premises are not all current and accepted"
    );
    assert_eq!(
        labels(&praxis(&made, &["query", "(accepted *)"])),
        ["px-1", "px-2", "px-3"],
        "truth reads no revision"
    );
}
