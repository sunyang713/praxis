use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

const DRONES: [&str; 2] = ["drone", "drone-2"];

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

fn stores() -> PathBuf {
    std::fs::canonicalize("../target/examples")
        .expect("the example stores that make check writes in target/examples")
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

#[test]
fn the_premises_that_the_airframe_draws_for_a_derived_claim_in_focus_are_those_of_its_step() {
    let made = scratch("praxis-airframe-premises", &std::env::var_os("PATH").unwrap());
    let shared = stores();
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
        steps
            .iter()
            .map(|(_, _, to)| to.clone())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .filter_map(|to| {
                steps
                    .iter()
                    .find(|(id, from, end)| {
                        *end == to && accepted.contains(id) && from.iter().all(|premise| accepted.contains(premise))
                    })
                    .map(|(_, from, _)| (to, from))
            })
            .for_each(|(to, from)| {
                let (given, ringed, numbered) = shown(&to);
                assert!(
                    given == *from && ringed.is_subset(from) && numbered.is_empty(),
                    "{store}: with {to} in focus the airframe lists the premises {given:?} and \
                     rings {ringed:?}, and its step's premises are {from:?}; no text names a \
                     claim by its number: {numbered:?}"
                );
            });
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
    let shared = stores();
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
    assert_eq!(
        falls, lost,
        "with the 6S pack in focus, a notch marks each drawn claim that setting it aside stops \
         accepting"
    );
}
