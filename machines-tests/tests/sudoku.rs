use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Built {
    stores: PathBuf,
    home: PathBuf,
    release: PathBuf,
    took: Duration,
    traced: String,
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

fn built(name: &str, path: &std::ffi::OsStr, clock: &dyn Fn() -> Instant) -> Built {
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
    let began = clock();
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
    let took = began.elapsed();
    assert!(
        made.status.success(),
        "examples/make of the Sudoku alone: {made:?}"
    );
    Built {
        stores,
        home,
        release,
        took,
        traced: String::from_utf8(made.stderr).unwrap(),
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
            "site",
            "--store",
            "sudoku",
            "--view",
            "sudoku/view",
        ],
    );
    let framed = records(&std::fs::read(built.stores.join("site").join("sudoku.log")).unwrap());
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

fn decided(
    built: &Built,
    texts: &BTreeMap<String, Vec<u8>>,
    premises: &BTreeSet<String>,
    conclusion: &str,
    clock: &dyn Fn() -> Instant,
) -> (Option<i32>, Duration) {
    let record = |head: &str, claim: &str| -> Vec<u8> {
        let bytes = &texts[claim];
        [format!("{head} {}\n", bytes.len()).into_bytes(), bytes.clone()].concat()
    };
    let context: Vec<u8> = premises
        .iter()
        .flat_map(|premise| record("premise", premise))
        .chain(record("conclusion", conclusion))
        .collect();
    let began = clock();
    let mut child = Command::new(built.release.join("smt-decides"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), &context).unwrap();
    let ended = child.wait_with_output().unwrap();
    (ended.status.code(), began.elapsed())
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
fn the_sudoku_builds_from_its_text_in_under_a_minute_and_smt_decides_proves_each_step_in_under_a_second()
 {
    let text = std::fs::read_to_string("../examples/sudoku/claims").unwrap();
    let heads: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert_eq!(
        (
            heads.iter().filter(|head| **head == "statement").count(),
            heads.iter().filter(|head| **head == "premises").count(),
        ),
        (36, 0),
        "the text states the rule, the 34 cells that the puzzle prints, and the goal, and no \
         claim with premises"
    );
    let path = std::env::var_os("PATH").unwrap();
    let clock: &dyn Fn() -> Instant = &Instant::now;
    let built = built("praxis-sudoku-timed", &path, clock);
    let log = logged(&built);
    let labels = labels(&log);
    let texts = texts(&log);
    let steps = steps(&log);
    let timed: Vec<(String, usize, Duration)> = steps
        .iter()
        .map(|step| {
            let (code, took) = decided(&built, &texts, &step.premises, &step.conclusion, clock);
            assert_eq!(code, Some(0), "smt-decides proves {}", step.label);
            (step.label.clone(), step.premises.len(), took)
        })
        .collect();
    let first = steps
        .first()
        .unwrap_or_else(|| panic!("the Sudoku's build writes no step: {}", built.traced));
    first.premises.iter().for_each(|left| {
        let fewer: BTreeSet<String> = first
            .premises
            .iter()
            .filter(|premise| *premise != left)
            .cloned()
            .collect();
        assert_eq!(
            decided(&built, &texts, &fewer, &first.conclusion, clock).0,
            Some(1),
            "smt-decides does not prove {} without {}: the premises of a step are minimal",
            first.label,
            labels[left]
        );
    });
    let goals = praxis(
        &built,
        &["query", "--store", "sudoku", "--view", "sudoku/view", "goals"],
    );
    let waiting = praxis(
        &built,
        &[
            "query",
            "--store",
            "sudoku",
            "--view",
            "sudoku/view",
            "(minus goals accepted)",
        ],
    );
    let slowest = timed
        .iter()
        .map(|(_, _, took)| *took)
        .max()
        .unwrap_or_default();
    let figures = format!(
        "examples/make built the Sudoku alone in {:.1} s, and the slowest run of smt-decides \
         took {:.3} s\nsteps, premises: {}\nsteps, smt-decides ms: {}\n{}",
        built.took.as_secs_f64(),
        slowest.as_secs_f64(),
        timed
            .iter()
            .map(|(_, count, _)| count.to_string())
            .collect::<Vec<String>>()
            .join(" "),
        timed
            .iter()
            .map(|(_, _, took)| format!("{:.0}", took.as_secs_f64() * 1000.0))
            .collect::<Vec<String>>()
            .join(" "),
        built.traced,
    );
    assert!(
        goals.starts_with("px-36 ")
            && waiting.is_empty()
            && built.traced.contains("solved: the goal px-36 is accepted"),
        "the goal px-36 is accepted at the end of the build: {goals}{waiting}{}",
        built.traced
    );
    assert!(
        slowest < Duration::from_secs(1) && built.took < Duration::from_secs(60),
        "{figures}"
    );
}

#[test]
fn the_sudoku_builds_the_same_log_claim_for_claim_on_two_builds() {
    let path = std::env::var_os("PATH").unwrap();
    let clock: &dyn Fn() -> Instant = &Instant::now;
    let first = logged(&built("praxis-sudoku-first", &path, clock));
    let second = logged(&built("praxis-sudoku-second", &path, clock));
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
    assert_eq!(
        (first.claims.len(), first.actions.len()),
        (131, 214),
        "the build writes 131 claims and 214 actions"
    );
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
    let path = std::env::var_os("PATH").unwrap();
    let clock: &dyn Fn() -> Instant = &Instant::now;
    let built = built("praxis-sudoku-order", &path, clock);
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
        .unwrap_or_else(|| panic!("the build deduces no cell: {}", built.traced));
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
        (digits.len(), printed.len(), shown),
        (81, 34, &printed | &deduced),
        "at position {middle} the board draws the 34 printed cells and the {} cells deduced so \
         far, and no other cell: {board}",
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
