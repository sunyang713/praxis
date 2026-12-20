use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

const STORES: [&str; 18] = [
    "constitution",
    "decision",
    "dinner",
    "drone",
    "drone-2",
    "fleet",
    "fleet-2",
    "music",
    "picnic",
    "schools",
    "schools-2",
    "spreadsheet",
    "spreadsheet-2",
    "sudoku",
    "sudoku-2",
    "tracker",
    "tracker-2",
    "wardrobe",
];

const PUZZLES: [&str; 2] = ["sudoku", "sudoku-2"];

const TRACKERS: [&str; 2] = ["tracker", "tracker-2"];

const FLEETS: [&str; 2] = ["fleet", "fleet-2"];

const SHEETS: [&str; 2] = ["spreadsheet", "spreadsheet-2"];

const SCHOOLS: [&str; 2] = ["schools", "schools-2"];

const DRONES: [&str; 2] = ["drone", "drone-2"];

const READY: &str = "(minus (union (minus * (union (image (converse premise) *) (image conclusion \
                     (minus * aside)))) (image conclusion (minus (image (converse premise) *) \
                     (union (image (converse premise) (minus * accepted)) (union aside (image \
                     (converse reject) (image reject *))))))) (union accepted (union aside (image \
                     (converse reject) (image reject *)))))";

fn opened(store: &str) -> &'static str {
    [
        (PUZZLES, "deduction"),
        (TRACKERS, "approach"),
        (FLEETS, "dispatch"),
        (SHEETS, "river"),
        (SCHOOLS, "terrain"),
        (DRONES, "airframe"),
    ]
        .iter()
        .find(|(stores, _)| stores.contains(&store))
        .map_or("", |(_, view)| view)
}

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

fn ran(scratch: &Scratch, program: &str, args: &[&str]) -> Output {
    Command::new(scratch.release.join(program))
        .args(args)
        .current_dir(&scratch.home)
        .env("HOME", &scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap()
}

fn files(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .unwrap()
        .filter_map(Result::ok)
        .flat_map(|entry| {
            if entry.path().is_dir() {
                files(&entry.path())
            } else {
                vec![entry.path()]
            }
        })
        .collect()
}

fn examples(made: &Scratch) {
    let tmp = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let inputs: String = ssh_key::HashAlg::Sha256
        .digest(
            &[Path::new("../examples"), Path::new("../sample")]
                .iter()
                .flat_map(|folder| files(folder))
                .chain(
                    ["praxis", "smt-decides", "sudoku", "recalculate", "wardrobe"]
                        .map(|program| made.release.join(program)),
                )
                .collect::<BTreeSet<PathBuf>>()
                .iter()
                .flat_map(|file| {
                    file.to_string_lossy()
                        .bytes()
                        .chain(ssh_key::HashAlg::Sha256.digest(&std::fs::read(file).unwrap()))
                        .collect::<Vec<u8>>()
                })
                .collect::<Vec<u8>>(),
        )
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let lock = std::fs::File::create(tmp.join("praxis-wui-examples.lock")).unwrap();
    lock.lock().unwrap();
    let shared = tmp.join("praxis-wui-examples");
    let marker = shared.join(".inputs");
    (std::fs::read_to_string(&marker).ok().as_deref() != Some(inputs.as_str())).then(|| {
        let built = scratch("praxis-wui-examples", &made.path);
        let wrote = Command::new(std::fs::canonicalize("../examples/make").unwrap())
            .arg(&built.home)
            .current_dir(&built.home)
            .env("HOME", &built.home)
            .env("PATH", &built.path)
            .output()
            .unwrap();
        assert!(wrote.status.success(), "examples/make: {wrote:?}");
        std::fs::write(&marker, &inputs).unwrap();
    });
    std::fs::read_dir(&shared)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .for_each(|entry| {
            std::os::unix::fs::symlink(entry.path(), made.home.join(entry.file_name())).unwrap();
        });
}

fn drawn(made: &Scratch, store: &str, address: &str, more: &[&str]) -> String {
    let view = format!("{store}/view");
    let args = [
        &["wui", "--store", store, "--view", &view, "--scene", address],
        more,
    ]
    .concat();
    let printed = ran(made, "praxis", &args);
    assert!(
        printed.status.success(),
        "--store {store} --scene {address} {more:?}: {printed:?}"
    );
    String::from_utf8(printed.stdout).unwrap()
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

fn marks(text: &str, word: &str) -> Vec<(String, String)> {
    items(text, &format!("mark {word} "))
        .iter()
        .map(|line| {
            let rest = line.strip_prefix(&format!("mark {word} ")).unwrap();
            let (name, said) = rest.split_once(' ').unwrap_or((rest, ""));
            (name.to_owned(), said.to_owned())
        })
        .collect()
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

fn worded<'a>(scene: &'a str, toggle: &str) -> [&'a str; 3] {
    let under = subtree(scene, toggle);
    let said = |head: &str| -> &'a str {
        under
            .iter()
            .map(|line| line.trim_start())
            .find(|line| line.starts_with(head))
            .map_or("", |line| part(line, " text=\"", '"'))
    };
    [said("span.held "), said("span.called "), said("span.deed ")]
}

fn first<'a>(scene: &'a str, head: &str) -> &'a str {
    items(scene, head)
        .first()
        .copied()
        .unwrap_or_else(|| panic!("the scene has no {head}: {scene}"))
}

fn children<'a>(scene: &'a str, head: &str) -> Vec<&'a str> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let from: Vec<&str> = scene
        .lines()
        .skip_while(|line| !line.trim_start().starts_with(head))
        .collect();
    from.split_first().map_or_else(Vec::new, |(parent, rest)| {
        rest.iter()
            .take_while(|line| depth(line) > depth(parent))
            .filter(|line| depth(line) == depth(parent) + 2)
            .map(|line| line.trim_start())
            .collect()
    })
}

fn nodes<'a>(scene: &'a str, class: &str) -> Vec<&'a str> {
    items(scene, "button.node")
        .into_iter()
        .filter(|line| classes(line).contains(&class))
        .collect()
}

fn camera(scene: &str) -> [f64; 3] {
    let line = first(scene, "camera ");
    let numbers: Vec<f64> = line
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .filter_map(|word| word.parse().ok())
        .collect();
    match numbers.as_slice() {
        [left, top, scale] => [*left, *top, *scale],
        _ => panic!("{line} names no translation and scale"),
    }
}

fn place(line: &str) -> [f64; 4] {
    let numbers: Vec<f64> = line
        .rsplit_once(" at=")
        .map_or("", |(_, at)| at)
        .split(',')
        .filter_map(|number| number.parse().ok())
        .collect();
    match numbers.as_slice() {
        [x, y, wide, high] => [*x, *y, *wide, *high],
        _ => panic!("{line} names no place"),
    }
}

fn sheet(made: &Scratch, store: &str) -> String {
    let view = format!("{store}/view");
    let wrote = ran(
        made,
        "praxis",
        &["wui", "--site", "site", "--store", store, "--view", &view],
    );
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    std::fs::read_to_string(made.home.join("site").join("index.html")).unwrap()
}

fn texted(page: &str) -> f64 {
    page.split_once(".stage .node, .stage .node * { font-size: ")
        .and_then(|(_, rest)| rest.split_once("px"))
        .and_then(|(size, _)| size.parse().ok())
        .unwrap_or_else(|| panic!("the page sets no size of a node's text: {page}"))
}

fn rule<'a>(page: &'a str, selector: &str) -> &'a str {
    page.split_once(&format!("\n{selector} {{"))
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body)
}

fn counted(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

fn signs(scene: &str) -> Vec<(String, String, bool, String)> {
    scene
        .lines()
        .map(str::trim_start)
        .fold((String::new(), Vec::new()), |(node, found), line| {
            let sign = line.starts_with("span.sign.").then(|| {
                let title = part(line, " title=\"", '"');
                (
                    part(title, "by the machine ", ' ').to_owned(),
                    part(title, " under the key ", ';').to_owned(),
                    classes(line).contains(&"proved"),
                    node.clone(),
                )
            });
            (
                if line.starts_with("button.node") {
                    part(line, " key=", ' ').to_owned()
                } else {
                    node
                },
                found.into_iter().chain(sign).collect(),
            )
        })
        .1
}

fn subtree<'a>(scene: &'a str, head: &str) -> Vec<&'a str> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let from: Vec<&str> = scene
        .lines()
        .skip_while(|line| !line.trim_start().starts_with(head))
        .collect();
    from.split_first().map_or_else(Vec::new, |(parent, rest)| {
        rest.iter()
            .take_while(|line| depth(line) > depth(parent))
            .copied()
            .collect()
    })
}

fn outside<'a>(lines: &[&'a str], roots: &[&str]) -> Vec<&'a str> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    lines
        .iter()
        .copied()
        .fold(
            (None, Vec::new()),
            |(skipping, kept): (Option<usize>, Vec<&'a str>), line| match skipping {
                Some(at) if depth(line) > at => (Some(at), kept),
                _ if roots.iter().any(|root| line.trim_start().starts_with(root)) => {
                    (Some(depth(line)), kept)
                }
                _ => (None, kept.into_iter().chain([line.trim_start()]).collect()),
            },
        )
        .1
}

fn hashes(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| {
            (word.len() == 8 || word.len() == 64)
                && word
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        })
        .collect()
}

fn numbers(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|word| {
            word.strip_prefix("px-").is_some_and(|number| {
                !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
            })
        })
        .collect()
}

#[test]
fn the_manual_of_praxis_wui_names_the_application_and_what_a_deployment_supplies() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let ran = Command::new(target.join("release").join("praxis"))
        .args(["help", "wui"])
        .output()
        .unwrap();
    assert!(ran.status.success(), "praxis help wui: {ran:?}");
    let text = String::from_utf8(ran.stdout)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    [
        "usage: praxis wui [--store DIR]... [--view NAME|FILE]... [--key FILE] [--port PORT] \
         [--site DIR] [--scene ADDRESS [--from ADDRESS] [--probe CHANGE] [--room WIDTHxHEIGHT]] \
         [--measure]",
        "computes every view in the browser from the store's log and the view's file",
        "The application verifies no signature",
        "The whole state of the page is the query of its address",
        "is a what-if, and writes no file",
        "one tick for each action",
        "With --site DIR",
        "all at the top level of DIR",
        "With --scene ADDRESS",
        "With --room WIDTHxHEIGHT",
        "With --measure",
    ]
    .iter()
    .for_each(|words| assert!(text.contains(words), "{words:?} is not in: {text}"));
}

