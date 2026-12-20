use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

const TEXTS: [&str; 3] = ["drone", "drone-2", "picnic"];

const DRONES: [&str; 2] = ["drone", "drone-2"];

const STATES: [&str; 7] = [
    "accepted",
    "derived",
    "open",
    "aside",
    "contested",
    "contradiction",
    "unborn",
];

const SURFACE: &str = "section.surface.own.airframe";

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
    std::fs::create_dir_all(&home).unwrap();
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

fn files(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .unwrap()
        .filter_map(Result::ok)
        .flat_map(|entry| match entry.path().is_dir() {
            true => files(&entry.path()),
            false => vec![entry.path()],
        })
        .collect()
}

fn copied(from: &Path, to: &Path) {
    files(from).iter().for_each(|file| {
        let into = to.join(file.strip_prefix(from).unwrap());
        std::fs::create_dir_all(into.parent().unwrap()).unwrap();
        std::fs::copy(file, &into).unwrap();
    });
}

fn stores(path: &OsString) -> PathBuf {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let tmp = target.join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let inputs: String = ssh_key::HashAlg::Sha256
        .digest(
            &TEXTS
                .iter()
                .flat_map(|text| files(&Path::new("../examples").join(text)))
                .chain([PathBuf::from("../examples/make")])
                .chain(
                    ["praxis", "smt-decides"].map(|program| target.join("release").join(program)),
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
    let lock = std::fs::File::create(tmp.join("praxis-airframe-stores.lock")).unwrap();
    lock.lock().unwrap();
    let shared = tmp.join("praxis-airframe-stores");
    let marker = shared.join(".inputs");
    (std::fs::read_to_string(&marker).ok().as_deref() != Some(inputs.as_str())).then(|| {
        let made = scratch("praxis-airframe-build", path);
        let texts = made.home.join("examples");
        TEXTS
            .iter()
            .for_each(|text| copied(&Path::new("../examples").join(text), &texts.join(text)));
        std::fs::copy("../examples/make", texts.join("make")).unwrap();
        shared
            .exists()
            .then(|| std::fs::remove_dir_all(&shared).unwrap());
        let wrote = Command::new(texts.join("make"))
            .arg(&shared)
            .current_dir(&made.home)
            .env("HOME", &made.home)
            .env("PATH", &made.path)
            .output()
            .unwrap();
        assert!(wrote.status.success(), "examples/make: {wrote:?}");
        std::fs::write(&marker, &inputs).unwrap();
    });
    shared
}

fn drawn(made: &Scratch, shared: &Path, store: &str, address: &str) -> String {
    let folder = shared.join(store);
    let printed = Command::new(made.release.join("praxis"))
        .args(["wui", "--store"])
        .arg(&folder)
        .arg("--view")
        .arg(folder.join("view"))
        .args(["--scene", address])
        .current_dir(&made.home)
        .env("HOME", &made.home)
        .env("PATH", &made.path)
        .output()
        .unwrap();
    assert!(
        printed.status.success(),
        "--store {store} --scene {address}: {printed:?}"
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

fn keyed(line: &str) -> String {
    part(line, " key=", ' ').to_owned()
}

fn subtree(scene: &str, head: &str) -> Vec<String> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let from: Vec<&str> = scene
        .lines()
        .skip_while(|line| !line.trim_start().starts_with(head))
        .collect();
    from.split_first().map_or_else(Vec::new, |(parent, rest)| {
        rest.iter()
            .take_while(|line| depth(line) > depth(parent))
            .map(|line| line.trim_start().to_owned())
            .collect()
    })
}

fn states(line: &str) -> BTreeSet<String> {
    classes(line)
        .into_iter()
        .filter(|class| STATES.contains(class))
        .map(str::to_owned)
        .collect()
}

fn parts(lines: &[String], head: &str) -> Vec<String> {
    lines
        .iter()
        .filter(|line| line.starts_with(head) && classes(line).contains(&"part"))
        .cloned()
        .collect()
}

fn answered(made: &Scratch, shared: &Path, store: &str, address: &str, query: &str) -> BTreeSet<String> {
    items(
        &drawn(made, shared, store, &format!("{address}&q={query}")),
        "button.claim",
    )
    .iter()
    .map(|line| keyed(line))
    .collect()
}

fn marked(lines: &[String], key: &str) -> BTreeSet<String> {
    parts(lines, "")
        .iter()
        .filter(|line| keyed(line) == key)
        .flat_map(|line| {
            classes(line)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<String>>()
        })
        .collect()
}

#[test]
fn the_airframe_draws_each_claim_in_the_state_that_the_core_gives_it_at_each_position() {
    let made = scratch("praxis-airframe-states", &std::env::var_os("PATH").unwrap());
    let shared = stores(&made.path);
    DRONES.iter().for_each(|store| {
        let whole = drawn(&made, &shared, store, &format!("store={store}"));
        let total = items(&whole, "button.tick").len();
        [1, total / 3, 2 * total / 3, total]
            .iter()
            .for_each(|at| {
                let address = format!("store={store}&at={at}&q=*");
                let scene = drawn(&made, &shared, store, &address);
                let rows: BTreeMap<String, BTreeSet<String>> = items(&scene, "button.claim")
                    .iter()
                    .map(|line| (keyed(line), states(line)))
                    .collect();
                let shown = parts(&subtree(&scene, SURFACE), "");
                let unborn: BTreeSet<String> = ["unborn".to_owned()].into();
                let wrong: Vec<&String> = shown
                    .iter()
                    .filter(|line| states(line) != *rows.get(&keyed(line)).unwrap_or(&unborn))
                    .collect();
                assert!(
                    shown.len() > 40 && wrong.is_empty(),
                    "{address}: each of the {} parts that the airframe draws has the states \
                     that the core gives its claim at the position: {wrong:?}",
                    shown.len()
                );
            });
    });
}

#[test]
fn the_airframe_draws_the_drone_at_each_beat_of_its_log() {
    let made = scratch("praxis-airframe-beats", &std::env::var_os("PATH").unwrap());
    let shared = stores(&made.path);
    let at = |position: &str| subtree(&drawn(&made, &shared, "drone", &format!("store=drone{position}")), SURFACE);
    let chosen = at("&at=109");
    assert!(
        marked(&chosen, "px-53").contains("accepted")
            && marked(&chosen, "px-72").contains("unborn")
            && marked(&chosen, "px-39").contains("open")
            && parts(&chosen, "button.rotor").len() == 4
            && parts(&chosen, "button.rotor")
                .iter()
                .all(|line| classes(line).contains(&"accepted")),
        "after the lead designer's choices, the 4S pack and the four rotors are accepted, the \
         6S pack is not yet in the log, and the flight goal is open: {chosen:?}"
    );
    let solved = at("&at=133");
    assert!(
        marked(&solved, "px-38").contains("derived")
            && marked(&solved, "px-40").contains("derived")
            && marked(&solved, "px-39").contains("open")
            && !solved
                .iter()
                .any(|line| line.starts_with("svg.fault") && classes(line).contains(&"live")),
        "after z3's steps on the 4S pack, the lift and the price goals follow, the flight goal \
         stays open because z3 did not prove 11.1 minutes enough, and no contradiction is live: \
         {solved:?}"
    );
    let end = at("");
    let faults = end
        .iter()
        .filter(|line| line.starts_with("svg.fault") && classes(line).contains(&"live"))
        .count();
    assert!(
        marked(&end, "px-53").contains("contradiction")
            && marked(&end, "px-72").contains("contradiction")
            && parts(&end, "button.motor")
                .iter()
                .all(|line| classes(line).contains(&"contradiction"))
            && marked(&end, "px-39").contains("derived")
            && marked(&end, "px-12").contains("contested")
            && parts(&end, "svg.arc").len() == 2
            && faults == 2,
        "at the end both packs and the motors are in a contradiction, drawn by two live fault \
         lines, the flight goal follows on the 6S pack, the bench contests the thrust, and the \
         dial has two arcs: {end:?}"
    );
}

#[test]
fn the_airframe_applies_to_both_drones_by_their_vocabulary_and_draws_each() {
    let made = scratch("praxis-airframe-texts", &std::env::var_os("PATH").unwrap());
    let shared = stores(&made.path);
    [("drone", 4, 2), ("drone-2", 12, 1)]
        .iter()
        .for_each(|(store, rotors, packs)| {
            let scene = drawn(&made, &shared, store, &format!("store={store}"));
            let craft = subtree(&scene, SURFACE);
            assert_eq!(
                (
                    parts(&craft, "button.rotor").len(),
                    parts(&craft, "button.pack").len(),
                    craft.iter().filter(|line| line.starts_with("div.gauge")).count(),
                    parts(&craft, "svg.frame").len(),
                ),
                (*rotors, *packs, 4, 1),
                "{store} opens on the airframe, with a rotor for each propeller chosen on each \
                 arm, a pack for each battery chosen, four gauges, and one frame"
            );
        });
    let hexacopter = subtree(&drawn(&made, &shared, "drone-2", "store=drone-2"), SURFACE);
    assert!(
        parts(&hexacopter, "button.rotor")
            .iter()
            .all(|line| classes(line).contains(&"contradiction"))
            && marked(&hexacopter, "px-5").contains("contradiction")
            && marked(&hexacopter, "px-25").contains("contested"),
        "the second drone's rotors are in a contradiction, the 15-inch propeller with the \
         13-inch one and with the frame's largest propeller, and the bench contests the pack's \
         energy: {hexacopter:?}"
    );
    let picnic = drawn(&made, &shared, "picnic", "store=picnic");
    assert!(
        items(&picnic, SURFACE).is_empty() && !items(&picnic, "section.surface.hood").is_empty(),
        "the picnic, whose statements name no frame, opens on the hood"
    );
}

#[test]
fn the_premises_that_the_airframe_draws_for_a_derived_claim_in_focus_are_those_of_its_step() {
    let made = scratch("praxis-airframe-premises", &std::env::var_os("PATH").unwrap());
    let shared = stores(&made.path);
    DRONES.iter().for_each(|store| {
        let text = std::fs::read_to_string(format!("../examples/{store}/claims")).unwrap();
        let steps: Vec<(String, BTreeSet<String>, String)> = text
            .lines()
            .filter(|line| line.starts_with("statement ") || line.starts_with("premises "))
            .enumerate()
            .filter_map(|(index, line)| {
                let words: Vec<&str> = line.strip_prefix("premises ")?.split_whitespace().collect();
                let at = words.iter().position(|word| *word == "conclusion")?;
                Some((
                    format!("px-{}", index + 1),
                    words.iter().take(at).map(|word| (*word).to_owned()).collect(),
                    (*words.get(at + 1)?).to_owned(),
                ))
            })
            .collect();
        let accepted = answered(&made, &shared, store, &format!("store={store}"), "accepted");
        let shown = |focus: &str| -> (BTreeSet<String>, BTreeSet<String>, Vec<String>) {
            let craft = subtree(
                &drawn(&made, &shared, store, &format!("store={store}&focus={focus}")),
                SURFACE,
            );
            (
                craft
                    .iter()
                    .filter(|line| line.starts_with("button.given"))
                    .map(|line| keyed(line))
                    .collect(),
                craft
                    .iter()
                    .filter(|line| !line.starts_with("button.given") && classes(line).contains(&"premise"))
                    .map(|line| keyed(line))
                    .collect(),
                craft
                    .iter()
                    .filter(|line| {
                        [" text=\"", " title=\""].iter().any(|head| {
                            line.split_once(head).is_some_and(|(_, rest)| {
                                rest.split('"').next().unwrap_or_default().contains("px-")
                            })
                        })
                    })
                    .cloned()
                    .collect(),
            )
        };
        let derived: Vec<String> = steps
            .iter()
            .map(|(_, _, to)| to.clone())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .filter_map(|to| {
                let (_, from, _) = steps.iter().find(|(id, from, end)| {
                    *end == to && accepted.contains(id) && from.iter().all(|premise| accepted.contains(premise))
                })?;
                let (given, ringed, numbered) = shown(&to);
                assert!(
                    given == *from && ringed.is_subset(from) && numbered.is_empty(),
                    "{store}: with {to} in focus the airframe lists the premises {given:?} and \
                     rings {ringed:?}, and its step's premises are {from:?}; no text names a \
                     claim by its number: {numbered:?}"
                );
                Some(to)
            })
            .collect();
        assert!(
            derived.len() >= 9,
            "{store}: the airframe explains each of its {} derived claims",
            derived.len()
        );
        steps.iter().for_each(|(id, from, _)| {
            let (given, _, numbered) = shown(id);
            assert!(
                given == *from && numbered.is_empty(),
                "{store}: with the step {id} in focus the airframe lists its premises {from:?}, \
                 not {given:?}, and names no claim by its number: {numbered:?}"
            );
        });
    });
}

#[test]
fn setting_a_part_aside_marks_in_place_what_would_stop_being_accepted() {
    let made = scratch("praxis-airframe-aside", &std::env::var_os("PATH").unwrap());
    let shared = stores(&made.path);
    let craft = subtree(&drawn(&made, &shared, "drone", "store=drone&focus=px-72"), SURFACE);
    let falls: BTreeSet<String> = craft
        .iter()
        .filter(|line| classes(line).contains(&"falls"))
        .map(|line| keyed(line))
        .collect();
    let drawn_keys: BTreeSet<String> = parts(&craft, "").iter().map(|line| keyed(line)).collect();
    let before = answered(&made, &shared, "drone", "store=drone", "accepted");
    let after = answered(&made, &shared, "drone", "store=drone&aside=px-72", "accepted");
    let lost: BTreeSet<String> = before
        .difference(&after)
        .filter(|id| id.as_str() != "px-72" && drawn_keys.contains(*id))
        .cloned()
        .collect();
    assert!(
        falls == lost && lost.contains("px-39"),
        "with the 6S pack in focus, a notch marks each drawn claim that setting it aside stops \
         accepting, the flight goal among them: {falls:?} against {lost:?}"
    );
    assert!(
        craft
            .iter()
            .any(|line| line.starts_with("button.act") && line.contains(" probe=\"aside px-72\"")),
        "the airframe offers to set the pack in focus aside, with the probe of that change: \
         {craft:?}"
    );
}
