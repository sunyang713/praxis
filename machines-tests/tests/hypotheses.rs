use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

const INVESTIGATIONS: [&str; 2] = ["hypotheses", "hypotheses-2"];

struct Built {
    stores: PathBuf,
    release: PathBuf,
}

fn built() -> Built {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    Built {
        stores: target.join("examples"),
        release: target.join("release"),
    }
}

fn praxis(built: &Built, args: &[&str]) -> String {
    let ran = Command::new(built.release.join("praxis"))
        .args(args)
        .current_dir(&built.stores)
        .output()
        .unwrap();
    assert!(ran.status.success(), "praxis {args:?}: {ran:?}");
    String::from_utf8(ran.stdout).unwrap()
}

fn scene(built: &Built, store: &str, address: &str) -> String {
    let view = format!("{store}/view");
    let full = format!("store={store}{address}");
    praxis(
        built,
        &["wui", "--store", store, "--view", &view, "--scene", &full],
    )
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

fn key(line: &str) -> &str {
    part(line, " key=", ' ')
}

fn premised(scene: &str) -> BTreeSet<String> {
    scene
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("button.") && classes(line).contains(&"premise"))
        .map(|line| key(line).to_owned())
        .collect()
}

fn queried(built: &Built, store: &str, term: &str) -> BTreeSet<String> {
    let view = format!("{store}/view");
    praxis(built, &["query", "--store", store, "--view", &view, term])
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_premises_that_the_elimination_draws_for_a_focused_refutation_are_those_of_the_store() {
    let built = built();
    INVESTIGATIONS.iter().for_each(|store| {
        let end = scene(&built, store, "");
        let cuts: Vec<String> = items(&end, "line.blade")
            .iter()
            .map(|line| key(line).to_owned())
            .collect();
        cuts.iter().for_each(|cut| {
            let focused = scene(&built, store, &format!("&focus={cut}"));
            assert_eq!(
                premised(&focused),
                queried(&built, store, &format!("(image premise \"{cut}\")")),
                "{store}: the premises drawn for the cut {cut} in focus are its premises"
            );
        });
        items(&end, "button.core").iter().for_each(|line| {
            let denial = key(line);
            let focused = scene(&built, store, &format!("&focus={denial}"));
            assert_eq!(
                premised(&focused),
                queried(
                    &built,
                    store,
                    &format!("(image premise (image (converse conclusion) \"{denial}\"))")
                ),
                "{store}: the premises drawn for the refutation {denial} in focus are those of \
                 the claims that conclude it"
            );
        });
    });
}