#[test]
fn the_scene_of_each_example_store_draws_at_three_positions_in_both_orders() {
    let made = scratch("praxis-wui-scenes", &std::env::var_os("PATH").unwrap());
    examples(&made);
    STORES.iter().for_each(|store| {
        let whole = drawn(&made, store, &format!("store={store}"), &[]);
        let logged: Vec<&str> = items(&whole, "button.tick")
            .iter()
            .map(|tick| part(tick, " key=", ' '))
            .collect();
        let total = logged.len();
        assert!(total > 2, "{store} has {total} actions: {whole}");
        ["", "&order=derivation"].iter().for_each(|order| {
            [1, total / 2, total].iter().for_each(|at| {
                let address = format!("store={store}&at={at}{order}");
                let scene = drawn(&made, store, &address, &[]);
                let ticks = items(&scene, "button.tick");
                let view = opened(store);
                let own = !items(&scene, &format!("section.surface.own.{view}")).is_empty();
                let hood = !items(&scene, "section.surface.hood").is_empty();
                assert_eq!(
                    scene.lines().next(),
                    Some(format!("address ?{address}").as_str()),
                    "the scene names its address"
                );
                assert_eq!(
                    ticks
                        .iter()
                        .map(|tick| part(tick, " key=", ' '))
                        .collect::<BTreeSet<&str>>(),
                    logged.iter().copied().collect::<BTreeSet<&str>>(),
                    "{address}: the timeline has one tick for each action in either order"
                );
                assert_eq!(
                    (
                        ticks.len(),
                        ticks
                            .iter()
                            .filter(|tick| classes(tick).contains(&"past"))
                            .count(),
                        ticks
                            .iter()
                            .filter(|tick| classes(tick).contains(&"now"))
                            .count(),
                    ),
                    (total, *at, 1),
                    "{address}: the ticks up to the position are past, and one is now"
                );
                assert_eq!(
                    (own, hood),
                    (!view.is_empty(), view.is_empty()),
                    "{address}: a store opens on its own view where one applies, and on the \
                     hood otherwise"
                );
                assert!(
                    !items(&scene, "select.stores").is_empty()
                        && !items(&scene, "div.strip.trust").is_empty()
                        && !items(&scene, "div.strip.aside").is_empty()
                        && !items(&scene, "div.strip.goal").is_empty()
                        && !items(&scene, "input.ask").is_empty()
                        && !items(&scene, "button.sequence").is_empty(),
                    "{address}: every control is in every scene: {scene}"
                );
            });
        });
    });
}

