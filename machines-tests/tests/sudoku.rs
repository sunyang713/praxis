use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Built {
    stores: PathBuf,
    home: PathBuf,
    release: PathBuf,
}

struct Logged {
    claims: Vec<Vec<u8>>,
    actions: Vec<String>,
}

struct Step {
    label: String,
    premises: BTreeSet<String>,
    conclusion: String,
    claimed: usize,
    signed: usize,
}

fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    std::fs::read_dir(from).unwrap().for_each(|entry| {
        let path = entry.unwrap().path();
        let into = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copied(&path, &into);
        } else {
            std::fs::copy(&path, &into).unwrap();
        }
    });
}

fn built(name: &str, path: &std::ffi::OsStr) -> Built {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let release = target.join("release");
    let dir = target.join("tmp").join(name);
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let examples = dir.join("examples");
    copied(Path::new("../examples/sudoku"), &examples.join("sudoku"));
    std::fs::copy("../examples/make", examples.join("make")).unwrap();
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let stores = dir.join("stores");
    let made = Command::new(examples.join("make"))
        .arg(&stores)
        .current_dir(&dir)
        .env("HOME", &home)
        .env(
            "PATH",
            std::env::join_paths(std::iter::once(release.clone()).chain(std::env::split_paths(path)))
                .unwrap(),
        )
        .output()
        .unwrap();
    assert!(
        made.status.success(),
        "examples/make of the Sudoku alone: {made:?}"
    );
    Built {
        stores,
        home,
        release,
    }
}

fn praxis(built: &Built, args: &[&str]) -> String {
    let ran = Command::new(built.release.join("praxis"))
        .args(args)
        .current_dir(&built.stores)
        .env("HOME", &built.home)
        .output()
        .unwrap();
    assert!(ran.status.success(), "praxis {args:?}: {ran:?}");
    String::from_utf8(ran.stdout).unwrap()
}

fn scene(built: &Built, address: &str) -> String {
    praxis(
        built,
        &[
            "wui",
            "--store",
            "sudoku",
            "--view",
            "sudoku/view",
            "--scene",
            address,
        ],
    )
}

fn records(stream: &[u8]) -> Vec<(String, Vec<u8>)> {
    std::iter::successors(Some((String::new(), Vec::new(), stream)), |(_, _, rest)| {
        let line = rest.iter().position(|byte| *byte == b'\n')?;
        let (head, length) = std::str::from_utf8(&rest[..line]).ok()?.split_once(' ')?;
        let end = line + 1 + length.parse::<usize>().ok()?;
        Some((head.to_owned(), rest[line + 1..end].to_vec(), &rest[end..]))
    })
    .skip(1)
    .map(|(head, bytes, _)| (head, bytes))
    .collect()
}

fn logged(built: &Built) -> Logged {
    praxis(
        built,
        &[
            "wui",
            "--site",
            &built.home.join("site").to_string_lossy(),
            "--store",
            "sudoku",
            "--view",
            "sudoku/view",
        ],
    );
    let framed = records(&std::fs::read(built.home.join("site").join("sudoku.log")).unwrap());
    Logged {
        claims: framed
            .iter()
            .filter(|(head, _)| head == "claim")
            .map(|(_, bytes)| bytes.clone())
            .collect(),
        actions: framed
            .iter()
            .filter(|(head, _)| head == "action")
            .map(|(_, bytes)| String::from_utf8(bytes.clone()).unwrap())
            .collect(),
    }
}

fn id(bytes: &[u8]) -> String {
    ssh_key::HashAlg::Sha256
        .digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn field<'a>(action: &'a str, head: &str) -> Option<&'a str> {
    action.lines().find_map(|line| line.strip_prefix(head))
}

fn labels(log: &Logged) -> BTreeMap<String, String> {
    log.claims
        .iter()
        .enumerate()
        .map(|(at, bytes)| (id(bytes), format!("px-{}", at + 1)))
        .collect()
}

fn texts(log: &Logged) -> BTreeMap<String, Vec<u8>> {
    log.claims
        .iter()
        .map(|bytes| (id(bytes), bytes.clone()))
        .collect()
}

fn steps(log: &Logged) -> Vec<Step> {
    let labels = labels(log);
    let at = |kind: &str, claim: &str| -> usize {
        log.actions
            .iter()
            .position(|action| {
                field(action, "type ") == Some(kind) && field(action, "claim ") == Some(claim)
            })
            .map(|index| index + 1)
            .unwrap_or_else(|| panic!("no {kind} action on {}", labels[claim]))
    };
    log.claims
        .iter()
        .filter_map(|bytes| {
            let text = String::from_utf8_lossy(bytes);
            text.starts_with("premise ").then(|| {
                let claim = id(bytes);
                Step {
                    label: labels[&claim].clone(),
                    premises: text
                        .lines()
                        .filter_map(|line| line.strip_prefix("premise "))
                        .map(str::to_owned)
                        .collect(),
                    conclusion: text
                        .lines()
                        .find_map(|line| line.strip_prefix("conclusion "))
                        .map(str::to_owned)
                        .unwrap_or_else(|| panic!("{} has no conclusion", labels[&claim])),
                    claimed: at("claim", &claim),
                    signed: at("sign", &claim),
                }
            })
        })
        .collect()
}

fn items<'a>(scene: &'a str, head: &str) -> Vec<&'a str> {
    scene
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with(head))
        .collect()
}

