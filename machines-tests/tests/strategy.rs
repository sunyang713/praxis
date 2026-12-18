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