#[test]
fn a_view_is_offered_only_where_it_applies_and_the_hood_is_under_every_store() {
    let made = scratch("praxis-wui-views", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let grid = drawn(&made, "sudoku", "store=sudoku", &[]);
    let lifted = drawn(&made, "sudoku", "store=sudoku&at=30&focus=px-23&hood=1", &[]);
    let picnic = drawn(&made, "picnic", "store=picnic&view=deduction", &[]);
    let asked = drawn(
        &made,
        "sudoku",
        "store=sudoku&q=(image%20cell%20%22px-23%22)",
        &[],
    );
    assert_eq!(
        (
            items(&grid, "div.cell").len(),
            items(&grid, "button.digit").len()
        ),
        (81, 81),
        "the deduction draws 81 cells and the 81 statements of a cell: {grid}"
    );
    assert!(
        items(&grid, "button.lift")
            .iter()
            .all(|lift| lift.contains(" to=?store=sudoku&hood=1")),
        "the Sudoku's scene offers the hood"
    );
    assert!(
        items(&lifted, "section.surface.own").is_empty()
            && items(&lifted, "button.node").len() == 131
            && !items(&lifted, "aside.pane").is_empty()
            && lifted.starts_with("address ?store=sudoku&at=30&focus=px-23&hood=1\n")
            && items(&lifted, "button.lift")
                .iter()
                .all(|lift| lift.contains(" to=?store=sudoku&at=30&focus=px-23 ")
                    || lift.ends_with(" to=?store=sudoku&at=30&focus=px-23")),
        "the hood draws every claim, keeps the position and the focus, and lowers to the \
         same state: {lifted}"
    );
    assert!(
        items(&picnic, "section.surface.own").is_empty()
            && !items(&picnic, "section.surface.hood").is_empty()
            && items(&picnic, "button.lift")
                .iter()
                .all(|lift| !lift.contains(" to=")),
        "a store with no cells has no deduction, opens on the hood, and offers no other view: \
         {picnic}"
    );
    assert!(
        items(&asked, "span.value")
            .iter()
            .any(|value| value.contains("text=\"3\""))
            && items(&asked, "button.tick")
                .iter()
                .any(|tick| classes(tick).contains(&"hit"))
            && items(&asked, "button.tick")
                .iter()
                .any(|tick| !classes(tick).contains(&"hit")),
        "a query lists its answer by the kit's relations and marks the positions at which \
         the answer is not empty: {asked}"
    );
}

#[test]
fn the_logic_kit_relates_each_smt_lib_statement_by_the_rules_of_its_page() {
    let made = scratch("praxis-logic-kit", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    [
        "; The deploy has 2 approvals.\n(declare-const approvals Int)\n(assert (= approvals 2))",
        "; A deploy with 2 approvals or more ships.\n(declare-const approvals Int)\n\
         (declare-const ships Bool)\n(assert (=> (>= approvals 2) ships))",
        ";; Queue A holds 7 jobs.\n(declare-fun |queue length| (String) Int)\n\
         (assert (= (|queue length| \"A\") 7))",
        "(declare-fun f (Int) Int)\n(assert (= (f 1) 2))",
        "; f-1 is 5.\n(declare-const f-1 Int)\n(assert (= f-1 5))",
        "; g is the identity.\n(declare-fun g (Int) Int)\n(declare-const x Int)\n\
         (assert (forall ((x Int)) (= (g x) x)))",
        "; uses is 3.\n(declare-const uses Int)\n(assert (= uses 3))",
        "The deploy ships.",
        "; The parent of each person is Ada Lovelace, and y is above 0.\n\
         (declare-sort Person 0)\n(declare-fun parent (Person) Person)\n\
         (declare-const |Ada Lovelace| Person)\n(declare-const x Int)\n(declare-const y Int)\n\
         (assert (forall ((x Person)) (= (parent x) |Ada Lovelace|)))\n\
         (assert (let ((z y)) (> z 0)))",
    ]
    .iter()
    .for_each(|statement| {
        let wrote = ran(&made, "praxis", &["claim", "--", statement]);
        assert!(wrote.status.success(), "praxis claim: {wrote:?}");
    });
    let listed = |query: &str| {
        let address = format!("q={}", query.replace(' ', "%20").replace('"', "%22"));
        let printed = ran(&made, "praxis", &["wui", "--scene", &address]);
        assert!(printed.status.success(), "--scene {address}: {printed:?}");
        String::from_utf8(printed.stdout).unwrap()
    };
    let rows: [(&str, &[&str], &[&str]); 14] = [
        ("(image declares \"px-2\")", &[], &["approvals", "ships"]),
        ("(image (converse uses) \"approvals\")", &["px-1", "px-2"], &[]),
        ("(image approvals \"px-1\")", &[], &["2"]),
        (
            "(image reading *)",
            &[],
            &[
                "The deploy has 2 approvals.",
                "A deploy with 2 approvals or more ships.",
                "Queue A holds 7 jobs.",
                "f-1 is 5.",
                "g is the identity.",
                "uses is 3.",
                "The parent of each person is Ada Lovelace, and y is above 0.",
            ],
        ),
        ("(image declares \"px-3\")", &[], &["queue length"]),
        ("(image (converse uses) \"queue length\")", &["px-3"], &[]),
        ("(image f \"px-4\")", &[], &["2"]),
        ("(image (converse uses) \"f-1\")", &["px-5"], &[]),
        ("(image declares \"px-6\")", &[], &["g", "x"]),
        ("(image uses \"px-6\")", &[], &["g"]),
        ("(image uses \"px-7\")", &[], &["uses"]),
        ("(image declares \"px-8\")", &[], &[]),
        (
            "(image declares \"px-9\")",
            &[],
            &["Ada Lovelace", "Person", "parent", "x", "y"],
        ),
        (
            "(image uses \"px-9\")",
            &[],
            &["Ada Lovelace", "Person", "parent", "y"],
        ),
    ];
    rows.iter().for_each(|(query, claims, values)| {
        let scene = listed(query);
        assert_eq!(
            (
                items(&scene, "button.claim")
                    .iter()
                    .map(|row| part(row, " key=", ' ').to_owned())
                    .collect::<BTreeSet<String>>(),
                items(&scene, "span.value")
                    .iter()
                    .map(|row| part(row, " text=\"", '"').to_owned())
                    .collect::<BTreeSet<String>>(),
            ),
            (
                claims.iter().map(|claim| (*claim).to_owned()).collect(),
                values.iter().map(|value| (*value).to_owned()).collect(),
            ),
            "the query {query} gives what docs/36-logic-kit.md states: {scene}"
        );
    });
    ["f-1", "g"].iter().for_each(|name| {
        let scene = listed(&format!("(image {name} *)"));
        assert!(
            scene.contains(&format!("no relation is named {name}")),
            "the logic kit gives no relation {name}: {scene}"
        );
    });
}

#[test]
fn the_marks_of_a_change_of_position_are_the_diff_of_the_core() {
    let made = scratch("praxis-wui-marks", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let counted: usize = STORES
        .iter()
        .map(|store| {
            let view = format!("{store}/view");
            let whole = drawn(&made, store, &format!("store={store}"), &[]);
            let actions: Vec<&str> = items(&whole, "button.tick")
                .iter()
                .map(|tick| part(tick, " key=", ' '))
                .collect();
            let (early, late) = (actions.len() / 3 + 1, actions.len());
            let lost: BTreeSet<String> = {
                let printed = ran(
                    &made,
                    "praxis",
                    &[
                        "diff",
                        "--store",
                        store,
                        "--view",
                        &view,
                        actions[late - 1],
                        actions[early - 1],
                    ],
                );
                let text = String::from_utf8(printed.stdout).unwrap();
                let lines: Vec<&str> = text.lines().collect();
                lines
                    .iter()
                    .zip(lines.iter().skip(1))
                    .filter(|(_, next)| **next == "  no longer derived")
                    .map(|(head, _)| (*head).to_owned())
                    .collect()
            };
            let (back, forth) = (format!("store={store}&at={early}"), format!("store={store}"));
            let stopped = marks(
                &drawn(&made, store, &back, &["--from", &forth]),
                "stopped-accepted",
            );
            let forward = drawn(&made, store, &forth, &["--from", &back]);
            let became = marks(&forward, "became-accepted");
            let entered = marks(&forward, "entered-contradiction");
            let broken: BTreeSet<String> = {
                let printed = ran(
                    &made,
                    "praxis",
                    &[
                        "diff",
                        "--store",
                        store,
                        "--view",
                        &view,
                        actions[early - 1],
                        actions[late - 1],
                    ],
                );
                let text = String::from_utf8(printed.stdout).unwrap();
                let lines: Vec<&str> = text.lines().collect();
                lines
                    .iter()
                    .zip(lines.iter().skip(1))
                    .filter(|(_, next)| next.starts_with("  cannot stand with: "))
                    .map(|(head, _)| (*head).to_owned())
                    .collect()
            };
            let named = |marked: &[(String, String)]| -> BTreeSet<String> {
                marked
                    .iter()
                    .map(|(name, said)| {
                        if said.is_empty() {
                            name.clone()
                        } else {
                            said.clone()
                        }
                    })
                    .collect()
            };
            assert_eq!(
                named(&stopped),
                lost,
                "{store}: the claims marked stopped-accepted from the end back to position \
                 {early} are those that praxis diff lists as no longer derived"
            );
            assert_eq!(
                &named(&became) | &named(&entered),
                &lost | &named(&entered),
                "{store}: from position {early} to the end, each claim of the diff in the \
                 other direction is marked became-accepted, or entered-contradiction where it \
                 is also a premise of a new contradiction"
            );
            assert!(
                named(&became).is_subset(&lost) && broken.is_subset(&named(&entered)),
                "{store}: no other claim is marked became-accepted, and each premise that \
                 praxis diff lists as newly in a contradiction, {broken:?}, is marked \
                 entered-contradiction: {entered:?}"
            );
            lost.len()
        })
        .sum();
    assert!(counted > 20, "the example stores accept {counted} claims after a third of their logs");
}

#[test]
fn a_probe_is_the_marks_of_the_change_made() {
    let made = scratch("praxis-wui-probe", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let address = "store=sudoku&focus=px-2";
    let scene = drawn(&made, "sudoku", address, &[]);
    let probes: Vec<(&str, &str)> = items(&scene, "button.switch")
        .iter()
        .filter(|line| line.contains(" probe=\""))
        .map(|line| (part(line, " probe=\"", '"'), part(line, " to=?", ' ')))
        .collect();
    let trusted = |kind: &str| {
        items(&scene, &format!("button.switch.{kind}"))
            .iter()
            .filter(|line| part(line, " probe=\"", '"').starts_with("trust "))
            .count()
    };
    assert!(
        trusted("machine") == 2
            && trusted("key") == 2
            && probes.iter().any(|(change, _)| *change == "aside px-2")
            && probes.iter().any(|(change, _)| *change == "goal px-2"),
        "the scene offers a probe for each machine, each key, and the claim in focus: {probes:?}"
    );
    let changed: usize = probes
        .iter()
        .map(|(change, to)| {
            let probed = drawn(&made, "sudoku", address, &["--probe", change]);
            let after = drawn(&made, "sudoku", to, &["--from", address]);
            let lines = |text: &str| -> BTreeSet<String> {
                items(text, "mark ").iter().map(|line| (*line).to_owned()).collect()
            };
            assert_eq!(
                lines(&probed),
                lines(&after),
                "the probe of {change} is the marks of the scene at {to} from {address}"
            );
            assert!(
                after.starts_with(&format!("address ?{to}\n")),
                "the control of {change} leads to an address that the scene keeps"
            );
            assert!(
                !items(&probed, "summary ").is_empty(),
                "the probe of {change} has its summary: {probed}"
            );
            lines(&probed).len()
        })
        .sum();
    assert!(changed > 20, "the probes of the Sudoku mark {changed} claims");
}

#[test]
fn an_address_round_trips_through_the_scene() {
    let made = scratch("praxis-wui-address", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let full = "store=picnic&view=grid&at=3&order=derivation&add=key:aa&drop=machine:bb\
                &aside=px-2&restore=px-3&goal=px-1&ungoal=px-4&focus=px-2\
                &q=(match%20%22rain%22)&hood=1";
    let loose = "hood=1&unknown=1&at=3&store=picnic&q=rain+falls";
    let first = drawn(&made, "picnic", full, &[]);
    let second = drawn(&made, "picnic", loose, &[]);
    assert_eq!(
        first.lines().next(),
        Some(format!("address ?{full}").as_str()),
        "an address in the order of its parts is kept as it is"
    );
    assert_eq!(
        second.lines().next(),
        Some("address ?store=picnic&at=3&q=rain%20falls&hood=1"),
        "an address is read whatever the order of its parts, and names no other state"
    );
    assert_eq!(
        drawn(&made, "picnic", "store=picnic&at=3&q=rain%20falls&hood=1", &[]),
        second,
        "the address that a scene names draws the same scene"
    );
}

#[test]
fn the_site_folder_holds_the_application_and_one_log_and_one_view_file_for_each_store() {
    let made = scratch("praxis-wui-site", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let unnamed = ran(&made, "praxis", &["wui", "--site", "site", "--store", "picnic"]);
    assert_eq!(unnamed.status.code(), Some(1), "{unnamed:?}");
    assert!(
        String::from_utf8(unnamed.stderr)
            .unwrap()
            .contains("--site: name the file of the view"),
        "the command writes no site without the file of a view"
    );
    let write = || {
        ran(
            &made,
            "praxis",
            &[
                "wui", "--site", "site", "--store", "picnic", "--view", "picnic/view", "--store",
                "sudoku", "--view", "sudoku/view",
            ],
        )
    };
    let wrote = write();
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let site = made.home.join("site");
    let held = || -> BTreeSet<String> {
        std::fs::read_dir(&site)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                assert!(entry.path().is_file(), "{:?} is no file", entry.path());
                entry.file_name().to_string_lossy().into_owned()
            })
            .collect()
    };
    let expected: BTreeSet<String> = [
        "index.html",
        "praxis_islands.js",
        "praxis_islands_bg.wasm",
        "stores",
        "picnic.log",
        "picnic.view",
        "sudoku.log",
        "sudoku.view",
    ]
    .iter()
    .map(|name| (*name).to_owned())
    .collect();
    assert_eq!(held(), expected, "the site's folder holds these files alone");
    assert_eq!(
        std::fs::read_to_string(site.join("stores")).unwrap(),
        "picnic\nsudoku\n"
    );
    let lines = |file: PathBuf| -> BTreeSet<String> {
        std::fs::read_to_string(file)
            .unwrap()
            .lines()
            .filter(|line| !line.starts_with("order "))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        lines(site.join("sudoku.view")),
        lines(made.home.join("sudoku").join("view")),
        "the view's file of the site has the lines of the view's file"
    );
    let stream = std::fs::read(site.join("sudoku.log")).unwrap();
    let framed = records(&stream);
    let scene = drawn(&made, "sudoku", "store=sudoku", &[]);
    assert_eq!(
        framed.iter().map(|(_, bytes)| bytes.len()).sum::<usize>()
            + framed
                .iter()
                .map(|(head, bytes)| format!("{head} {}\n", bytes.len()).len())
                .sum::<usize>(),
        stream.len(),
        "the log is records of a head, a length, a newline, and that many bytes"
    );
    assert_eq!(
        (
            framed.iter().filter(|(head, _)| head == "claim").count(),
            framed.iter().filter(|(head, _)| head == "action").count(),
        ),
        (131, items(&scene, "button.tick").len()),
        "the log holds each claim once and each action once"
    );
    assert!(
        framed.iter().all(|(head, bytes)| head == "claim"
            || String::from_utf8_lossy(bytes).contains("\nsignature ")),
        "an action's record is its encoding with its signature"
    );
    let index = std::fs::read_to_string(site.join("index.html")).unwrap();
    assert!(
        index.contains("./praxis_islands.js")
            && !index.contains("sudoku.log")
            && !index.contains("picnic"),
        "the application's page loads the application and names no store"
    );
    assert!(
        std::fs::read(site.join("praxis_islands_bg.wasm"))
            .unwrap()
            .starts_with(b"\0asm"),
        "the application's module is WebAssembly"
    );
    assert!(write().status.success(), "a second run replaces the site");
    assert_eq!(held(), expected);
    std::fs::write(site.join("notes.txt"), "mine").unwrap();
    let refused = write();
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8(refused.stderr)
            .unwrap()
            .contains("which praxis wui did not write"),
        "the command replaces no folder that holds another's file"
    );
}

#[test]
fn an_action_appended_to_a_served_store_reaches_the_stream() {
    let made = scratch("praxis-wui-live", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    assert!(
        ran(&made, "praxis", &["claim", "Deploys run only on weekdays"])
            .status
            .success()
    );
    std::fs::write(made.home.join("view"), "").unwrap();
    assert!(
        ran(
            &made,
            "praxis",
            &["trust", "--view", "./view", ".ssh/id_ed25519.pub"]
        )
        .status
        .success()
    );
    let get = |target: &str| -> (Child, UnixStream) {
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        let served = Command::new(made.release.join("praxis"))
            .args(["wui", "--store", ".", "--view", "./view"])
            .current_dir(&made.home)
            .env("HOME", &made.home)
            .env("PATH", &made.path)
            .stdin(Stdio::from(OwnedFd::from(theirs)))
            .spawn()
            .unwrap();
        ours.set_read_timeout(Some(Duration::from_secs(60)))
            .unwrap();
        write!(ours, "GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        (served, ours)
    };
    let body = |target: &str| -> Vec<u8> {
        let mut bytes = Vec::new();
        let (mut answered, mut stream) = get(target);
        stream.read_to_end(&mut bytes).unwrap();
        answered.wait().unwrap();
        let end = bytes
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .unwrap();
        assert!(
            bytes.starts_with(b"HTTP/1.1 200 OK"),
            "{target}: {}",
            String::from_utf8_lossy(&bytes)
        );
        bytes[end + 4..].to_vec()
    };
    let stores = String::from_utf8(body("/stores")).unwrap();
    let before = body("/praxis-wui-live.log");
    let view = String::from_utf8(body("/praxis-wui-live.view")).unwrap();
    let page = String::from_utf8(body("/")).unwrap();
    let module = body("/praxis_islands_bg.wasm");
    let (mut served, listening) = get(&format!(
        "/events?store=praxis-wui-live&after={}",
        before.len()
    ));
    let events = BufReader::new(listening);
    assert!(
        ran(&made, "praxis", &["claim", "Each deploy has two approvals"])
            .status
            .success()
    );
    let data = events
        .lines()
        .map(Result::unwrap)
        .find(|line| line.starts_with("data: "))
        .unwrap();
    let after = body("/praxis-wui-live.log");
    served.kill().unwrap();
    served.wait().unwrap();
    let (offset, hex) = data
        .strip_prefix("data: ")
        .unwrap()
        .split_once(' ')
        .unwrap();
    let more: Vec<u8> = (0..hex.len() / 2)
        .map(|at| u8::from_str_radix(&hex[2 * at..2 * at + 2], 16).unwrap())
        .collect();
    assert_eq!(stores, "praxis-wui-live\n", "the served list names the store");
    assert!(
        view.starts_with("key ") && page.contains("./praxis_islands.js"),
        "the command serves the view's file and the application's page"
    );
    assert!(
        module.starts_with(b"\0asm"),
        "the command serves the application's module"
    );
    assert_eq!(
        offset,
        before.len().to_string(),
        "an event names the place in the log's stream at which its bytes begin"
    );
    assert_eq!(
        [before.as_slice(), more.as_slice()].concat(),
        after,
        "the bytes of the event are those that the log gained"
    );
    assert_eq!(
        records(&more)
            .iter()
            .map(|(head, bytes)| (head.as_str(), String::from_utf8_lossy(bytes).into_owned()))
            .map(|(head, text)| (head, text.lines().next().unwrap_or_default().to_owned()))
            .collect::<Vec<_>>()
            .first(),
        Some(&("claim", "Each deploy has two approvals".to_owned())),
        "the event carries the claim, then the action that adds it"
    );
    assert_eq!(
        records(&more).iter().map(|(head, _)| head.as_str()).collect::<Vec<_>>(),
        ["claim", "action"]
    );
}

#[test]
fn the_hood_opens_at_a_scale_that_draws_a_node_s_text_at_11_pixels_or_more() {
    let made = scratch("praxis-wui-camera", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let text = texted(&sheet(&made, "drone"));
    let opened = |store: &str, address: &str, (wide, high): (f64, f64)| {
        let room = format!("{wide}x{high}");
        let scene = drawn(&made, store, address, &["--room", &room]);
        (camera(&scene), place(first(&scene, "div.plane")), scene)
    };
    {
        let ([left, top, scale], [_, _, wide, high], _) =
            opened("dinner", "store=dinner", (1000.0, 580.0));
        let fitted = (scale - 1.0).abs() < 1e-9
            || (wide * scale - 920.0).abs() < 0.01
            || (high * scale - 500.0).abs() < 0.01;
        assert!(
            scale * text >= 11.0 && scale <= 1.0,
            "the dinner's hood opens at scale {scale}, which draws a node's text at {} pixels",
            scale * text
        );
        assert!(
            left >= 39.99
                && top >= 39.99
                && left + wide * scale <= 960.01
                && top + high * scale <= 540.01,
            "the dinner's graph of {wide} by {high} lies inside its stage with a margin of 40 \
             pixels, at scale {scale} from {left}, {top}"
        );
        assert!(
            fitted
                && (left + wide * scale / 2.0 - 500.0).abs() < 0.01
                && (top + high * scale / 2.0 - 290.0).abs() < 0.01,
            "the dinner's graph is fitted to its stage, up to scale 1, and centred in it"
        );
    }
    {
        let ([left, top, scale], [_, _, wide, high], scene) =
            opened("sudoku", "store=sudoku&focus=px-1&hood=1", (640.0, 580.0));
        let focused = nodes(&scene, "focus");
        let [x, y, across, down] = place(focused.first().copied().unwrap_or_default());
        assert!(
            (scale * text - 11.0).abs() < 0.001 && (wide * scale > 640.0 || high * scale > 580.0),
            "the Sudoku's graph does not fit its stage, and its hood opens at the scale that \
             draws a node's text at 11 pixels, not {}",
            scale * text
        );
        assert!(
            focused.len() == 1
                && (left + (x + across / 2.0) * scale - 320.0).abs() < 0.01
                && (top + (y + down / 2.0) * scale - 290.0).abs() < 0.01,
            "the Sudoku's hood opens centred on the claim in focus: {focused:?}"
        );
    }
    {
        let whole = drawn(&made, "sudoku", "store=sudoku&hood=1", &[]);
        let address = format!(
            "store=sudoku&at={}&hood=1",
            items(&whole, "button.tick").len() / 2
        );
        let ([left, top, scale], _, scene) = opened("sudoku", &address, (1000.0, 580.0));
        let current = nodes(&scene, "now");
        let tick = items(&scene, "button.tick")
            .into_iter()
            .find(|line| classes(line).contains(&"now"))
            .unwrap_or_default();
        let title = part(tick, " title=\"", '"');
        let claim = title.split_whitespace().nth(1);
        let [x, y, across, down] = place(current.first().copied().unwrap_or_default());
        assert_eq!(
            current
                .iter()
                .map(|line| part(line, " key=", ' '))
                .collect::<Vec<&str>>(),
            claim.into_iter().collect::<Vec<&str>>(),
            "{address}: one node is marked as the claim of the action at the position, {title}"
        );
        assert!(
            (scale * text - 11.0).abs() < 0.001
                && (left + (x + across / 2.0) * scale - 500.0).abs() < 0.01
                && (top + (y + down / 2.0) * scale - 290.0).abs() < 0.01,
            "{address}: with no claim in focus, the hood opens centred on that claim"
        );
    }
}

#[test]
fn the_rows_above_the_surface_wrap_and_keep_one_line_for_the_readout() {
    let made = scratch("praxis-wui-rows", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let page = sheet(&made, "drone");
    let fixed: Vec<&str> = page
        .lines()
        .filter(|line| line.starts_with(".rows") || line.starts_with(".strip "))
        .filter(|line| line.contains("grid-auto-rows") || line.contains(" height:"))
        .collect();
    assert!(
        rule(&page, ".strip").contains("flex-wrap: wrap") && fixed.is_empty(),
        "each row of toggles wraps onto as many lines as it needs, and no rule fixes its \
         height: {fixed:?}"
    );
    assert!(
        rule(&page, ".readout").contains("height: var(--u)")
            && rule(&page, ".readout").contains("white-space: nowrap")
            && rule(&page, ".praxis").contains("grid-template-rows: auto auto minmax(0, 1fr) auto"),
        "the line of a probe is one line of a fixed height, and the surface takes the room \
         under the rows, whatever their height"
    );
    assert!(
        rule(&page, ".trust .words").contains("flex-wrap: wrap")
            && rule(&page, ".trust .words").contains("height: var(--u)")
            && rule(&page, ".trust .words").contains("overflow: hidden")
            && rule(&page, ".trust .deed").contains("flex: none")
            && rule(&page, ".trust .called").contains("min-width: min(28ch, 100%)")
            && rule(&page, ".trust .switch.on").contains("font-weight: 400"),
        "a toggle of the trust drops its count onto a hidden line before it cuts its name, \
         cuts no name short of 28 characters, and keeps its width whether it is on or off"
    );
    [
        ("drone", "store=drone"),
        ("drone", "store=drone&focus=px-2"),
        ("drone", "store=drone&q=motors"),
        ("sudoku", "store=sudoku&focus=px-1"),
    ]
    .iter()
    .for_each(|(store, address)| {
        let scene = drawn(&made, store, address, &[]);
        let rows = children(&scene, "div.rows");
        assert_eq!(
            rows.iter()
                .map(|line| line.split_whitespace().next().unwrap_or_default())
                .collect::<Vec<&str>>()
                .join(" "),
            "div.strip.trust div.strip.aside div.strip.goal p.readout",
            "{address}: the rows are the trust, the claims set aside, the goals, and the line \
             of a probe"
        );
        assert_eq!(
            rows.last().copied(),
            Some("p.readout key=readout"),
            "{address}: the scene keeps the line of a probe empty, for the renderer to fill"
        );
    });
}

#[test]
fn each_toggle_of_the_trust_names_its_machine_or_key_and_what_it_did_and_no_hash() {
    let made = scratch("praxis-wui-trust", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let scene = drawn(&made, "drone", "store=drone&hood=1", &[]);
    let signed = signs(&scene);
    let view = std::fs::read_to_string(made.home.join("drone").join("view")).unwrap();
    let names: BTreeMap<&str, &str> = view
        .lines()
        .filter(|line| line.starts_with("machine ") || line.starts_with("key "))
        .filter_map(|line| line.split_once(' '))
        .filter_map(|(_, rest)| rest.split_once(' '))
        .collect();
    let text = std::fs::read_to_string("../examples/drone/claims").unwrap();
    let given: BTreeSet<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("name "))
        .filter_map(|rest| rest.split_once(' '))
        .map(|(_, noun)| noun)
        .collect();
    let (machines, keys): (Vec<&str>, Vec<&str>) = children(&scene, "div.strip.trust")
        .into_iter()
        .filter(|line| line.starts_with("button.switch"))
        .partition(|line| classes(line).contains(&"machine"));
    machines.iter().for_each(|line| {
        let id = part(line, " probe=\"trust ", '"');
        let claims = |proved: bool| -> BTreeSet<&str> {
            signed
                .iter()
                .filter(|(machine, _, held, _)| machine == id && (*held || !proved))
                .map(|(.., claim)| claim.as_str())
                .collect()
        };
        let (ran, held) = (claims(false).len(), claims(true).len());
        let deed = match (ran, held) {
            (0, _) => "no claim".to_owned(),
            _ if ran == held => counted(held, "claim"),
            _ => format!("{held} of {}", counted(ran, "claim")),
        };
        let glyph = if classes(line).contains(&"on") {
            "■"
        } else {
            "□"
        };
        assert_eq!(
            worded(&scene, line),
            [glyph, names[id], deed.as_str()],
            "the toggle of the machine {id} names it as the drone's view file does, and what it \
             did in the drone's log"
        );
        assert!(
            part(line, " title=\"", '"').contains(id),
            "{line}: under the hood, the title holds the whole hash"
        );
    });
    let counts: Vec<usize> = keys
        .iter()
        .map(|line| {
            let id = part(line, " probe=\"trust ", '"');
            let shown = worded(&scene, line);
            let count = shown[2]
                .split_whitespace()
                .next()
                .and_then(|count| count.parse().ok())
                .unwrap_or(0);
            let glyph = if classes(line).contains(&"on") {
                "■"
            } else {
                "□"
            };
            let deed = match count {
                0 => "no action".to_owned(),
                _ => counted(count, "action"),
            };
            assert!(
                shown == [glyph, names[id], deed.as_str()]
                    && count >= signed.iter().filter(|(_, key, ..)| key == id).count()
                    && part(line, " title=\"", '"').contains(id),
                "{line}: the toggle of the key {id} names it as the drone's view file does and \
                 the count of the actions that it signed, and under the hood its title holds \
                 the whole id"
            );
            count
        })
        .collect();
    let hashed: Vec<&str> = machines
        .iter()
        .chain(&keys)
        .copied()
        .filter(|line| {
            worded(&scene, line)
                .join(" ")
                .split_whitespace()
                .any(|word| word.len() >= 8 && word.chars().all(|c| c.is_ascii_hexdigit()))
        })
        .collect();
    assert!(
        !signed.is_empty() && !machines.is_empty() && !keys.is_empty() && hashed.is_empty(),
        "the trust names each machine and each key, and these toggles show a hash: {hashed:?}"
    );
    assert_eq!(
        machines
            .iter()
            .chain(&keys)
            .map(|line| names[part(line, " probe=\"trust ", '"')])
            .collect::<BTreeSet<&str>>(),
        given,
        "each machine and each key of the drone has the name that the drone's text gives it"
    );
    assert_eq!(
        counts.iter().sum::<usize>(),
        items(&scene, "button.tick").len(),
        "the keys of the drone signed each of its actions once"
    );
}

#[test]
fn the_trust_of_the_hypotheses_gives_each_toggle_its_full_name_as_text() {
    let made = scratch("praxis-wui-full-names", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let scene = drawn(&made, "hypotheses", "store=hypotheses", &[]);
    let view = std::fs::read_to_string(made.home.join("hypotheses").join("view")).unwrap();
    let given: BTreeSet<(&str, &str, &str)> = view
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(kind, _)| ["machine", "key"].contains(kind))
        .filter_map(|(kind, rest)| rest.split_once(' ').map(|(id, name)| (kind, id, name)))
        .collect();
    let toggles: Vec<&str> = children(&scene, "div.strip.trust")
        .into_iter()
        .filter(|line| line.starts_with("button.switch"))
        .collect();
    let shown: Vec<(&str, &str, [&str; 3])> = toggles
        .iter()
        .map(|line| {
            (
                if classes(line).contains(&"machine") {
                    "machine"
                } else {
                    "key"
                },
                part(line, " probe=\"trust ", '"'),
                worded(&scene, line),
            )
        })
        .collect();
    assert!(
        given.len() >= 14
            && shown
                .iter()
                .map(|(kind, id, [_, name, _])| (*kind, *id, *name))
                .collect::<BTreeSet<(&str, &str, &str)>>()
                == given,
        "each toggle of the hypotheses' trust has the whole name that the view's file gives \
         its machine or key as its text: {shown:?} against {given:?}"
    );
    assert!(
        shown
            .windows(2)
            .all(|pair| !(pair[0].0 == "key" && pair[1].0 == "machine")),
        "the machines come first, then the keys: {shown:?}"
    );
    let unworded: Vec<&(&str, &str, [&str; 3])> = shown
        .iter()
        .filter(|(kind, _, [held, name, deed])| {
            !["■", "□"].contains(held)
                || name.contains('…')
                || !(deed.ends_with(if *kind == "machine" { "claim" } else { "action" })
                    || deed.ends_with(if *kind == "machine" { "claims" } else { "actions" }))
        })
        .collect();
    assert!(
        unworded.is_empty(),
        "each toggle has its glyph, its whole name, and after the name the count of what it \
         did: {unworded:?}"
    );
    let titled: Vec<&str> = toggles
        .iter()
        .copied()
        .filter(|line| {
            let [_, name, deed] = worded(&scene, line);
            !part(line, " title=\"", '"').starts_with(&format!("{name}, {deed}: "))
        })
        .collect();
    assert!(
        titled.is_empty(),
        "each toggle's title holds its name and its count, which the row drops first when \
         space is short: {titled:?}"
    );
}

#[test]
fn a_view_file_with_names_reads_as_the_same_view_as_without_them() {
    let made = scratch("praxis-wui-names", &std::env::var_os("PATH").unwrap());
    examples(&made);
    STORES.iter().for_each(|store| {
        let store: &str = store;
        let named = std::fs::read_to_string(made.home.join(store).join("view")).unwrap();
        let bare: String = named
            .lines()
            .map(|line| {
                match line.split_whitespace().collect::<Vec<&str>>().as_slice() {
                    [word @ ("machine" | "key"), id, ..] => format!("{word} {id}\n"),
                    _ => format!("{line}\n"),
                }
            })
            .collect();
        let unnamed = format!("{store}-unnamed");
        std::fs::write(made.home.join(&unnamed), &bare).unwrap();
        assert!(
            bare != named
                && named
                    .lines()
                    .filter(|line| line.starts_with("machine ") || line.starts_with("key "))
                    .all(|line| line.split_whitespace().count() > 2),
            "{store}: the view file names each machine and each key: {named}"
        );
        let read = |view: &str| -> (String, Vec<(String, Vec<String>)>) {
            let listed = ran(
                &made,
                "praxis",
                &["query", "--store", store, "--view", view, "*"],
            );
            let address = format!("store={store}&hood=1");
            let shown = ran(
                &made,
                "praxis",
                &["wui", "--store", store, "--view", view, "--scene", &address],
            );
            assert!(
                listed.status.success() && shown.status.success(),
                "{store} --view {view}: {listed:?} {shown:?}"
            );
            let scene = String::from_utf8(shown.stdout).unwrap();
            (
                String::from_utf8(listed.stdout).unwrap(),
                items(&scene, "button.node")
                    .iter()
                    .map(|line| {
                        (
                            part(line, " key=", ' ').to_owned(),
                            classes(line)
                                .iter()
                                .map(|class| (*class).to_owned())
                                .collect(),
                        )
                    })
                    .collect(),
            )
        };
        assert_eq!(
            read(&format!("{store}/view")),
            read(&format!("./{unnamed}")),
            "{store}: the names in the view file change no claim's state"
        );
    });
}

#[test]
fn the_focus_pane_of_a_derived_claim_says_why_by_the_text_of_its_premises() {
    let made = scratch("praxis-wui-pane", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let premises: BTreeSet<String> = items(
        &drawn(
            &made,
            "sudoku",
            "store=sudoku&q=(image%20reading%20(image%20premise%20(image%20(converse%20\
             conclusion)%20%22px-37%22)))",
            &[],
        ),
        "span.value",
    )
    .iter()
    .map(|line| part(line, " text=\"", '"').to_owned())
    .collect();
    let derived = drawn(&made, "sudoku", "store=sudoku&focus=px-37", &[]);
    let pane: Vec<&str> = subtree(&derived, "aside.pane")
        .into_iter()
        .map(str::trim_start)
        .collect();
    let start = pane
        .iter()
        .position(|line| line.starts_with("p.why text=\"It follows from "))
        .unwrap_or_else(|| panic!("the pane of px-37 names nothing that it follows from: {pane:#?}"));
    let listed: BTreeSet<String> = pane
        .iter()
        .skip(start + 1)
        .take_while(|line| !line.starts_with("h3") && !line.starts_with("p."))
        .filter(|line| line.starts_with("span.said "))
        .map(|line| part(line, " text=\"", '"').to_owned())
        .collect();
    assert!(
        premises.len() > 1 && listed == premises,
        "the pane of the deduced cell px-37 lists by their text the premises of the step that \
         concludes it, {premises:?}: {pane:#?}"
    );
    assert!(
        pane.contains(&"p.state text=\"It is accepted.\"")
            && pane[start].contains("by a step that the z3 solver proved and the player signed:"),
        "the pane states that px-37 is accepted, and who proved and signed its step: {pane:#?}"
    );
    let printed = drawn(&made, "sudoku", "store=sudoku&focus=px-2", &[]);
    assert!(
        subtree(&printed, "aside.pane").iter().any(|line| line.trim_start()
            == "p.sign.proved text=\"✓ proved by the printed puzzle, signed by the player\""),
        "the pane of a printed cell names the machine that proved it and the key that signed: \
         {printed}"
    );
}

#[test]
fn no_text_of_a_scene_outside_the_hood_shows_a_hash() {
    let made = scratch("praxis-wui-unhashed", &std::env::var_os("PATH").unwrap());
    examples(&made);
    STORES.iter().for_each(|store| {
        let store: &str = store;
        let hood = drawn(&made, store, &format!("store={store}&hood=1"), &[]);
        let claims: Vec<String> = items(&hood, "button.node")
            .iter()
            .map(|line| part(line, " key=", ' ').to_owned())
            .filter(|claim| {
                let kept: &[&str] = match store {
                    "sudoku" => &["px-1", "px-2", "px-36", "px-37", "px-38", "px-131"],
                    "sudoku-2" => &["px-1", "px-2", "px-28", "px-29", "px-30", "px-139"],
                    "spreadsheet" => &["px-1", "px-4", "px-14", "px-38", "px-54", "px-56", "px-58"],
                    "spreadsheet-2" => &["px-1", "px-2", "px-15", "px-17", "px-18"],
                    "wardrobe" => &["px-1", "px-22", "px-57", "px-75", "px-147", "px-156", "px-158", "px-159"],
                    _ => &[],
                };
                kept.is_empty() || kept.contains(&claim.as_str())
            })
            .collect();
        assert!(!claims.is_empty(), "{store} draws no claim: {hood}");
        std::iter::once(format!("store={store}"))
            .chain([format!("store={store}&at=1")])
            .chain(
                claims
                    .iter()
                    .map(|claim| format!("store={store}&focus={claim}")),
            )
            .chain(
                claims
                    .first()
                    .map(|claim| format!("store={store}&focus={claim}&hood=1")),
            )
            .for_each(|address| {
                let scene = drawn(&made, store, &address, &[]);
                let lifted = !items(&scene, "section.surface.hood").is_empty();
                let lines: Vec<&str> = scene.lines().collect();
                let shown = outside(&lines, &["section.surface.hood", "div.under"]);
                let said = |head: &str| -> Vec<&str> {
                    shown
                        .iter()
                        .copied()
                        .filter(|line| line.contains(head))
                        .map(|line| part(line, head, '"'))
                        .collect()
                };
                let texts = said(" text=\"");
                let titles = if lifted {
                    Vec::new()
                } else {
                    said(" title=\"")
                };
                let found: Vec<&str> = texts
                    .iter()
                    .chain(&titles)
                    .copied()
                    .flat_map(hashes)
                    .collect();
                assert!(
                    found.is_empty(),
                    "{address}: outside the hood, these show a hash: {found:?}"
                );
                let counted: Vec<&str> = texts
                    .iter()
                    .chain(&titles)
                    .copied()
                    .filter(|text| !lifted && !numbers(text).is_empty())
                    .collect();
                assert!(
                    counted.is_empty(),
                    "{address}: outside the hood, no text and no title names a claim by its \
                     number: {counted:?}"
                );
                let toggles: Vec<&str> = ["div.strip.aside", "div.strip.goal"]
                    .iter()
                    .flat_map(|strip| children(&scene, strip))
                    .filter(|line| line.starts_with("button.switch"))
                    .collect();
                let unnumbered: Vec<&str> = toggles
                    .iter()
                    .copied()
                    .filter(|line| numbers(part(line, " text=\"", '"')).is_empty())
                    .collect();
                assert!(
                    !lifted
                        || (unnumbered.is_empty()
                            && (!address.contains("focus=") || !toggles.is_empty())),
                    "{address}: under the hood, each claim of the rows set aside and of the goals \
                     keeps its number: {unnumbered:?} of {toggles:?}"
                );
                let pane = outside(&subtree(&scene, "aside.pane"), &["div.under"]);
                let worded: Vec<&str> = pane
                    .iter()
                    .copied()
                    .filter(|line| line.contains(" text=\""))
                    .map(|line| part(line, " text=\"", '"'))
                    .filter(|text| {
                        text.contains("px-")
                            || ["provenance", "fixpoint", "exit 0", "exit 1", "exit 77"]
                                .iter()
                                .any(|term| text.contains(term))
                    })
                    .collect();
                assert!(
                    worded.is_empty() && address.contains("focus=") == !pane.is_empty(),
                    "{address}: outside the hood, the pane names no claim by its number and no \
                     exit: {worded:?}"
                );
            });
    });
}

#[test]
fn the_sheets_meet_the_figures_of_their_rules_and_docs_37_records_them() {
    let release = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("release");
    let views: BTreeSet<String> = std::fs::read_dir("../scene/src/views")
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "css"))
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    let printed = Command::new(release.join("colour"))
        .args(["../src/wui/tokens.css", "../scene/src/app.css"])
        .args(&views)
        .output()
        .unwrap();
    let figures = String::from_utf8(printed.stdout).unwrap();
    assert!(
        printed.status.success(),
        "colour: {}\n{figures}",
        String::from_utf8_lossy(&printed.stderr)
    );
    let page = std::fs::read_to_string("../docs/37-colour-and-motion.md").unwrap();
    let absent: Vec<&str> = figures
        .lines()
        .filter(|line| !page.contains(line))
        .collect();
    assert!(
        page.contains(&figures),
        "docs/37-colour-and-motion.md does not hold the tables that colour prints, in their \
         order; the lines that it lacks are:\n{}",
        absent.join("\n")
    );
}

#[test]
fn an_entrance_is_eased_out_and_longer_than_an_exit_and_reduced_motion_stops_each_transition() {
    let made = scratch("praxis-wui-motion", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let page = sheet(&made, "drone");
    let time = |name: &str| -> f64 {
        page.split_once(&format!("{name}: "))
            .and_then(|(_, rest)| rest.split_once("ms"))
            .and_then(|(number, _)| number.parse().ok())
            .unwrap_or_else(|| panic!("the page sets no {name} in milliseconds"))
    };
    let (enter, leave) = (time("--enter"), time("--leave"));
    assert!(
        leave < enter && [enter, leave].iter().all(|ms| (100.0..=300.0).contains(ms)),
        "an entrance of {enter} ms outlasts an exit of {leave} ms, each from 100 to 300 ms"
    );
    assert!(
        rule(&page, "[data-slot]").contains("opacity var(--enter) ease-out")
            && rule(&page, ".leaving").contains("transition-duration: var(--leave)")
            && rule(&page, ".leaving").contains("transition-timing-function: ease-in"),
        "an entrance fades in over --enter, eased out, and an exit over --leave, eased in"
    );
    assert!(
        page.contains(
            "@media (prefers-reduced-motion: reduce) {\n  *, *::before, *::after { transition: \
             none !important; }\n}"
        ),
        "under prefers-reduced-motion every transition stops"
    );
}

fn logged(made: &Scratch, store: &str) -> Vec<(String, bool)> {
    items(
        &drawn(made, store, &format!("store={store}&hood=1"), &[]),
        "button.tick",
    )
    .iter()
    .map(|tick| {
        (
            part(part(tick, " title=\"", '"'), ": ", ' ').to_owned(),
            !classes(tick).contains(&"claim"),
        )
    })
    .collect()
}

fn answered(made: &Scratch, store: &str, query: &str) -> Vec<String> {
    let address = format!(
        "store={store}&q={}",
        query.replace(' ', "%20").replace('"', "%22")
    );
    items(&drawn(made, store, &address, &[]), "button.claim")
        .iter()
        .map(|line| part(line, " key=", ' ').to_owned())
        .collect()
}

fn board(scene: &str) -> Vec<&str> {
    subtree(scene, "section.surface.own.deduction")
        .into_iter()
        .map(str::trim_start)
        .collect()
}

fn marked<'a>(lines: &[&'a str], head: &str, class: &str) -> Vec<&'a str> {
    lines
        .iter()
        .copied()
        .filter(|line| line.starts_with(head) && classes(line).contains(&class))
        .collect()
}

fn housed<'a>(lines: &[&'a str]) -> BTreeMap<&'a str, Vec<&'a str>> {
    lines
        .iter()
        .copied()
        .fold(
            (BTreeMap::new(), Vec::new()),
            |(housed, cell): (BTreeMap<&'a str, Vec<&'a str>>, Vec<&'a str>), line| {
                match (line.starts_with("div.cell"), line.starts_with("button.digit")) {
                    (true, _) => (housed, classes(line)),
                    (false, true) => (
                        housed
                            .into_iter()
                            .chain([(part(line, " key=", ' '), cell.clone())])
                            .collect(),
                        cell,
                    ),
                    (false, false) => (housed, cell),
                }
            },
        )
        .0
}

fn dotted<'a>(lines: &[&'a str]) -> BTreeSet<&'a str> {
    lines
        .iter()
        .copied()
        .fold(
            (BTreeSet::new(), ""),
            |(cells, cell): (BTreeSet<&'a str>, &'a str), line| {
                match (line.starts_with("div.cell"), line.starts_with("span.pip")) {
                    (true, _) => (cells, line),
                    (false, true) => (cells.into_iter().chain([cell]).collect(), cell),
                    (false, false) => (cells, cell),
                }
            },
        )
        .0
}

