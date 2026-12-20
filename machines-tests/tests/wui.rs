use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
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

const READY: &str = "(minus (union (minus * (union (image (converse premise) *) (image conclusion \
                     (minus * aside)))) (image conclusion (minus (image (converse premise) *) \
                     (union (image (converse premise) (minus * accepted)) (union aside (image \
                     (converse reject) (image reject *))))))) (union accepted (union aside (image \
                     (converse reject) (image reject *)))))";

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

fn examples(made: &Scratch) {
    std::fs::read_dir(
        std::fs::canonicalize("../target/examples")
            .expect("the example stores that make check writes in target/examples"),
    )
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
        ["", "&order=derivation"].iter().for_each(|order| {
            [1, total / 2, total].iter().for_each(|at| {
                let address = format!("store={store}&at={at}{order}");
                let scene = drawn(&made, store, &address, &[]);
                let ticks = items(&scene, "button.tick");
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
            });
        });
    });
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
    [
        "(image declares \"px-2\")",
        "(image (converse uses) \"approvals\")",
        "(image approvals \"px-1\")",
        "(image reading *)",
        "(image declares \"px-3\")",
        "(image (converse uses) \"queue length\")",
        "(image f \"px-4\")",
        "(image (converse uses) \"f-1\")",
        "(image declares \"px-6\")",
        "(image uses \"px-6\")",
        "(image uses \"px-7\")",
        "(image declares \"px-8\")",
        "(image declares \"px-9\")",
        "(image uses \"px-9\")",
    ]
    .into_iter()
    .for_each(|query| {
        listed(query);
    });
}

#[test]
fn the_marks_of_a_change_of_position_are_the_diff_of_the_core() {
    let made = scratch("praxis-wui-marks", &std::env::var_os("PATH").unwrap());
    examples(&made);
    STORES
        .iter()
        .for_each(|store| {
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
        });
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
    probes
        .iter()
        .for_each(|(change, to)| {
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
        });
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
        framed.iter().filter(|(head, _)| head == "action").count(),
        items(&scene, "button.tick").len(),
        "the log holds each action once"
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
            &["view", "trust", "--view", "./view", ".ssh/id_ed25519.pub"]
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
        records(&more).iter().map(|(head, _)| head.as_str()).collect::<Vec<_>>(),
        ["claim", "action"]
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
fn the_premises_that_the_deduction_draws_for_a_cell_in_focus_are_those_of_its_step() {
    let made = scratch("praxis-wui-premises", &std::env::var_os("PATH").unwrap());
    examples(&made);
    PUZZLES.iter().for_each(|store| {
        let deduced = answered(
            &made,
            store,
            "(image conclusion (image (converse premise) \"px-1\"))",
        );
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
                    lit == premises,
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
}

#[test]
fn the_claims_the_approach_shows_as_ready_are_the_query_for_claims_whose_premises_are_all_accepted()
 {
    let made = scratch("praxis-wui-approach-ready", &std::env::var_os("PATH").unwrap());
    examples(&made);
    TRACKERS.iter().for_each(|store| {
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
    });
}

#[test]
fn the_approach_places_each_claim_by_its_state_at_each_position_and_says_why_of_the_claim_in_focus()
 {
    let made = scratch("praxis-wui-approach-places", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let total = items(&drawn(&made, "tracker", "store=tracker", &[]), "button.tick").len();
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
}

fn chart(scene: &str) -> Vec<&str> {
    subtree(scene, "section.surface.own.dispatch")
        .into_iter()
        .map(str::trim_start)
        .collect()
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
                    lit == premises,
                    "{store}: the claims that the dispatch marks as premises of {claim} in \
                     focus, {lit:?}, are the premises of the derivation that makes it accepted, \
                     {premises:?}: {scene}"
                );
            });
    });
}