fn classes(line: &str) -> Vec<&str> {
    line.split_whitespace()
        .next()
        .unwrap_or_default()
        .split('.')
        .collect()
}

fn part<'a>(line: &'a str, head: &str, end: char) -> &'a str {
    line.split_once(head)
        .map(|(_, rest)| rest.split(end).next().unwrap_or_default())
        .unwrap_or_else(|| panic!("no {head} in {line}"))
}

#[test]
fn the_sudoku_builds_the_same_log_claim_for_claim_on_two_builds() {
    let path = std::env::var_os("PATH").unwrap();
    let first = logged(&built("praxis-sudoku-first", &path));
    let second = logged(&built("praxis-sudoku-second", &path));
    let kept = |log: &Logged| -> Vec<String> {
        log.actions
            .iter()
            .map(|action| {
                action
                    .lines()
                    .filter(|line| {
                        ["type ", "claim ", "machine ", "exit "]
                            .iter()
                            .any(|head| line.starts_with(head))
                    })
                    .collect::<Vec<&str>>()
                    .join("\n")
            })
            .collect()
    };
    assert!(
        first.claims == second.claims,
        "the two builds write the same claims in the same order"
    );
    assert_eq!(
        kept(&first),
        kept(&second),
        "the two builds write the same actions in the same order, but for their keys, \
         predecessors, and signatures"
    );
}

#[test]
fn each_cell_that_the_sudoku_deduces_rests_on_premises_accepted_before_it_and_the_board_draws_it_from_its_sign_on()
 {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let home = target.join("tmp").join("praxis-sudoku-order");
    std::fs::create_dir_all(&home).unwrap();
    let built = Built {
        stores: target.join("examples"),
        home,
        release: target.join("release"),
    };
    let log = logged(&built);
    let labels = labels(&log);
    let texts = texts(&log);
    let steps = steps(&log);
    let answered = |at: usize, query: &str| -> String {
        let address = format!(
            "store=sudoku&at={at}&q={}",
            query.replace(' ', "%20").replace('"', "%22")
        );
        let drawn = scene(&built, &address);
        drawn
            .lines()
            .map(str::trim_start)
            .find_map(|line| {
                line.strip_prefix("p.count text=\"")
                    .and_then(|rest| rest.strip_suffix(" in the answer at this position\""))
            })
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("no count of an answer at {address}: {drawn}"))
    };
    let quoted = |ids: &BTreeSet<String>| -> String {
        ids.iter()
            .map(|premise| format!("\"{}\"", labels[premise]))
            .reduce(|set, next| format!("(union {next} {set})"))
            .unwrap_or_default()
    };
    steps.iter().for_each(|step| {
        let conclusion = &labels[&step.conclusion];
        assert_eq!(
            (
                answered(
                    step.claimed - 1,
                    &format!("(minus {} accepted)", quoted(&step.premises))
                ),
                answered(
                    step.claimed - 1,
                    &format!("(intersect \"{conclusion}\" accepted)")
                ),
                answered(
                    step.signed,
                    &format!("(intersect \"{conclusion}\" accepted)")
                ),
            ),
            ("0".to_owned(), "0".to_owned(), "1".to_owned()),
            "{}: each premise is accepted before it, and {conclusion} is accepted from its sign on",
            step.label
        );
    });
    let celled = |claim: &str| String::from_utf8_lossy(&texts[claim]).contains("(assert (= (cell ");
    let cells: Vec<&Step> = steps
        .iter()
        .filter(|step| celled(&step.conclusion))
        .collect();
    let total = log.actions.len();
    let middle = cells
        .iter()
        .map(|step| step.signed)
        .min_by_key(|at| at.abs_diff(total / 2))
        .unwrap_or_else(|| panic!("the Sudoku deduces no cell"));
    let deduced: BTreeSet<String> = cells
        .iter()
        .filter(|step| step.signed <= middle)
        .map(|step| labels[&step.conclusion].clone())
        .collect();
    let concluded: BTreeSet<&String> = steps.iter().map(|step| &step.conclusion).collect();
    let printed: BTreeSet<String> = texts
        .keys()
        .filter(|claim| celled(claim) && !concluded.contains(claim))
        .map(|claim| labels[claim.as_str()].clone())
        .collect();
    let board = scene(&built, &format!("store=sudoku&at={middle}"));
    let digits: Vec<(&str, Vec<&str>)> = items(&board, "button.digit")
        .into_iter()
        .map(|line| (part(line, " key=", ' '), classes(line)))
        .collect();
    let shown: BTreeSet<String> = digits
        .iter()
        .filter(|(_, classes)| !classes.contains(&"unborn"))
        .map(|(key, _)| (*key).to_owned())
        .collect();
    assert!(
        !deduced.is_empty() && deduced.len() < cells.len(),
        "position {middle} is after the first deduced cell and before the last"
    );
    assert_eq!(
        shown,
        &printed | &deduced,
        "at position {middle} the board draws the printed cells and the {} cells deduced so far, \
         and no other cell: {board}",
        deduced.len()
    );
    assert!(
        digits
            .iter()
            .filter(|(_, classes)| !classes.contains(&"unborn"))
            .all(|(_, classes)| classes.contains(&"accepted")),
        "each cell that the board draws at position {middle} is accepted: {board}"
    );
}