fn spoken<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .copied()
        .flat_map(|line| {
            [" text=\"", " title=\""]
                .into_iter()
                .filter(move |head| line.contains(head))
                .map(move |head| part(line, head, '"'))
        })
        .collect()
}

#[test]
fn the_deduction_draws_each_beat_of_a_deduction_and_the_board_at_each_end() {
    let made = scratch("praxis-wui-deduction", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let log = logged(&made, "sudoku");
    let step = answered(&made, "sudoku", "(image (converse conclusion) \"px-37\")");
    let at = |claim: &str, signed: bool| -> usize {
        log.iter()
            .position(|(named, sign)| named == claim && *sign == signed)
            .map_or_else(|| panic!("no action on {claim} in {log:?}"), |index| index + 1)
    };
    let (written, stepped, proved) = (at("px-37", false), at(&step[0], false), at(&step[0], true));
    let [first, printed, claimed, opened, settled, last] =
        [1, written - 1, written, stepped, proved, log.len()]
            .map(|at| drawn(&made, "sudoku", &format!("store=sudoku&at={at}"), &[]));
    let digits = |scene: &str, class: &str| marked(&board(scene), "button.digit", class).len();
    let rays = |scene: &str| -> Vec<(String, bool)> {
        items(scene, "line.ray")
            .iter()
            .map(|ray| (part(ray, " key=", ' ').to_owned(), classes(ray).contains(&"live")))
            .collect()
    };
    let owned = |held: &[&str]| -> Vec<String> { held.iter().map(|class| (*class).to_owned()).collect() };
    let cell = |scene: &str| -> (Vec<String>, Vec<String>) {
        let lines = board(scene);
        (
            lines
                .iter()
                .find(|line| line.starts_with("button.digit") && part(line, " key=", ' ') == "px-37")
                .map_or_else(Vec::new, |line| owned(&classes(line))),
            housed(&lines)
                .get("px-37")
                .map_or_else(Vec::new, |held| owned(held)),
        )
    };
    let has = |held: &[String], class: &str| held.iter().any(|one| one == class);
    [&first, &printed, &claimed, &opened, &settled, &last]
        .iter()
        .for_each(|scene| {
            let lines = board(scene);
            let numbered: Vec<&str> = spoken(&lines)
                .into_iter()
                .filter(|said| said.contains("px-") || !hashes(said).is_empty())
                .collect();
            assert!(
                lines.iter().filter(|line| line.starts_with("div.cell")).count() == 81
                    && items(scene, "button.digit").len() == 81
                    && numbered.is_empty(),
                "the deduction draws the Sudoku's 81 cells and their 81 statements, and no text \
                 or title of it names a claim by its number or shows a hash, {numbered:?}: {scene}"
            );
        });
    assert!(
        digits(&first, "unborn") == 81
            && dotted(&board(&first)).len() == 81
            && marked(&board(&first), "button.rule", "open").len() == 1,
        "at the first action, the rule is written and not yet accepted, no cell is in the log, \
         and every cell shows the digits that it allows: {first}"
    );
    assert!(
        digits(&printed, "accepted") == 34
            && dotted(&board(&printed)).len() == 47
            && rays(&printed).is_empty()
            && digits(&printed, "keyed") == 0,
        "after the printed cells, at position {}, the 34 printed digits are accepted and the 47 \
         other cells show the digits that their rows, columns, and boxes leave: {printed}",
        written - 1
    );
    let (own, around) = cell(&claimed);
    assert!(
        has(&own, "open")
            && !has(&own, "keyed")
            && has(&around, "subject")
            && has(&around, "now")
            && rays(&claimed).is_empty(),
        "at its claim, position {written}, the deduced cell px-37 is hollow, in its place, and \
         marked as the cell of the action, and no line is drawn: {claimed}"
    );
    let (own, around) = cell(&opened);
    let near = marked(&board(&opened), "button.digit", "premise")
        .iter()
        .filter(|line| !classes(line).contains(&"far"))
        .count();
    assert!(
        has(&own, "keyed")
            && has(&own, "open")
            && has(&around, "subject")
            && items(&opened, "span.out").len() == 8
            && near > 0
            && rays(&opened).len() == near
            && rays(&opened).iter().all(|(_, live)| !live),
        "at the claim of its step, position {stepped}, px-37 opens into its digits, with a faint \
         line from each of its {near} premises in its row, column, or box: {opened}"
    );
    let (own, _) = cell(&settled);
    let keys = |scene: &str| -> Vec<String> { rays(scene).into_iter().map(|(key, _)| key).collect() };
    assert!(
        has(&own, "keyed")
            && has(&own, "derived")
            && keys(&settled) == keys(&opened)
            && rays(&settled).iter().all(|(_, live)| *live),
        "at the sign of its step, position {proved}, px-37 is derived and the same lines are \
         live: {settled}"
    );
    assert!(
        digits(&last, "accepted") == 81
            && digits(&last, "premise") == 81
            && dotted(&board(&last)).is_empty()
            && marked(&board(&last), "button.goal", "accepted").len() == 1
            && marked(&board(&last), "button.goal", "now").len() == 1
            && items(&last, "p.caption")
                .iter()
                .any(|line| part(line, " text=\"", '"').starts_with("The goal: ")),
        "at the end, the 81 digits are accepted, each is a premise of the goal's step, and the \
         goal's frame carries the mark of the action: {last}"
    );
}

#[test]
fn the_premises_that_the_deduction_draws_for_a_cell_in_focus_are_those_of_its_step() {
    let made = scratch("praxis-wui-premises", &std::env::var_os("PATH").unwrap());
    examples(&made);
    PUZZLES.iter().for_each(|store| {
        let deduced = answered(
            &made,
            store,
            "(image conclusion (image (converse premise) \"px-1\"))",
        );
        assert!(deduced.len() > 2, "{store} deduces no cell: {deduced:?}");
        [0, deduced.len() / 2, deduced.len() - 1]
            .iter()
            .filter_map(|index| deduced.get(*index))
            .for_each(|cell| {
                let premises: BTreeSet<String> = answered(
                    &made,
                    store,
                    &format!("(image premise (image (converse conclusion) \"{cell}\"))"),
                )
                .into_iter()
                .collect();
                let scene = drawn(&made, store, &format!("store={store}&focus={cell}"), &[]);
                let lines = board(&scene);
                let lit: BTreeSet<String> = lines
                    .iter()
                    .filter(|line| {
                        ["button.digit", "button.rule", "button.goal"]
                            .iter()
                            .any(|head| line.starts_with(head))
                            && classes(line).contains(&"premise")
                    })
                    .map(|line| part(line, " key=", ' ').to_owned())
                    .collect();
                assert!(
                    premises.len() > 2 && lit == premises,
                    "{store}: the claims that the board marks as premises of {cell} in focus, \
                     {lit:?}, are the premises of the step that concludes it, {premises:?}"
                );
                let near = marked(&lines, "button.digit", "premise")
                    .iter()
                    .filter(|line| !classes(line).contains(&"far"))
                    .count();
                let rays = items(&scene, "line.ray");
                let own = lines.iter().find(|line| {
                    line.starts_with("button.digit") && part(line, " key=", ' ') == cell.as_str()
                });
                assert!(
                    rays.len() == near
                        && rays.iter().all(|ray| classes(ray).contains(&"live"))
                        && items(&scene, "span.out").len() == 8
                        && own.is_some_and(|line| classes(line).contains(&"keyed"))
                        && housed(&lines)
                            .get(cell.as_str())
                            .is_some_and(|held| held.contains(&"focus")),
                    "{store}: {cell} in focus opens into its digits, in a cell ringed as the \
                     focus, with a live line from each of its {near} premises in its row, \
                     column, or box: {scene}"
                );
            });
    });
}

#[test]
fn the_deduction_applies_to_both_puzzles_by_their_vocabulary_and_draws_each() {
    let made = scratch("praxis-wui-puzzles", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let counts = PUZZLES.map(|store| {
        let log = logged(&made, store);
        let signs = log.iter().position(|(_, signed)| *signed).unwrap_or(log.len());
        let printed = log
            .iter()
            .skip(signs)
            .position(|(_, signed)| !*signed)
            .map_or(log.len(), |more| signs + more);
        let [before, after] = [format!("store={store}&at={printed}"), format!("store={store}")]
            .map(|address| drawn(&made, store, &address, &[]));
        let accepted = |scene: &str| marked(&board(scene), "button.digit", "accepted").len();
        let open = dotted(&board(&before)).len();
        assert!(
            [&before, &after].iter().all(|scene| {
                scene.lines().nth(1) == Some(format!("title {store} · deduction").as_str())
                    && board(scene)
                        .iter()
                        .filter(|line| line.starts_with("div.cell"))
                        .count()
                        == 81
                    && items(scene, "button.digit").len() == 81
            }) && accepted(&after) == 81
                && accepted(&before) + open == 81,
            "{store} opens on the deduction, which draws its 81 cells and the digit of each, and \
             after its printed cells, at position {printed}, every other cell shows the digits \
             that it allows: {before}"
        );
        (accepted(&before), open)
    });
    assert_eq!(
        counts,
        [(34, 47), (26, 55)],
        "the two puzzles print 34 and 26 cells, and the deduction draws each by the same \
         vocabulary"
    );
}

fn approach(scene: &str) -> Vec<&str> {
    subtree(scene, "section.surface.own.approach")
        .into_iter()
        .map(str::trim_start)
        .collect()
}

fn holding<'a>(lines: &[&'a str], class: &str) -> BTreeSet<&'a str> {
    lines
        .iter()
        .copied()
        .filter(|line| line.starts_with("button.item") && classes(line).contains(&class))
        .map(|line| part(line, " key=", ' '))
        .collect()
}

