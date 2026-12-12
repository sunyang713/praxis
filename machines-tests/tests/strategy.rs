use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

struct Scratch {
    home: PathBuf,
    release: PathBuf,
    path: OsString,
}

fn scratch(name: &str, path: &OsString) -> Scratch {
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
    let release = target.join("release");
    Scratch {
        path: std::env::join_paths(
            std::iter::once(release.clone()).chain(std::env::split_paths(path)),
        )
        .unwrap(),
        home,
        release,
    }
}

fn ran(scratch: &Scratch, program: &str, args: &[&str]) -> (Option<i32>, Vec<String>) {
    let ran = Command::new(scratch.release.join(program))
        .args(args)
        .current_dir(&scratch.home)
        .env("HOME", &scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap();
    (
        ran.status.code(),
        String::from_utf8(ran.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect(),
    )
}

fn praxis(scratch: &Scratch, args: &[&str]) -> Vec<String> {
    let (code, lines) = ran(scratch, "praxis", args);
    assert_eq!(code, Some(0), "praxis {args:?}: {lines:?}");
    lines
}

fn listed(scratch: &Scratch, args: &[&str]) -> Vec<String> {
    praxis(scratch, &[&["query"], args].concat())
        .iter()
        .map(|line| {
            let (label, rest) = line.split_once(" [").unwrap();
            let (_, body) = rest.split_once("] ").unwrap();
            format!("{label} {body}")
        })
        .collect()
}

fn types(scratch: &Scratch) -> Vec<String> {
    rusqlite::Connection::open(scratch.home.join(".praxis").join("praxis.db"))
        .unwrap()
        .prepare("SELECT entry FROM action ORDER BY seq")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .map(|entry| {
            entry
                .unwrap()
                .lines()
                .find_map(|line| line.strip_prefix("type ").map(str::to_owned))
                .unwrap()
        })
        .collect()
}

fn written(scratch: &Scratch, program: &str) -> (Option<i32>, Vec<String>) {
    let before = types(scratch).len();
    let code = ran(scratch, program, &[]).0;
    (code, types(scratch).split_off(before))
}

#[test]
fn a_level_writes_the_claims_that_its_sets_lack_and_its_check_lists_those_sets() {
    let made = scratch("praxis-strategy-level", &std::env::var_os("PATH").unwrap());
    praxis(&made, &["init"]);
    [
        "Deploys run only on weekdays",
        "The payments deploy runs on Saturday",
        "Each deploy has two approvals",
    ]
    .iter()
    .for_each(|statement| {
        praxis(&made, &["claim", statement]);
    });
    assert_eq!(
        ran(&made, "level", &["--check", "2"]),
        (
            Some(1),
            vec![
                "2 px-1 px-2".to_owned(),
                "2 px-1 px-3".to_owned(),
                "2 px-2 px-3".to_owned()
            ]
        )
    );
    assert_eq!(ran(&made, "level", &["2"]).0, Some(0));
    assert_eq!(listed(&made, &["(image (converse premise) *)"]).len(), 9);
    assert_eq!(
        ran(&made, "level", &["--check", "2"]),
        (Some(0), Vec::new())
    );
    assert_eq!(
        ran(&made, "level", &["--check", "1", "2", "3"]),
        (
            Some(1),
            vec![
                "1 px-1".to_owned(),
                "1 px-2".to_owned(),
                "1 px-3".to_owned(),
                "3 px-1 px-2 px-3".to_owned()
            ]
        ),
        "one level does not stand in for another"
    );
    assert_eq!(ran(&made, "level", &["3"]).0, Some(0));
    assert_eq!(
        listed(&made, &["(image (converse premise) *)"]).len(),
        13,
        "level 3 of three claims writes their four claims"
    );
    assert_eq!(ran(&made, "level", &["0"]).0, Some(2));
}

#[test]
fn propagation_writes_a_candidates_propagated_revisions_and_their_revise_actions() {
    let made = scratch(
        "praxis-strategy-propagation",
        &std::env::var_os("PATH").unwrap(),
    );
    let what_if = made.release.join("what-if").display().to_string();
    praxis(&made, &["init"]);
    praxis(&made, &["trust", &what_if]);
    praxis(&made, &["claim", "The fleet has 100 nodes"]);
    praxis(&made, &["claim", "The fleet serves its peak load"]);
    praxis(
        &made,
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
    );
    praxis(
        &made,
        &["claim", "--premise", "px-2", "--conclusion", "px-1"],
    );
    praxis(&made, &["assign", "px-1", &what_if]);
    praxis(&made, &["work"]);
    praxis(&made, &["claim", "The fleet has 10 nodes"]);
    praxis(&made, &["revise", "px-5", "--revises", "px-1"]);
    assert_eq!(
        listed(&made, &["revised"]),
        Vec::<String>::new(),
        "px-1 is accepted and its revision px-5 is not, so px-1 is current"
    );
    assert_eq!(ran(&made, "propagate-claim", &["claiming"]).0, Some(2));
    assert_eq!(
        written(&made, "propagate-claim"),
        (Some(0), vec!["claim".to_owned(), "claim".to_owned()]),
        "propagate-claim writes claim actions only"
    );
    assert_eq!(
        listed(&made, &["(image (converse premise) *)"]),
        [
            "px-3 {px-1} ⇒ px-2",
            "px-4 {px-2} ⇒ px-1",
            "px-6 {px-2} ⇒ px-5",
            "px-7 {px-5} ⇒ px-2"
        ]
    );
    assert_eq!(
        written(&made, "propagate-revise"),
        (Some(0), vec!["revise".to_owned(), "revise".to_owned()]),
        "propagate-revise writes revise actions only"
    );
    assert_eq!(
        listed(&made, &["(image revises \"px-6\")"]),
        ["px-4 {px-2} ⇒ px-1"]
    );
    assert_eq!(
        listed(&made, &["(image revises \"px-7\")"]),
        ["px-3 {px-1} ⇒ px-2"]
    );
    assert_eq!(
        written(&made, "propagate-claim"),
        (Some(0), Vec::new()),
        "a second pass of claiming writes nothing"
    );
    assert_eq!(
        written(&made, "propagate-revise"),
        (Some(0), Vec::new()),
        "a second pass of revising writes nothing"
    );
}

#[test]
fn one_pass_of_propagation_follows_a_chain_of_revisions() {
    let made = scratch("praxis-strategy-chain", &std::env::var_os("PATH").unwrap());
    praxis(&made, &["init"]);
    praxis(&made, &["claim", "The fleet has 100 nodes"]);
    praxis(&made, &["claim", "The fleet serves its peak load"]);
    praxis(
        &made,
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
    );
    praxis(&made, &["claim", "The fleet has 10 nodes"]);
    praxis(&made, &["revise", "px-4", "--revises", "px-1"]);
    praxis(&made, &["claim", "The fleet has 20 nodes"]);
    praxis(&made, &["revise", "px-5", "--revises", "px-4"]);
    assert_eq!(
        written(&made, "propagate-claim"),
        (Some(0), vec!["claim".to_owned()])
    );
    assert_eq!(
        listed(&made, &["(image (converse premise) *)"]),
        ["px-3 {px-1} ⇒ px-2", "px-6 {px-5} ⇒ px-2"],
        "the propagated revision names the last revision of the chain"
    );
    assert_eq!(
        written(&made, "propagate-revise"),
        (Some(0), vec!["revise".to_owned()])
    );
    assert_eq!(
        listed(&made, &["(image revises \"px-6\")"]),
        ["px-3 {px-1} ⇒ px-2"]
    );
    assert_eq!(written(&made, "propagate-claim"), (Some(0), Vec::new()));
    assert_eq!(written(&made, "propagate-revise"), (Some(0), Vec::new()));
}

#[test]
fn a_propagated_revision_propagates_in_turn_on_the_next_pass() {
    let made = scratch("praxis-strategy-turn", &std::env::var_os("PATH").unwrap());
    praxis(&made, &["init"]);
    praxis(&made, &["claim", "The fleet has 100 nodes"]);
    praxis(&made, &["claim", "The fleet serves its peak load"]);
    praxis(
        &made,
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
    );
    praxis(&made, &["claim", "The fleet's size was reviewed"]);
    praxis(
        &made,
        &["claim", "--premise", "px-3", "--conclusion", "px-4"],
    );
    praxis(&made, &["claim", "The fleet has 10 nodes"]);
    praxis(&made, &["revise", "px-6", "--revises", "px-1"]);
    assert_eq!(
        written(&made, "propagate-claim"),
        (Some(0), vec!["claim".to_owned()])
    );
    assert_eq!(
        written(&made, "propagate-revise"),
        (Some(0), vec!["revise".to_owned()])
    );
    assert_eq!(
        listed(&made, &["(image revises \"px-7\")"]),
        ["px-3 {px-1} ⇒ px-2"],
        "the first pass writes the propagated revision of px-3"
    );
    assert_eq!(
        written(&made, "propagate-claim"),
        (Some(0), vec!["claim".to_owned()]),
        "px-5 names px-3, which the propagated revision px-7 now revises"
    );
    assert_eq!(
        written(&made, "propagate-revise"),
        (Some(0), vec!["revise".to_owned()])
    );
    assert_eq!(
        listed(&made, &["(image (converse premise) *)"]),
        [
            "px-3 {px-1} ⇒ px-2",
            "px-5 {px-3} ⇒ px-4",
            "px-7 {px-6} ⇒ px-2",
            "px-8 {px-7} ⇒ px-4"
        ]
    );
    assert_eq!(
        listed(&made, &["(image revises \"px-8\")"]),
        ["px-5 {px-3} ⇒ px-4"]
    );
    assert_eq!(written(&made, "propagate-claim"), (Some(0), Vec::new()));
    assert_eq!(written(&made, "propagate-revise"), (Some(0), Vec::new()));
}

#[test]
fn propagation_puts_nothing_in_the_place_of_a_premise_that_a_not_revises() {
    let made = scratch("praxis-strategy-not", &std::env::var_os("PATH").unwrap());
    praxis(&made, &["init"]);
    praxis(&made, &["claim", "Deploys run only on weekdays"]);
    praxis(&made, &["claim", "The payments deploy runs on Saturday"]);
    praxis(&made, &["claim", "Payments are settled on weekdays"]);
    praxis(
        &made,
        &["claim", "--premise", "px-1", "--conclusion", "px-3"],
    );
    praxis(&made, &["claim", "--premise", "px-1", "--premise", "px-2"]);
    praxis(&made, &["revise", "px-5", "--revises", "px-1"]);
    assert_eq!(written(&made, "propagate-claim"), (Some(0), Vec::new()));
    assert_eq!(written(&made, "propagate-revise"), (Some(0), Vec::new()));
    assert_eq!(
        listed(&made, &["(image (converse premise) *)"]),
        ["px-4 {px-1} ⇒ px-3", "px-5 {px-1, px-2}, no conclusion"]
    );
}
