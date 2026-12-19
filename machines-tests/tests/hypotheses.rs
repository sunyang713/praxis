use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Investigation {
    store: &'static str,
    hypotheses: usize,
    evidence: usize,
    claims: usize,
    actions: usize,
}

const INVESTIGATIONS: [Investigation; 2] = [
    Investigation {
        store: "hypotheses",
        hypotheses: 5,
        evidence: 27,
        claims: 83,
        actions: 157,
    },
    Investigation {
        store: "hypotheses-2",
        hypotheses: 4,
        evidence: 10,
        claims: 45,
        actions: 82,
    },
];

const STANDINGS: [&str; 3] = ["stands", "fallen", "concluded"];

struct Built {
    stores: PathBuf,
    home: PathBuf,
    release: PathBuf,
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

fn built(path: &std::ffi::OsStr) -> Built {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let release = target.join("release");
    let tmp = target.join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let inputs: String = ssh_key::HashAlg::Sha256
        .digest(
            &std::iter::once(PathBuf::from("../examples/make"))
                .chain(INVESTIGATIONS.iter().flat_map(|investigation| {
                    files(&Path::new("../examples").join(investigation.store))
                }))
                .chain(["praxis", "smt-decides", "refute"].map(|program| release.join(program)))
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
    let lock = std::fs::File::create(tmp.join("praxis-hypotheses.lock")).unwrap();
    lock.lock().unwrap();
    let dir = tmp.join("praxis-hypotheses");
    let marker = dir.join(".inputs");
    (std::fs::read_to_string(&marker).ok().as_deref() != Some(inputs.as_str())).then(|| {
        dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
        let examples = dir.join("examples");
        INVESTIGATIONS.iter().for_each(|investigation| {
            copied(
                &Path::new("../examples").join(investigation.store),
                &examples.join(investigation.store),
            );
        });
        std::fs::copy("../examples/make", examples.join("make")).unwrap();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        let made = Command::new(examples.join("make"))
            .arg(dir.join("stores"))
            .current_dir(&dir)
            .env("HOME", dir.join("home"))
            .env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(release.clone()).chain(std::env::split_paths(path)),
                )
                .unwrap(),
            )
            .output()
            .unwrap();
        assert!(
            made.status.success(),
            "examples/make of the two investigations: {made:?}"
        );
        std::fs::write(&marker, &inputs).unwrap();
    });
    Built {
        stores: dir.join("stores"),
        home: dir.join("home"),
        release,
    }
}

fn praxis(built: &Built, args: &[&str]) -> String {
    let ran = Command::new(built.release.join("praxis"))
        .args(args)
        .current_dir(&built.stores)
        .env("HOME", &built.home)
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

fn subtree<'a>(scene: &'a str, head: &str) -> Vec<&'a str> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let from: Vec<&str> = scene
        .lines()
        .skip_while(|line| !line.trim_start().starts_with(head))
        .collect();
    from.split_first().map_or_else(Vec::new, |(parent, rest)| {
        std::iter::once(*parent)
            .chain(
                rest.iter()
                    .take_while(|line| depth(line) > depth(parent))
                    .copied(),
            )
            .collect()
    })
}

fn standing(scene: &str) -> BTreeMap<String, String> {
    items(scene, "div.body")
        .iter()
        .map(|line| {
            (
                key(line).to_owned(),
                STANDINGS
                    .iter()
                    .find(|word| classes(line).contains(word))
                    .map_or("", |word| word)
                    .to_owned(),
            )
        })
        .collect()
}

fn said(scene: &str) -> String {
    items(scene, "p.say")
        .iter()
        .map(|line| part(line, " text=\"", '"'))
        .collect::<Vec<&str>>()
        .join(" ")
}

fn titled<'a>(scene: &'a str, head: &str, words: &str) -> &'a str {
    items(scene, head)
        .into_iter()
        .find(|line| line.contains(words))
        .map(key)
        .unwrap_or_else(|| panic!("no {head} says {words}: {scene}"))
}

