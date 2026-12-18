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

fn ran(scratch: &Scratch, program: &str, args: &[&str]) -> Vec<String> {
    let ran = Command::new(scratch.release.join(program))
        .args(args)
        .current_dir(&scratch.home)
        .env("HOME", &scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap();
    assert!(ran.status.success(), "{program} {args:?}: {ran:?}");
    String::from_utf8(ran.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn listed(scratch: &Scratch, term: &str) -> Vec<String> {
    ran(scratch, "praxis", &["query", term])
        .iter()
        .map(|line| {
            let (label, rest) = line.split_once(" [").unwrap();
            let (_, body) = rest.split_once("] ").unwrap();
            format!("{label} {body}")
        })
        .collect()
}

fn shell(scratch: &Scratch, script: &str) {
    let ran = Command::new("sh")
        .args(["-e", "-c", script])
        .current_dir(&scratch.home)
        .env("HOME", &scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap();
    assert!(ran.status.success(), "{script}: {ran:?}");
}

fn recipe(skill: &str, needle: &str) -> String {
    std::fs::read_to_string(format!("../skills/{skill}/SKILL.md"))
        .unwrap()
        .split("```sh\n")
        .skip(1)
        .filter_map(|rest| rest.split_once("```").map(|(block, _)| block))
        .find(|block| block.contains(needle))
        .unwrap_or_else(|| panic!("no sh block of the skill {skill} contains {needle:?}"))
        .to_owned()
}

fn filled(scratch: &Scratch, text: &str, extra: &[(&str, String)]) -> String {
    ["level", "entails", "solver"]
        .iter()
        .map(|name| {
            (
                format!("<{name}>"),
                scratch.release.join(name).display().to_string(),
            )
        })
        .chain(
            extra
                .iter()
                .map(|(placeholder, value)| ((*placeholder).to_owned(), value.clone())),
        )
        .fold(text.to_owned(), |text, (placeholder, value)| {
            text.replace(&placeholder, &value)
        })
}

fn stated(scratch: &Scratch) {
    let entails = scratch.release.join("entails").display().to_string();
    let solver = scratch.release.join("solver").display().to_string();
    ran(scratch, "praxis", &["trust", &entails, &solver]);
    [
        "Deploys run only on weekdays",
        "The payments deploy runs on Saturday",
        "Each deploy has two approvals",
    ]
    .iter()
    .for_each(|statement| {
        ran(scratch, "praxis", &["claim", statement]);
    });
}

#[test]
fn the_ingest_skills_level_two_writes_the_pairs_claims_and_makes_them_goals() {
    let made = scratch("praxis-skill-ingest", &std::env::var_os("PATH").unwrap());
    ran(&made, "praxis", &["init"]);
    stated(&made);
    let script = filled(&made, &recipe("praxis-ingest", "<level> --view what-if 2"), &[]);
    let goals = || ran(&made, "praxis", &["query", "--view", "what-if", "goals"]).len();
    shell(&made, &script);
    assert_eq!(listed(&made, "(image (converse premise) *)").len(), 9);
    assert_eq!(goals(), 9, "each claim that level wrote is a goal");
    shell(&made, &script);
    assert_eq!(goals(), 9, "a second run writes no claim, so it adds no goal");
}
