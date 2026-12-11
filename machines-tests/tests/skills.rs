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
    std::fs::read_to_string(format!("../plugin/skills/{skill}/SKILL.md"))
        .unwrap()
        .split("```sh\n")
        .skip(1)
        .filter_map(|rest| rest.split_once("```").map(|(block, _)| block))
        .find(|block| block.contains(needle))
        .unwrap_or_else(|| panic!("no sh block of the skill {skill} contains {needle:?}"))
        .to_owned()
}

fn filled(scratch: &Scratch, text: &str, extra: &[(&str, String)]) -> String {
    ["level", "build-again", "entails", "solver"]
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

fn machines(scratch: &Scratch) -> Vec<(String, usize)> {
    listed(scratch, "(image (converse premise) *)")
        .iter()
        .map(|line| {
            let label = line.split_once(' ').unwrap().0.to_owned();
            let count = ran(
                scratch,
                "praxis",
                &["query", &format!("(image assignment \"{label}\")")],
            )
            .len();
            (label, count)
        })
        .collect()
}

fn misassigned(scratch: &Scratch) -> Vec<(String, usize)> {
    let nots = listed(
        scratch,
        "(minus (image (converse premise) *) (image (converse conclusion) *))",
    );
    assert_eq!(nots.len(), 3, "level 2 of three claims writes three NOTs");
    machines(scratch)
        .into_iter()
        .filter(|(label, count)| {
            let not = nots
                .iter()
                .any(|line| line.starts_with(&format!("{label} ")));
            *count != if not { 2 } else { 1 }
        })
        .collect()
}

#[test]
fn the_write_skills_loop_of_assigning_assigns_the_claims_that_level_wrote() {
    let made = scratch("praxis-skill-write", &std::env::var_os("PATH").unwrap());
    ran(&made, "praxis", &["init"]);
    stated(&made);
    let ids = ran(&made, "level", &["2"]).join(" ");
    let script = filled(
        &made,
        &recipe("write", "for c in <the ids>"),
        &[("<the ids>", ids)],
    );
    shell(&made, &script);
    assert_eq!(machines(&made).len(), 9);
    assert_eq!(
        misassigned(&made),
        Vec::new(),
        "each claim has entails, and each NOT has solver too"
    );
}

#[test]
fn the_ingest_skills_level_two_writes_and_assigns_the_pairs_claims() {
    let made = scratch("praxis-skill-ingest", &std::env::var_os("PATH").unwrap());
    ran(&made, "praxis", &["init"]);
    stated(&made);
    let script = filled(&made, &recipe("ingest", "<level> --view what-if 2"), &[]);
    shell(&made, &script);
    assert_eq!(machines(&made).len(), 9);
    assert_eq!(misassigned(&made), Vec::new());
    shell(&made, &script);
    assert_eq!(
        misassigned(&made),
        Vec::new(),
        "a second run writes no claim, so it assigns nothing more"
    );
}

#[test]
fn the_revise_skills_recipe_builds_again_and_writes_the_revisions() {
    let made = scratch("praxis-skill-revise", &std::env::var_os("PATH").unwrap());
    ran(&made, "praxis", &["init"]);
    ran(&made, "praxis", &["claim", "The fleet has 100 nodes"]);
    ran(
        &made,
        "praxis",
        &["claim", "The fleet serves its peak load"],
    );
    ran(
        &made,
        "praxis",
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
    );
    ran(&made, "praxis", &["claim", "The fleet has 10 nodes"]);
    ran(&made, "praxis", &["revise", "px-4", "--revises", "px-1"]);
    let script = filled(
        &made,
        &recipe("revise", "<build-again> --view keys claiming"),
        &[],
    );
    shell(&made, &script);
    assert_eq!(
        listed(&made, "(image (converse premise) *)"),
        ["px-3 {px-1} ⇒ px-2", "px-5 {px-4} ⇒ px-2"]
    );
    assert_eq!(
        listed(&made, "(image revises \"px-5\")"),
        ["px-3 {px-1} ⇒ px-2"]
    );
}
