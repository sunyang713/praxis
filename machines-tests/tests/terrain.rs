use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

const STATEMENTS: &str = "(minus * (image (converse premise) *))";

const CONTRADICTIONS: &str = "(minus (intersect (minus (image (converse premise) *) (image \
                              (converse conclusion) *)) accepted) (image (converse premise) \
                              (minus * accepted)))";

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

fn queried(made: &Scratch, folder: &Path, view: &Path, term: &str) -> BTreeSet<String> {
    let ran = Command::new(made.release.join("praxis"))
        .arg("query")
        .arg("--store")
        .arg(folder)
        .arg("--view")
        .arg(view)
        .arg(term)
        .current_dir(&made.home)
        .env("HOME", &made.home)
        .output()
        .unwrap();
    assert!(ran.status.success(), "praxis query {term}: {ran:?}");
    String::from_utf8(ran.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_owned)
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

fn subtree<'a>(scene: &'a str, head: &str) -> Vec<&'a str> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let from: Vec<&str> = scene
        .lines()
        .skip_while(|line| !line.trim_start().starts_with(head))
        .collect();
    from.split_first().map_or_else(Vec::new, |(parent, rest)| {
        rest.iter()
            .take_while(|line| depth(line) > depth(parent))
            .map(|line| line.trim_start())
            .collect()
    })
}

fn keyed(scene: &str, head: &str, class: &str) -> BTreeSet<String> {
    items(scene, head)
        .iter()
        .filter(|line| classes(line).contains(&class))
        .map(|line| part(line, " key=", ' ').to_owned())
        .collect()
}

fn trusting(store: &str, scene: &str, kept: &[&str]) -> (String, Vec<String>) {
    let dropped: Vec<String> = items(scene, "button.school")
        .iter()
        .filter(|line| !kept.contains(&part(line, " text=\"", '"')))
        .map(|line| part(line, " key=", ' ').to_owned())
        .collect();
    (
        format!(
            "store={store}&drop={}",
            dropped
                .iter()
                .map(|key| format!("key:{key}"))
                .collect::<Vec<String>>()
                .join(",")
        ),
        dropped,
    )
}

fn viewed(made: &Scratch, folder: &Path, dropped: &[String], name: &str) -> PathBuf {
    let file = made.home.join(name);
    std::fs::write(
        &file,
        std::fs::read_to_string(folder.join("view"))
            .unwrap()
            .lines()
            .filter(|line| {
                !dropped
                    .iter()
                    .any(|key| line.starts_with(&format!("key {key} ")))
            })
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    )
    .unwrap();
    file
}

#[test]
fn the_terrain_draws_each_trust_of_the_schools_as_the_core_reads_it() {
    let path = std::env::var_os("PATH").unwrap();
    let made = scratch("praxis-terrain-trust", &path);
    let shared = stores();
    let folder = shared.join("schools");
    let whole = drawn(&made, &shared, "schools", "store=schools");
    let statements = queried(&made, &folder, &folder.join("view"), STATEMENTS);
    [
        vec!["the compatibilist school"],
        vec!["the hard determinist school", "the libertarian school"],
    ]
    .iter()
    .enumerate()
    .for_each(|(index, kept)| {
        let (address, dropped) = trusting("schools", &whole, kept);
        let scene = drawn(&made, &shared, "schools", &address);
        let view = viewed(&made, &folder, &dropped, &format!("trust-{index}"));
        let core = |term: &str| queried(&made, &folder, &view, term);
        let lit: BTreeSet<String> = items(&scene, "button.school")
            .iter()
            .filter(|line| classes(line).contains(&"on"))
            .map(|line| part(line, " text=\"", '"').to_owned())
            .collect();
        assert!(
            lit == kept
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<BTreeSet<String>>()
                && keyed(&scene, "svg.fault", "live") == core(CONTRADICTIONS)
                && keyed(&scene, "button.mark", "accepted") == &core("accepted") & &statements,
            "trusting {kept:?}: the schools lit, the live fault lines, and the statements \
             accepted are the core's under the same trust: {scene}"
        );
    });
}

#[test]
fn the_premises_that_the_terrain_draws_for_an_argument_in_focus_are_those_of_the_store() {
    let path = std::env::var_os("PATH").unwrap();
    let made = scratch("praxis-terrain-premises", &path);
    let shared = stores();
    let folder = shared.join("schools");
    let view = folder.join("view");
    let arguments = queried(&made, &folder, &view, "(image (converse conclusion) *)");
    arguments.iter().for_each(|argument| {
        let premises = queried(
            &made,
            &folder,
            &view,
            &format!("(image premise \"{argument}\")"),
        );
        let concluded = queried(
            &made,
            &folder,
            &view,
            &format!("(image conclusion \"{argument}\")"),
        );
        let scene = drawn(
            &made,
            &shared,
            "schools",
            &format!("store=schools&focus={argument}"),
        );
        let cabled: BTreeSet<&str> = subtree(&scene, "svg.span")
            .into_iter()
            .filter(|line| line.starts_with("line.cable"))
            .map(|line| part(line, " key=cable ", ' '))
            .collect();
        assert!(
            keyed(&scene, "button.mark", "premise") == premises
                && keyed(&scene, "button.mark", "conclusion") == concluded
                && keyed(&scene, "svg.span", "span") == BTreeSet::from([argument.clone()])
                && cabled.len() == premises.len(),
            "{argument} in focus: the statements marked as its premises and its conclusion are \
             the store's, and a line runs from each premise: {scene}"
        );
    });
}

#[test]
fn the_terrain_applies_to_both_texts_by_their_vocabulary_and_draws_each() {
    let path = std::env::var_os("PATH").unwrap();
    let made = scratch("praxis-terrain-vocabulary", &path);
    let shared = stores();
    ["schools", "schools-2"]
        .iter()
        .for_each(|store| {
            let folder = shared.join(store);
            let view = folder.join("view");
            let file = std::fs::read_to_string(&view).unwrap();
            let scene = drawn(&made, &shared, store, &format!("store={store}"));
            let named: Vec<(&str, &str)> = items(&scene, "button.school")
                .iter()
                .map(|line| (part(line, " text=\"", '"'), part(line, " key=", ' ')))
                .collect();
            assert!(
                keyed(&scene, "button.mark", "mark") == queried(&made, &folder, &view, STATEMENTS)
                    && keyed(&scene, "button.question", "question")
                        == queried(&made, &folder, &view, "goals")
                    && named.iter().all(|(name, key)| {
                        file.lines().any(|line| line == format!("key {key} {name}"))
                    }),
                "{store}: the terrain draws each of its statements, a line for each goal, and its \
                 schools by the names of its view's file: {scene}"
            );
        });
}
