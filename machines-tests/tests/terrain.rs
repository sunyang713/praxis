use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

const TEXTS: [&str; 3] = ["picnic", "schools", "schools-2"];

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
    let lock = std::fs::File::create(tmp.join("praxis-terrain-stores.lock")).unwrap();
    lock.lock().unwrap();
    let shared = tmp.join("praxis-terrain-stores");
    let marker = shared.join(".inputs");
    (std::fs::read_to_string(&marker).ok().as_deref() != Some(inputs.as_str())).then(|| {
        let made = scratch("praxis-terrain-build", path);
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
fn the_terrain_draws_the_debate_at_each_beat_of_its_log() {
    let path = std::env::var_os("PATH").unwrap();
    let made = scratch("praxis-terrain-beats", &path);
    let shared = stores(&path);
    let folder = shared.join("schools");
    let view = folder.join("view");
    let core = |term: &str| queried(&made, &folder, &view, term);
    let statements = core(STATEMENTS);
    let claims = core("*").len();
    let argued = core("(image (converse premise) *)").len();
    let total = items(&drawn(&made, &shared, "schools", "store=schools"), "button.tick").len();
    let [first, written, proved, last] = [1, claims, claims + argued, total]
        .map(|at| drawn(&made, &shared, "schools", &format!("store=schools&at={at}")));
    [&first, &written, &proved, &last].iter().for_each(|scene| {
        assert!(
            scene.lines().nth(1) == Some("title schools · terrain")
                && keyed(scene, "button.mark", "mark") == statements
                && statements.len() == 47
                && items(scene, "button.school").len() == 5
                && items(scene, "svg.fault").len() == 12,
            "the schools opens on the terrain at every position, with its 47 statements, its 5 \
             schools, and a fault line for each of its 12 NOTs: {scene}"
        );
    });
    assert_eq!(
        keyed(&first, "button.mark", "unborn").len(),
        statements.len() - 1,
        "at the first action, one statement is in the log: {first}"
    );
    assert!(
        keyed(&written, "button.mark", "unborn").is_empty()
            && keyed(&written, "button.mark", "accepted").is_empty()
            && keyed(&written, "svg.fault", "unproved").len() == 12,
        "after the claims, every statement is in the log, none is accepted, and no fault line \
         is proved: {written}"
    );
    assert!(
        keyed(&proved, "button.mark", "accepted").is_empty()
            && keyed(&proved, "svg.fault", "latent").len() == 12
            && keyed(&proved, "svg.fault", "live").is_empty()
            && items(&proved, "line.notch")
                .iter()
                .all(|line| classes(line).contains(&"on")),
        "after z3's proofs and before a school signs, no statement is accepted, every fault line \
         is proved and dotted, and the ground of each trusted school is lit: {proved}"
    );
    assert!(
        keyed(&last, "svg.fault", "live") == core(CONTRADICTIONS)
            && keyed(&last, "svg.fault", "live").len() == 11
            && keyed(&last, "button.mark", "contradiction") == core("contradiction")
            && keyed(&last, "button.mark", "accepted") == &core("accepted") & &statements
            && keyed(&last, "button.mark", "contested") == core("contested"),
        "at the end, under the view's file, the live fault lines are the core's contradictions, \
         and the statements in a contradiction, accepted, and contested are the core's: {last}"
    );
}

#[test]
fn the_terrain_draws_each_trust_of_the_schools_as_the_core_reads_it() {
    let path = std::env::var_os("PATH").unwrap();
    let made = scratch("praxis-terrain-trust", &path);
    let shared = stores(&path);
    let folder = shared.join("schools");
    let whole = drawn(&made, &shared, "schools", "store=schools");
    let statements = queried(&made, &folder, &folder.join("view"), STATEMENTS);
    [
        (vec!["the compatibilist school"], Vec::<&str>::new()),
        (
            vec!["the hard determinist school", "the libertarian school"],
            vec!["px-71", "px-76", "px-77"],
        ),
    ]
    .iter()
    .enumerate()
    .for_each(|(index, (kept, contradictions))| {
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
                && keyed(&scene, "svg.fault", "live")
                    == contradictions
                        .iter()
                        .map(|claim| (*claim).to_owned())
                        .collect::<BTreeSet<String>>()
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
    let shared = stores(&path);
    let folder = shared.join("schools");
    let view = folder.join("view");
    let arguments = queried(&made, &folder, &view, "(image (converse conclusion) *)");
    assert_eq!(arguments.len(), 23, "the schools has 23 arguments: {arguments:?}");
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
            !premises.is_empty()
                && keyed(&scene, "button.mark", "premise") == premises
                && keyed(&scene, "button.mark", "conclusion") == concluded
                && keyed(&scene, "svg.span", "span") == BTreeSet::from([argument.clone()])
                && cabled.len() == premises.len(),
            "{argument} in focus: the statements marked as its premises and its conclusion are \
             the store's, and a line runs from each premise: {scene}"
        );
    });
    let whole = drawn(&made, &shared, "schools", "store=schools");
    let (address, _) = trusting("schools", &whole, &["the compatibilist school"]);
    let alone = drawn(
        &made,
        &shared,
        "schools",
        &format!("{address}&focus=px-48"),
    );
    let broken: BTreeSet<&str> = subtree(&alone, "svg.span")
        .into_iter()
        .filter(|line| line.starts_with("line.cable") && classes(line).contains(&"broken"))
        .map(|line| part(line, " key=cable ", ' '))
        .collect();
    let verdict = items(&alone, "p.verdict")
        .first()
        .map_or("", |line| part(line, " text=\"", '"'));
    assert!(
        broken.len() == 1
            && !keyed(&alone, "button.mark", "accepted").contains("px-5")
            && verdict.contains("It fails here at “The transfer principle")
            && verdict.contains("the compatibilist school denies it"),
        "the consequence argument under the compatibilist school alone breaks at one premise, \
         the transfer principle, which the scene says that school denies: {alone}"
    );
}

#[test]
fn the_terrain_applies_to_both_texts_by_their_vocabulary_and_draws_each() {
    let path = std::env::var_os("PATH").unwrap();
    let made = scratch("praxis-terrain-vocabulary", &path);
    let shared = stores(&path);
    [("schools", 5_usize), ("schools-2", 3)]
        .iter()
        .for_each(|(store, count)| {
            let folder = shared.join(store);
            let view = folder.join("view");
            let file = std::fs::read_to_string(&view).unwrap();
            let scene = drawn(&made, &shared, store, &format!("store={store}"));
            let named: Vec<(&str, &str)> = items(&scene, "button.school")
                .iter()
                .map(|line| (part(line, " text=\"", '"'), part(line, " key=", ' ')))
                .collect();
            assert!(
                scene.lines().nth(1) == Some(format!("title {store} · terrain").as_str())
                    && keyed(&scene, "button.mark", "mark")
                        == queried(&made, &folder, &view, STATEMENTS)
                    && keyed(&scene, "button.question", "question")
                        == queried(&made, &folder, &view, "goals")
                    && named.len() == *count
                    && named.iter().all(|(name, key)| {
                        file.lines().any(|line| line == format!("key {key} {name}"))
                    }),
                "{store} opens on the terrain with each of its statements, a line for each goal, \
                 and its {count} schools by the names of its view's file: {scene}"
            );
        });
    let picnic = drawn(&made, &shared, "picnic", "store=picnic");
    assert!(
        picnic.lines().nth(1) == Some("title picnic · hood")
            && items(&picnic, "button.mark").is_empty(),
        "the picnic, whose statements are English, declares no cases, so the terrain is not \
         offered and it opens on the hood: {picnic}"
    );
}

#[test]
fn the_contradictions_of_each_trust_of_the_schools_are_those_that_docs_32_lists() {
    let path = std::env::var_os("PATH").unwrap();
    let made = scratch("praxis-terrain-collisions", &path);
    let shared = stores(&path);
    let page = std::fs::read_to_string("../docs/32-schools.md").unwrap();
    let rows: Vec<(&str, Vec<&str>, BTreeSet<String>)> = page
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split_once("` | "))
        .filter(|(store, _)| ["schools", "schools-2"].contains(store))
        .filter_map(|(store, rest)| {
            let (kept, listed) = rest.strip_suffix(" |")?.split_once(" | ")?;
            Some((
                store,
                kept.split(", ").collect(),
                listed
                    .split(", ")
                    .filter(|claim| *claim != "none")
                    .map(str::to_owned)
                    .collect(),
            ))
        })
        .collect();
    assert_eq!(
        rows.len(),
        23,
        "docs/32 lists the contradictions of 23 trusts of the schools: {rows:?}"
    );
    rows.iter().for_each(|(store, kept, listed)| {
        let whole = drawn(&made, &shared, store, &format!("store={store}"));
        let (address, _) = trusting(store, &whole, kept);
        let scene = drawn(&made, &shared, store, &address);
        assert_eq!(
            &keyed(&scene, "svg.fault", "live"),
            listed,
            "{store} trusting {kept:?}: the live fault lines are those that docs/32 lists"
        );
    });
}