fn asked(made: &Scratch, store: &str, at: usize, query: &str) -> BTreeSet<String> {
    let address = format!(
        "store={store}&at={at}&q={}",
        query.replace(' ', "%20").replace('"', "%22")
    );
    items(&drawn(made, store, &address, &[]), "button.claim")
        .iter()
        .map(|line| part(line, " key=", ' ').to_owned())
        .collect()
}

fn owned(claims: &BTreeSet<&str>) -> BTreeSet<String> {
    claims.iter().map(|claim| (*claim).to_owned()).collect()
}

#[test]
fn the_approach_applies_to_both_trackers_by_their_vocabulary_and_draws_each() {
    let made = scratch("praxis-wui-approach", &std::env::var_os("PATH").unwrap());
    examples(&made);
    TRACKERS.iter().for_each(|store| {
        let scene = drawn(&made, store, &format!("store={store}"), &[]);
        let lines = approach(&scene);
        let total = items(&scene, "button.tick").len();
        let statements = asked(&made, store, total, "(minus * (image (converse premise) *))");
        let nots = asked(
            &made,
            store,
            total,
            "(minus (image (converse premise) *) (image (converse conclusion) *))",
        );
        let goals = asked(&made, store, total, "goals");
        let keys: Vec<&str> = lines
            .iter()
            .filter(|line| line.starts_with("button.item"))
            .map(|line| part(line, " key=", ' '))
            .collect();
        let unique: BTreeSet<&str> = keys.iter().copied().collect();
        let headed: BTreeSet<&str> = lines
            .iter()
            .filter(|line| line.starts_with("button.goal"))
            .map(|line| part(line, " key=", ' '))
            .collect();
        let numbered: Vec<&str> = spoken(&lines)
            .into_iter()
            .filter(|said| !numbers(said).is_empty() || !hashes(said).is_empty())
            .collect();
        assert_eq!(
            scene.lines().nth(1),
            Some(format!("title {store} · approach").as_str()),
            "{store} opens on the approach"
        );
        assert!(
            keys.len() == unique.len()
                && statements.iter().all(|claim| unique.contains(claim.as_str()))
                && unique
                    .iter()
                    .all(|claim| statements.contains(*claim) || nots.contains(*claim)),
            "{store}: the approach draws each statement once, and no claim but a statement or a \
             NOT: {keys:?} of {statements:?}"
        );
        assert_eq!(
            owned(&headed),
            goals,
            "{store}: the approach heads a band with each goal"
        );
        assert!(
            numbered.is_empty(),
            "{store}: no text or title of the approach names a claim by its number or shows a \
             hash: {numbered:?}"
        );
    });
    let picnic = drawn(&made, "picnic", "store=picnic&view=approach", &[]);
    assert!(
        items(&picnic, "section.surface.own").is_empty()
            && !items(&picnic, "section.surface.hood").is_empty(),
        "a store with no work is offered no approach: {picnic}"
    );
}

