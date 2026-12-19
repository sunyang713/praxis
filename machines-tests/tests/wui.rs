use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

const STORES: [&str; 11] = [
    "constitution",
    "decision",
    "dinner",
    "drone",
    "fleet",
    "music",
    "picnic",
    "schools",
    "sudoku",
    "tracker",
    "weather",
];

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
                .chain(["praxis", "smt-decides"].map(|program| made.release.join(program)))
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
         [--site DIR] [--scene ADDRESS [--from ADDRESS] [--probe CHANGE]] [--measure]",
        "computes every view in the browser from the store's log and the view's file",
        "The application verifies no signature",
        "The whole state of the page is the query of its address",
        "is a what-if, and writes no file",
        "one tick for each action",
        "With --site DIR",
        "all at the top level of DIR",
        "With --scene ADDRESS",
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
                let own = !items(&scene, "section.surface.own.grid").is_empty();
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
                    (*store == "sudoku", *store != "sudoku"),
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
    let picnic = drawn(&made, "picnic", "store=picnic&view=grid", &[]);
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
        (81, 82),
        "the grid draws 81 cells and the 82 statements of a cell: {grid}"
    );
    assert!(
        items(&grid, "button.lift")
            .iter()
            .all(|lift| lift.contains(" to=?store=sudoku&hood=1")),
        "the Sudoku's scene offers the hood"
    );
    assert!(
        items(&lifted, "section.surface.own").is_empty()
            && items(&lifted, "button.node").len() == 133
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
        "a store with no cells has no grid, opens on the hood, and offers no other view: {picnic}"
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
    assert!(
        probes.iter().any(|(change, _)| change.starts_with("trust machine:"))
            && probes.iter().any(|(change, _)| change.starts_with("trust key:"))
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
        (133, items(&scene, "button.tick").len()),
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
