use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

struct Built {
    home: PathBuf,
    release: PathBuf,
}

fn built() -> Built {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    Built {
        home: target.join("examples"),
        release: target.join("release"),
    }
}

fn drawn(built: &Built, store: &str, address: &str) -> String {
    let view = format!("{store}/view");
    let printed = Command::new(built.release.join("praxis"))
        .args(["wui", "--store", store, "--view", &view, "--scene", address])
        .current_dir(&built.home)
        .env("HOME", &built.home)
        .output()
        .unwrap();
    assert!(
        printed.status.success(),
        "--store {store} --scene {address}: {}",
        String::from_utf8_lossy(&printed.stderr)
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

fn key(line: &str) -> &str {
    part(line, " key=", ' ')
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

fn answered(built: &Built, store: &str, at: Option<usize>, query: &str) -> Vec<String> {
    let address = format!(
        "store={store}{}&q={}",
        at.map_or_else(String::new, |at| format!("&at={at}")),
        query.replace(' ', "%20").replace('"', "%22")
    );
    items(&drawn(built, store, &address), "button.claim")
        .iter()
        .map(|line| key(line).to_owned())
        .collect()
}

fn union(names: &[&str]) -> String {
    names
        .iter()
        .map(|name| format!("(image (converse {name}) (image {name} *))"))
        .reduce(|whole, next| format!("(union {whole} {next})"))
        .unwrap_or_default()
}

fn cells_of(scene: &str) -> Vec<&str> {
    subtree(scene, "div.field")
        .into_iter()
        .filter(|line| line.starts_with("button.cell"))
        .collect()
}

#[test]
fn the_river_draws_each_cell_of_the_budget_in_one_place_at_every_position() {
    let built = built();
    let cells: BTreeSet<String> = answered(
        &built,
        "spreadsheet",
        None,
        &union(&["earned", "spent", "cash", "rate", "total"]),
    )
    .into_iter()
    .collect();
    let whole = drawn(&built, "spreadsheet", "store=spreadsheet");
    let total = items(&whole, "button.tick").len();
    let places: Vec<BTreeSet<(String, String)>> = [1, total / 4, total / 2, 3 * total / 4, total]
        .iter()
        .map(|at| {
            let scene = drawn(&built, "spreadsheet", &format!("store=spreadsheet&at={at}"));
            let drawn_cells = cells_of(&scene);
            let keys: BTreeSet<String> = drawn_cells.iter().map(|line| key(line).to_owned()).collect();
            let hidden: BTreeSet<String> = drawn_cells
                .iter()
                .filter(|line| classes(line).contains(&"unborn"))
                .map(|line| key(line).to_owned())
                .collect();
            let born: BTreeSet<String> = answered(&built, "spreadsheet", Some(*at), "*")
                .into_iter()
                .collect();
            let numbered: Vec<&str> = spoken(&subtree(&scene, "section.surface.own.river"))
                .into_iter()
                .filter(|said| said.contains("px-") || !hashes(said).is_empty())
                .collect();
            assert_eq!(
                keys.symmetric_difference(&cells).collect::<Vec<&String>>(),
                Vec::<&String>::new(),
                "position {at}: the river draws each cell of the store and no other claim"
            );
            assert_eq!(
                hidden.symmetric_difference(&(&cells - &born)).collect::<Vec<&String>>(),
                Vec::<&String>::new(),
                "position {at}: a cell not yet in the log keeps its place, hidden"
            );
            assert!(
                numbered.is_empty(),
                "position {at}: no text or title of the river names a claim by its number or \
                 shows a hash: {numbered:?}"
            );
            drawn_cells
                .iter()
                .map(|line| {
                    (
                        key(line).to_owned(),
                        line.rsplit_once(" at=")
                            .map_or_else(String::new, |(_, place)| place.to_owned()),
                    )
                })
                .collect()
        })
        .collect();
    assert!(
        places.windows(2).all(|pair| pair[0] == pair[1]),
        "the river keeps each cell in one place at every position of the log"
    );
}

#[test]
fn the_cells_lit_for_a_formula_cell_in_focus_are_the_premises_of_its_step() {
    let built = built();
    [
        ("spreadsheet", "px-52"),
        ("spreadsheet", "px-53"),
        ("spreadsheet", "px-54"),
        ("spreadsheet", "px-55"),
        ("spreadsheet-2", "px-14"),
        ("spreadsheet-2", "px-15"),
        ("spreadsheet-2", "px-16"),
    ]
    .iter()
    .for_each(|(store, rule)| {
        let derived = answered(
            &built,
            store,
            None,
            &format!("(image conclusion (image (converse premise) \"{rule}\"))"),
        );
        [0, derived.len() / 2, derived.len() - 1]
            .iter()
            .filter_map(|at| derived.get(*at))
            .for_each(|cell| {
                let premises: BTreeSet<String> = answered(
                    &built,
                    store,
                    None,
                    &format!("(image premise (image (converse conclusion) \"{cell}\"))"),
                )
                .into_iter()
                .collect();
                let scene = drawn(&built, store, &format!("store={store}&focus={cell}"));
                let field = subtree(&scene, "div.field");
                let lit: BTreeSet<String> = field
                    .iter()
                    .filter(|line| line.starts_with("button.") && classes(line).contains(&"premise"))
                    .map(|line| key(line).to_owned())
                    .collect();
                let ringed: BTreeSet<String> = field
                    .iter()
                    .filter(|line| {
                        line.starts_with("button.cell") && classes(line).contains(&"premise")
                    })
                    .map(|line| key(line).to_owned())
                    .collect();
                let rays = items(&scene, "line.ray").len();
                let focused = field.iter().any(|line| {
                    line.starts_with("button.cell")
                        && key(line) == cell.as_str()
                        && classes(line).contains(&"focus")
                });
                let shares: BTreeSet<String> = subtree(&scene, "div.shares")
                    .iter()
                    .filter(|line| line.starts_with("button.cell"))
                    .map(|line| key(line).to_owned())
                    .collect();
                let caption = items(&scene, "p.caption")
                    .first()
                    .map_or("", |line| part(line, " text=\"", '"'));
                assert!(
                    lit == premises,
                    "{store}: the claims that the river lights for {cell} in focus, {lit:?}, are \
                     the premises of its step, {premises:?}"
                );
                assert!(
                    focused && rays == ringed.len() && ringed.len() + 1 == premises.len(),
                    "{store}: {cell} in focus, {focused}, with {rays} lines from the {} cells \
                     {ringed:?} that its value rests on",
                    ringed.len()
                );
                assert!(
                    shares
                        .iter()
                        .all(|share| share == cell || premises.contains(share)),
                    "{store}: the lengths laid out under the river are {cell} and its premises: \
                     {shares:?}"
                );
                assert!(
                    !caption.contains("px-") && hashes(caption).is_empty(),
                    "{store}: the line under the river says why {cell} has its value: {caption}"
                );
            });
    });
}
