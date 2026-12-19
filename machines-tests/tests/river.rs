use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const SHEETS: [&str; 2] = ["spreadsheet", "spreadsheet-2"];

struct Built {
    home: PathBuf,
    release: PathBuf,
    report: String,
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

fn built(path: &OsStr, clock: &dyn Fn() -> Instant) -> Built {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let release = target.join("release");
    let tmp = target.join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let examples = Path::new("../examples");
    let inputs: String = ssh_key::HashAlg::Sha256
        .digest(
            &SHEETS
                .iter()
                .flat_map(|sheet| files(&examples.join(sheet)))
                .chain([examples.join("make")])
                .chain(["praxis", "smt-decides", "recalculate"].map(|program| release.join(program)))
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
    let lock = std::fs::File::create(tmp.join("praxis-river.lock")).unwrap();
    lock.lock().unwrap();
    let home = tmp.join("praxis-river");
    let marker = home.join(".inputs");
    let report = (std::fs::read_to_string(&marker).ok().as_deref() != Some(inputs.as_str())).then(|| {
        home.exists().then(|| std::fs::remove_dir_all(&home).unwrap());
        let copies = home.join("examples");
        SHEETS
            .iter()
            .for_each(|sheet| copied(&examples.join(sheet), &copies.join(sheet)));
        std::fs::copy(examples.join("make"), copies.join("make")).unwrap();
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        let keyed = Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
            .arg(home.join(".ssh").join("id_ed25519"))
            .status()
            .unwrap();
        assert!(keyed.success(), "ssh-keygen: {keyed}");
        let began = clock();
        let made = Command::new(copies.join("make"))
            .arg(&home)
            .current_dir(&home)
            .env("HOME", &home)
            .env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(release.clone()).chain(std::env::split_paths(path)),
                )
                .unwrap(),
            )
            .output()
            .unwrap();
        let took = began.elapsed();
        let traced = String::from_utf8_lossy(&made.stderr).into_owned();
        let turns: Vec<&str> = traced
            .lines()
            .filter(|line| line.contains(" took ") || line.starts_with("recalculate"))
            .collect();
        let slowest: BTreeSet<(String, &str)> = turns
            .iter()
            .filter_map(|line| {
                line.split_once(" took ")
                    .and_then(|(_, rest)| rest.split_once(" ms"))
                    .and_then(|(ms, _)| ms.parse::<f64>().ok())
                    .map(|ms| (format!("{ms:014.3}"), *line))
            })
            .collect();
        assert!(
            made.status.success(),
            "examples/make of the two budgets failed; its last lines: {:?}",
            traced.lines().rev().take(12).collect::<Vec<&str>>()
        );
        std::fs::write(&marker, &inputs).unwrap();
        format!(
            "examples/make built the two budgets in {:.1} s, with {} turns of the strategy; the \
             slowest: {:?}",
            took.as_secs_f64(),
            turns.len(),
            slowest.iter().rev().take(4).map(|(_, line)| *line).collect::<Vec<&str>>()
        )
    });
    Built {
        home,
        release,
        report: report.unwrap_or_else(|| "examples/make built the two budgets before".to_owned()),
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
fn the_budgets_hold_the_claims_and_the_actions_of_their_text_and_their_recalculation() {
    let built = built(&std::env::var_os("PATH").unwrap(), &Instant::now);
    eprintln!("{}", built.report);
    let counted: Vec<(usize, usize)> = SHEETS
        .iter()
        .map(|store| {
            let scene = drawn(&built, store, &format!("store={store}"));
            (
                answered(&built, store, None, "*").len(),
                items(&scene, "button.tick").len(),
            )
        })
        .collect();
    assert_eq!(
        counted,
        [(185, 311), (50, 84)],
        "the bakery's budget holds 185 claims and 311 actions, and the household's 50 claims and \
         84 actions"
    );
}

#[test]
fn the_river_draws_each_cell_of_the_budget_in_one_place_at_every_position() {
    let built = built(&std::env::var_os("PATH").unwrap(), &Instant::now);
    eprintln!("{}", built.report);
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
    assert!(
        cells.len() > 100 && total > 200,
        "the budget holds {} cells and {total} actions",
        cells.len()
    );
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
                scene.lines().nth(1),
                Some("title spreadsheet · river"),
                "position {at}: the budget opens on the river"
            );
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
    let built = built(&std::env::var_os("PATH").unwrap(), &Instant::now);
    eprintln!("{}", built.report);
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
        assert!(
            derived.len() > 2,
            "{store}: the formula {rule} derives {derived:?}"
        );
        [0, derived.len() / 2, derived.len() - 1]
            .iter()
            .for_each(|at| {
                let cell = &derived[*at];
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
                    premises.len() > 1 && lit == premises,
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
                    !shares.is_empty()
                        && shares
                            .iter()
                            .all(|share| share == cell || premises.contains(share)),
                    "{store}: the lengths laid out under the river are {cell} and its premises: \
                     {shares:?}"
                );
                assert!(
                    caption.contains("formula")
                        && !caption.contains("px-")
                        && hashes(caption).is_empty(),
                    "{store}: the line under the river says why {cell} has its value: {caption}"
                );
            });
    });
}