fn named(scene: &str) -> BTreeMap<String, String> {
    scene
        .lines()
        .map(str::trim_start)
        .fold(
            (String::new(), BTreeMap::new()),
            |(body, found): (String, BTreeMap<String, String>), line| match (
                line.starts_with("div.body"),
                line.starts_with("button.name"),
            ) {
                (true, _) => (key(line).to_owned(), found),
                (false, true) => {
                    let held = found
                        .into_iter()
                        .chain([(body.clone(), key(line).to_owned())])
                        .collect();
                    (body, held)
                }
                (false, false) => (body, found),
            },
        )
        .1
}

fn machine(built: &Built, store: &str, name: &str) -> String {
    std::fs::read_to_string(built.stores.join(store).join("view"))
        .unwrap()
        .lines()
        .find_map(|line| {
            line.strip_prefix("machine ")
                .and_then(|rest| rest.split_once(' '))
                .filter(|(_, called)| *called == name)
                .map(|(hash, _)| hash.to_owned())
        })
        .unwrap_or_else(|| panic!("the view of {store} names no machine {name}"))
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
fn each_investigation_is_built_from_text_and_z3_proves_every_claim_with_premises() {
    let built = built(&std::env::var_os("PATH").unwrap());
    INVESTIGATIONS.iter().for_each(|investigation| {
        let store = investigation.store;
        let text =
            std::fs::read_to_string(Path::new("../examples").join(store).join("claims")).unwrap();
        assert!(
            !text.lines().any(|line| line.starts_with("premises ")),
            "{store}: the text writes no claim with premises; the strategy refute writes each"
        );
        let solver = machine(&built, store, "the z3 solver");
        let unproved = queried(
            &built,
            store,
            &format!("(minus (image (converse premise) *) (image (converse accept) \"{solver}\"))"),
        );
        assert!(
            unproved.is_empty(),
            "{store}: the z3 solver proved every claim with premises, and these it did not: \
             {unproved:?}"
        );
        assert_eq!(
            (
                queried(&built, store, "*").len(),
                items(&scene(&built, store, ""), "button.tick").len()
            ),
            (investigation.claims, investigation.actions),
            "{store}: the claims and the actions of its log"
        );
    });
}

#[test]
fn the_elimination_draws_the_investigation_at_several_positions_and_under_two_trusts() {
    let built = built(&std::env::var_os("PATH").unwrap());
    let end = scene(&built, "hypotheses", "");
    let ticks = items(&end, "button.tick");
    let first = |words: &str| {
        ticks
            .iter()
            .position(|tick| part(tick, " title=\"", '"').contains(words))
            .unwrap_or_else(|| panic!("no action says {words}"))
            + 1
    };
    let posed = first("wrote: One engine, the left, lost power.") - 1;
    let teardown = first("the engine maker proved") - 1;
    let all = |word: &str| {
        (1..=5)
            .map(|rank| (format!("body-{rank}"), word.to_owned()))
            .collect::<BTreeMap<String, String>>()
    };
    let only = |pairs: &[(usize, &str)]| {
        (1..=5)
            .map(|rank| {
                (
                    format!("body-{rank}"),
                    pairs
                        .iter()
                        .find(|(held, _)| *held == rank)
                        .map_or("fallen", |(_, word)| word)
                        .to_owned(),
                )
            })
            .collect::<BTreeMap<String, String>>()
    };
    let at_posed = scene(&built, "hypotheses", &format!("&at={posed}"));
    assert_eq!(
        standing(&at_posed),
        all("stands"),
        "before the first item of evidence, every hypothesis stands"
    );
    assert!(
        items(&at_posed, "button.hub")
            .iter()
            .any(|line| line.contains(" text=\"5 stand\"")),
        "the hub counts the five that stand: {at_posed}"
    );
    let before = scene(&built, "hypotheses", &format!("&at={teardown}"));
    assert_eq!(
        standing(&before),
        only(&[(3, "stands"), (4, "stands")]),
        "before the engine maker's teardown, the pump and the control both stand"
    );
    assert_eq!(
        standing(&end),
        only(&[(3, "concluded")]),
        "at the end, the failed fuel pump alone stands, at the centre"
    );
    let maker = machine(&built, "hypotheses", "the engine maker");
    let without_maker = scene(&built, "hypotheses", &format!("&drop=machine:{maker}"));
    assert_eq!(
        standing(&without_maker),
        only(&[(3, "stands"), (4, "stands")]),
        "not trusting the engine maker restores the one hypothesis that only its evidence refuted"
    );
    let witness = machine(&built, "hypotheses", "a witness under the climb");
    let without_witness = scene(&built, "hypotheses", &format!("&drop=machine:{witness}"));
    assert_eq!(
        standing(&without_witness),
        only(&[(3, "concluded")]),
        "not trusting the witness restores nothing, since other evidence cuts what it cut"
    );
    assert!(
        items(&end, "button.evidence")
            .iter()
            .any(|line| classes(line).contains(&"contested"))
            && !items(&without_witness, "button.evidence")
                .iter()
                .any(|line| classes(line).contains(&"contested")),
        "the witness and the tower's camera contest one item, and without the witness none is \
         contested"
    );
    let misread = titled(&end, "button.evidence", "880 kg/h");
    assert!(
        items(&end, "button.evidence")
            .iter()
            .any(|line| key(line) == misread && classes(line).contains(&"aside")),
        "the view sets the quick-access recorder's misread fuel flow aside"
    );
    let restored = scene(&built, "hypotheses", &format!("&restore={misread}"));
    assert_eq!(
        standing(&restored),
        all("fallen"),
        "with the misread fuel flow restored, every hypothesis is refuted"
    );
    assert!(
        items(&restored, "button.hub")
            .iter()
            .any(|line| classes(line).contains(&"contradiction"))
            && !items(&restored, "line.arc").is_empty()
            && items(&restored, "line.arc")
                .iter()
                .all(|line| classes(line).contains(&"contradiction")),
        "the hub and the two readings of the fuel flow are in a contradiction: {restored}"
    );
    assert!(
        !items(&end, "line.arc").is_empty()
            && items(&end, "line.arc")
                .iter()
                .all(|line| !classes(line).contains(&"contradiction")),
        "with the misread fuel flow set aside, the two readings are in no contradiction"
    );
}

#[test]
fn the_elimination_applies_to_both_investigations_by_their_vocabulary_and_draws_each() {
    let built = built(&std::env::var_os("PATH").unwrap());
    INVESTIGATIONS.iter().for_each(|investigation| {
        let store = investigation.store;
        let drawn = scene(&built, store, "");
        assert!(
            !items(&drawn, "section.surface.own.elimination").is_empty(),
            "{store} opens on the elimination: {drawn}"
        );
        assert_eq!(
            (
                items(&drawn, "div.body").len(),
                items(&drawn, "button.evidence").len()
            ),
            (investigation.hypotheses, investigation.evidence),
            "{store}: a body for each hypothesis and a mark for each item of evidence"
        );
        let held = standing(&drawn);
        assert_eq!(
            (
                held.values().filter(|word| *word == "concluded").count(),
                held.values().filter(|word| *word == "fallen").count()
            ),
            (1, investigation.hypotheses - 1),
            "{store}: at the end exactly one hypothesis remains: {held:?}"
        );
        assert!(
            !items(&drawn, "line.blade.live").is_empty(),
            "{store}: the cuts are drawn"
        );
        let hood = scene(&built, store, "&hood=1");
        assert!(
            !items(&hood, "section.surface.hood").is_empty(),
            "{store}: the hood is under the elimination"
        );
    });
}

#[test]
fn the_premises_that_the_elimination_draws_for_a_focused_refutation_are_those_of_the_store() {
    let built = built(&std::env::var_os("PATH").unwrap());
    INVESTIGATIONS.iter().for_each(|investigation| {
        let store = investigation.store;
        let end = scene(&built, store, "");
        let cuts: Vec<String> = items(&end, "line.blade")
            .iter()
            .map(|line| key(line).to_owned())
            .collect();
        assert!(cuts.len() > 3, "{store} draws its cuts: {cuts:?}");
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

#[test]
fn the_focused_claim_is_explained_in_the_scene_by_the_evidence_and_the_sources_that_cut_it() {
    let built = built(&std::env::var_os("PATH").unwrap());
    let end = scene(&built, "hypotheses", "");
    let names = named(&end);
    let control = said(&scene(
        &built,
        "hypotheses",
        &format!("&focus={}", names.get("body-4").unwrap()),
    ));
    [
        "is refuted: accepted evidence contradicts 3 of the 4 facts that it entails",
        "The engine maker reported “The engine control's memory holds no fault code.”",
        "against “A control fault entails a fault code in the engine control's memory.”",
        "Every cut comes from the engine maker: if it were not trusted, “A fault of its control \
         shut the left engine down.” would stand again.",
        "would cut it too, but the item is set aside here",
    ]
    .iter()
    .for_each(|words| assert!(control.contains(words), "{words:?} is not in: {control}"));
    let pump = said(&scene(
        &built,
        "hypotheses",
        &format!("&focus={}", names.get("body-3").unwrap()),
    ));
    [
        "alone stands, so it is concluded",
        "It rests on evidence from",
        "If the engine maker were not trusted, “A fault of its control shut the left engine \
         down.” would stand again.",
    ]
    .iter()
    .for_each(|words| assert!(pump.contains(words), "{words:?} is not in: {pump}"));
    let flame = titled(&end, "button.evidence", "A flame came from the left engine");
    let witnessed = said(&scene(&built, "hypotheses", &format!("&focus={flame}")));
    [
        "A witness under the climb reported “A flame came from the left engine at the loss.”",
        "It is contested: the tower's camera did not confirm it",
        "It cuts “Water in the fuel starved the left engine.”",
    ]
    .iter()
    .for_each(|words| {
        assert!(
            witnessed.contains(words),
            "{words:?} is not in: {witnessed}"
        )
    });
    let torque = titled(&end, "button.evidence", "91 percent torque");
    let fits = said(&scene(&built, "hypotheses", &format!("&focus={torque}")));
    assert!(
        fits.contains("It fits every hypothesis, so it cuts none"),
        "an item that refutes nothing is said to decide nothing: {fits}"
    );
}

#[test]
fn no_text_or_title_of_the_elimination_shows_a_hash_or_the_number_of_a_claim() {
    let built = built(&std::env::var_os("PATH").unwrap());
    INVESTIGATIONS.iter().for_each(|investigation| {
        let store = investigation.store;
        let end = scene(&built, store, "");
        let claims: Vec<String> = [
            "button.name",
            "button.core",
            "button.facet",
            "button.evidence",
            "button.rule",
            "button.hub",
        ]
        .iter()
        .flat_map(|head| items(&end, head))
        .map(|line| key(line).to_owned())
        .collect();
        assert!(claims.len() > 10, "{store} draws its claims: {claims:?}");
        [
            String::new(),
            "&at=1".to_owned(),
            format!("&at={}", investigation.actions / 2),
        ]
        .into_iter()
        .chain(claims.iter().map(|claim| format!("&focus={claim}")))
        .for_each(|address| {
            let drawn = scene(&built, store, &address);
            let found: Vec<String> = subtree(&drawn, "section.surface.own")
                .iter()
                .flat_map(|line| {
                    [" text=\"", " title=\""]
                        .iter()
                        .filter(|head| line.contains(*head))
                        .map(|head| part(line, head, '"'))
                        .collect::<Vec<&str>>()
                })
                .flat_map(|text| hashes(text).into_iter().chain(numbers(text)))
                .map(str::to_owned)
                .collect();
            assert!(
                found.is_empty(),
                "{store} {address}: the elimination shows a hash or a claim's number: {found:?}"
            );
        });
    });
}