#[test]
fn the_claims_the_approach_shows_as_ready_are_the_query_for_claims_whose_premises_are_all_accepted()
 {
    let made = scratch("praxis-wui-approach-ready", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let ends: [&[&str]; 2] = [
        &["px-8", "px-17", "px-32", "px-33", "px-50", "px-51"],
        &["px-7", "px-15", "px-21"],
    ];
    TRACKERS.iter().zip(ends).for_each(|(store, last)| {
        let total = items(
            &drawn(&made, store, &format!("store={store}"), &[]),
            "button.tick",
        )
        .len();
        [1, total / 4, total / 2, 3 * total / 4, total]
            .iter()
            .for_each(|at| {
                let address = format!("store={store}&at={at}&q={}", READY.replace(' ', "%20"));
                let scene = drawn(&made, store, &address, &[]);
                let answer: BTreeSet<&str> = items(&scene, "button.claim")
                    .iter()
                    .map(|line| part(line, " key=", ' '))
                    .collect();
                assert_eq!(
                    holding(&approach(&scene), "ready"),
                    answer,
                    "{store} at {at}: the claims that the approach draws as ready are the answer \
                     of the query for claims whose premises are all accepted"
                );
            });
        assert_eq!(
            asked(&made, store, total, READY),
            owned(&last.iter().copied().collect()),
            "{store}: at the end of the log, these claims are ready"
        );
    });
}

#[test]
fn the_approach_places_each_claim_by_its_state_at_each_position_and_says_why_of_the_claim_in_focus()
 {
    let made = scratch("praxis-wui-approach-places", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let total = items(&drawn(&made, "tracker", "store=tracker", &[]), "button.tick").len();
    let opening = drawn(&made, "tracker", "store=tracker&at=1", &[]);
    let first = approach(&opening);
    assert!(
        first.iter().filter(|line| line.starts_with("button.item")).count() == 1
            && holding(&first, "ready") == BTreeSet::from(["px-1"])
            && first
                .iter()
                .any(|line| line.starts_with("span.empty") && line.contains("Nothing waits")),
        "at its first action, the tracker holds its first goal alone, ready, and nothing waits \
         for a person: {opening}"
    );
    let places = [
        "conflict", "doubt", "revise", "approve", "blocked", "landed", "shelved",
    ];
    [total / 4, total / 2, 3 * total / 4, total]
        .iter()
        .for_each(|at| {
            let scene = drawn(&made, "tracker", &format!("store=tracker&at={at}"), &[]);
            let lines = approach(&scene);
            let landed = asked(
                &made,
                "tracker",
                *at,
                "(minus accepted (union (image (converse premise) *) (union contradiction \
                 contested)))",
            );
            let refused = asked(
                &made,
                "tracker",
                *at,
                "(minus (minus (image (converse reject) (image reject *)) (union accepted aside)) \
                 (image (converse premise) *))",
            );
            let clashing = asked(&made, "tracker", *at, "contradiction");
            let unplaced: Vec<&str> = lines
                .iter()
                .copied()
                .filter(|line| line.starts_with("button.item"))
                .filter(|line| {
                    let held = classes(line);
                    places.iter().filter(|place| held.contains(place)).count()
                        + usize::from(held.contains(&"ready") && !held.contains(&"approve"))
                        != 1
                })
                .collect();
            assert!(
                unplaced.is_empty(),
                "at {at}, each claim that the approach draws has one place: {unplaced:?}"
            );
            assert_eq!(
                owned(&holding(&lines, "landed")),
                landed,
                "at {at}, the claims past the line are the accepted statements in no \
                 contradiction and not contested"
            );
            assert!(
                refused
                    .iter()
                    .all(|claim| holding(&lines, "revise").contains(claim.as_str()))
                    && clashing
                        .iter()
                        .all(|claim| holding(&lines, "conflict").contains(claim.as_str())),
                "at {at}, each claim that a machine did not prove waits for a person to revise \
                 it, {refused:?}, and each premise of a contradiction waits for a person to \
                 resolve it, {clashing:?}"
            );
        });
    [
        ("px-2", "Domain is done: proved by Ana's word, signed by Ana."),
        (
            "px-7",
            "Claims post is done: it follows from approval of claims post, by the step of the \
             plan that the publish job proved.",
        ),
        (
            "px-9",
            "Deploy docs post is 3 steps from done. Between it and done: deploy docs draft \
             (ready now) and approval of deploy docs post.",
        ),
        ("px-12", "The site's check did not prove feed link."),
        (
            "px-32",
            "On-call page waits for a person to approve it: everything it needs is done.",
        ),
        ("px-47", "These cannot all be true: "),
    ]
    .iter()
    .for_each(|(focus, said)| {
        let scene = drawn(&made, "tracker", &format!("store=tracker&focus={focus}"), &[]);
        let lines = approach(&scene);
        let caption = lines
            .iter()
            .find(|line| line.starts_with("p.caption"))
            .map_or("", |line| part(line, " text=\"", '"'));
        assert!(
            caption.starts_with(said) && holding(&lines, "focus").contains(focus),
            "with {focus} in focus, the approach rings it and says {said:?}: {caption}"
        );
    });
}

fn chart(scene: &str) -> Vec<&str> {
    subtree(scene, "section.surface.own.dispatch")
        .into_iter()
        .map(str::trim_start)
        .collect()
}

fn heads(scene: &str, head: &str) -> Vec<String> {
    chart(scene)
        .into_iter()
        .filter(|line| line.starts_with(head))
        .map(str::to_owned)
        .collect()
}

fn classed(lines: &[String], class: &str) -> usize {
    lines
        .iter()
        .filter(|line| classes(line).contains(&class))
        .count()
}

fn centre(line: &str) -> [f64; 2] {
    let [x, y, wide, high] = place(line);
    [x + wide / 2.0, y + high / 2.0]
}

#[test]
fn the_dispatch_draws_the_fleet_at_each_moment_of_its_day() {
    let made = scratch("praxis-wui-dispatch", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let log = logged(&made, "fleet");
    let signed = |claim: &str| -> usize {
        log.iter()
            .rposition(|(named, sign)| named == claim && *sign)
            .map_or_else(|| panic!("no sign on {claim} in {log:?}"), |index| index + 1)
    };
    let [mapped, morning, split, end] = [
        signed("px-12"),
        signed("px-51"),
        signed("px-78"),
        log.len(),
    ]
    .map(|at| drawn(&made, "fleet", &format!("store=fleet&at={at}"), &[]));
    let sites = heads(&mapped, "div.site");
    assert!(
        sites.len() == 6
            && classed(&sites, "unborn") == 0
            && classed(&heads(&mapped, "button.stroke"), "accepted") == 12
            && heads(&mapped, "div.van").is_empty(),
        "after the signs of the map, the six places of the district stand on it as crosses of \
         their two coordinates, and no van is reported yet: {mapped}"
    );
    let spread = |scene: &str| -> f64 {
        let points: Vec<[f64; 2]> = heads(scene, "div.van ")
            .iter()
            .map(|line| {
                let [x, y, _, _] = place(line);
                [x, y]
            })
            .collect();
        points
            .iter()
            .flat_map(|one| {
                points
                    .iter()
                    .map(move |other| (one[0] - other[0]).hypot(one[1] - other[1]))
            })
            .fold(0.0, f64::max)
    };
    assert!(
        heads(&morning, "div.van ").len() == 4
            && classed(&heads(&morning, "button.glyph"), "accepted") == 4
            && heads(&morning, "span.reach").len() == 4
            && spread(&morning) < 40.0,
        "at 06:00 the four vans are reported together at the depot, each proved and each with \
         the ring of its range: {morning}"
    );
    assert!(
        classed(&heads(&split, "button.glyph"), "contested") == 2
            && heads(&split, "div.van.ghost").len() == 1
            && classed(&heads(&split, "line.split"), "contested") == 1,
        "at 07:30 the telemetry and the radio log place Wren at two places, drawn as two \
         contested ghosts joined by a line: {split}"
    );
    let conflicts: Vec<String> = heads(&end, "button.conflict")
        .into_iter()
        .filter(|line| classes(line).contains(&"contradiction"))
        .collect();
    let routes = heads(&end, "line.route");
    let wren = |scene: &str| -> Vec<[f64; 4]> {
        heads(scene, "div.van key=van wren ")
            .iter()
            .map(|line| place(line))
            .collect()
    };
    assert!(
        conflicts.len() == 2
            && conflicts
                .iter()
                .all(|line| centre(line) == centre(&conflicts[0]))
            && classed(&heads(&end, "button.frame"), "derived") == 1
            && routes.len() == 7
            && classed(&routes, "ghostly") == 1
            && heads(&end, "button.dot").len() == 9
            && heads(&end, "div.van.ghost").is_empty()
            && wren(&end).len() == 1
            && wren(&end) != wren(&morning)
            && items(&end, "b.time")
                .iter()
                .any(|line| line.contains(" text=\"09:00\"")),
        "at 09:00 the vans have moved, their earlier reports are the dots of their tracks, the \
         six assignments are routes, with a second line from Wren's second report, the two \
         conflicts ring the quarry in red, and the plan's frame is derived: {end}"
    );
}

#[test]
fn the_dispatch_applies_to_both_fleets_by_their_vocabulary_and_draws_each() {
    let made = scratch("praxis-wui-fleets", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let counts = FLEETS.map(|store| {
        let scene = drawn(&made, store, &format!("store={store}"), &[]);
        let sites = heads(&scene, "div.site");
        assert!(
            scene.lines().nth(1) == Some(format!("title {store} · dispatch").as_str())
                && sites.len() == heads(&scene, "span.named").len()
                && classed(&sites, "unborn") == 0,
            "{store} opens on the dispatch, which draws each place that it states: {scene}"
        );
        (
            sites.len(),
            heads(&scene, "div.van ").len(),
            heads(&scene, "button.rule").len(),
        )
    });
    assert_eq!(
        counts,
        [(6, 4, 9), (4, 3, 4)],
        "the fleet states 6 places, 4 vans, and 9 rules, and the second fleet 4 places, 3 \
         drones, and 4 rules, and the dispatch draws each by the same vocabulary"
    );
    let puzzle = drawn(&made, "sudoku", "store=sudoku&view=dispatch", &[]);
    assert!(
        items(&puzzle, "section.surface.own.dispatch").is_empty()
            && !items(&puzzle, "section.surface.own.deduction").is_empty(),
        "the Sudoku states no place and no vehicle, so it is not offered the dispatch: {puzzle}"
    );
}

#[test]
fn the_premises_that_the_dispatch_draws_for_a_derived_claim_in_focus_are_those_of_its_derivation()
{
    let made = scratch("praxis-wui-derivations", &std::env::var_os("PATH").unwrap());
    examples(&made);
    FLEETS.iter().for_each(|store| {
        let derived = answered(
            &made,
            store,
            "(minus (intersect accepted (image conclusion *)) (image (converse accept) (image \
             accept *)))",
        );
        assert!(derived.len() > 2, "{store} derives too few claims: {derived:?}");
        [0, derived.len() / 2, derived.len() - 1]
            .iter()
            .filter_map(|index| derived.get(*index))
            .for_each(|claim| {
                let premises: BTreeSet<String> = answered(
                    &made,
                    store,
                    &format!(
                        "(image premise (intersect accepted (image (converse conclusion) \
                         \"{claim}\")))"
                    ),
                )
                .into_iter()
                .collect();
                let scene = drawn(&made, store, &format!("store={store}&focus={claim}"), &[]);
                let lit: BTreeSet<String> = chart(&scene)
                    .iter()
                    .filter(|line| classes(line).contains(&"premise"))
                    .map(|line| part(line, " key=", ' ').to_owned())
                    .collect();
                assert!(
                    premises.len() > 2 && lit == premises,
                    "{store}: the claims that the dispatch marks as premises of {claim} in \
                     focus, {lit:?}, are the premises of the derivation that makes it accepted, \
                     {premises:?}: {scene}"
                );
                assert!(
                    items(&scene, "p.caption")
                        .iter()
                        .any(|line| line.contains(" text=\"") && !line.contains("px-")),
                    "{store}: the line under the map says why {claim} holds, in the operation's \
                     words: {scene}"
                );
            });
    });
}