#[test]
fn the_river_applies_to_both_budgets_by_their_vocabulary_and_draws_each() {
    let built = built(&std::env::var_os("PATH").unwrap(), &Instant::now);
    eprintln!("{}", built.report);
    [
        ("spreadsheet", 12, &["earned", "spent", "cash", "rate", "total"][..]),
        ("spreadsheet-2", 6, &["earned", "spent", "cash", "total"][..]),
    ]
    .iter()
    .for_each(|(store, months, names)| {
        let scene = drawn(&built, store, &format!("store={store}"));
        let cells: BTreeSet<String> = answered(&built, store, None, &union(names))
            .into_iter()
            .collect();
        let keys: BTreeSet<String> = cells_of(&scene)
            .iter()
            .map(|line| key(line).to_owned())
            .collect();
        assert!(
            scene.lines().nth(1) == Some(format!("title {store} · river").as_str())
                && !items(&scene, "section.surface.own.river").is_empty()
                && items(&scene, "section.surface.hood").is_empty()
                && items(&scene, "button.pick").is_empty()
                && items(&scene, "span.month").len() == *months
                && !cells.is_empty()
                && keys == cells,
            "{store} opens on the river, the one view that its vocabulary offers, with its \
             {months} months and each of its {} cells: {:?}",
            cells.len(),
            keys.symmetric_difference(&cells).collect::<Vec<&String>>()
        );
    });
}

#[test]
fn the_river_draws_the_contested_figure_the_correction_and_the_broken_condition() {
    let built = built(&std::env::var_os("PATH").unwrap(), &Instant::now);
    eprintln!("{}", built.report);
    let classed = |scene: &str, claim: &str| -> Vec<String> {
        subtree(scene, "div.field")
            .iter()
            .find(|line| line.starts_with("button.") && key(line) == claim)
            .map_or_else(Vec::new, |line| {
                classes(line).iter().map(|class| (*class).to_owned()).collect()
            })
    };
    let has = |scene: &str, claim: &str, class: &str| {
        classed(scene, claim).iter().any(|held| held == class)
    };
    let end = drawn(&built, "spreadsheet", "store=spreadsheet");
    let field = subtree(&end, "div.field");
    let any = |class: &str| field.iter().any(|line| classes(line).contains(&class));
    assert!(
        has(&end, "px-4", "contested")
            && has(&end, "px-14", "contested")
            && has(&end, "px-4", "chosen")
            && has(&end, "px-14", "other"),
        "the owner's and the bookkeeper's figures for March are both contested, and the river \
         is drawn on the owner's: {:?} {:?}",
        classed(&end, "px-4"),
        classed(&end, "px-14")
    );
    assert!(
        has(&end, "px-38", "aside") && has(&end, "px-39", "chosen") && has(&end, "px-39", "accepted"),
        "the corrected wages of December replace the figure set aside: {:?} {:?}",
        classed(&end, "px-38"),
        classed(&end, "px-39")
    );
    assert!(
        has(&end, "px-56", "floor")
            && has(&end, "px-56", "contradiction")
            && any("broken")
            && any("forked"),
        "the bank's condition is the floor, in a contradiction where the bookkeeper's branch \
         runs below it: {:?}, broken {}, forked {}",
        classed(&end, "px-56"),
        any("broken"),
        any("forked")
    );
    assert!(
        has(&end, "px-58", "lid") && has(&end, "px-58", "derived"),
        "the year balances, under the lid of the year: {:?}",
        classed(&end, "px-58")
    );
    let other = drawn(&built, "spreadsheet", "store=spreadsheet&focus=px-14");
    let caption = items(&other, "p.caption")
        .first()
        .map_or("", |line| part(line, " text=\"", '"'));
    assert!(
        has(&other, "px-14", "chosen")
            && has(&other, "px-4", "other")
            && has(&other, "px-14", "focus")
            && caption.contains("contested"),
        "focus on the bookkeeper's figure redraws the river on it: {:?} {:?} {caption}",
        classed(&other, "px-14"),
        classed(&other, "px-4")
    );
    let fallen = drawn(&built, "spreadsheet", "store=spreadsheet&focus=px-2");
    let darkened = cells_of(&fallen)
        .iter()
        .filter(|line| classes(line).contains(&"fall"))
        .count();
    let said = items(&fallen, "p.caption")
        .first()
        .map_or("", |line| part(line, " text=\"", '"'));
    assert!(
        darkened > 2 && said.contains("would stop being accepted"),
        "a figure in focus shows the {darkened} cells that would stop being accepted if it were \
         set aside: {said}"
    );
}
