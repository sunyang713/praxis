use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

const CLASSES: [(&str, &str); 5] = [
    (
        "contradiction",
        "fill:#f8d7da,stroke:#c0392b,stroke-width:3px,color:#000",
    ),
    ("contested", "fill:#fff3cd,stroke:#b58900,color:#000"),
    (
        "revised",
        "fill:#e2e3e5,stroke:#6c757d,stroke-dasharray:4 3,color:#000",
    ),
    ("accepted", "fill:#d4edda,stroke:#2e7d32,color:#000"),
    ("notaccepted", "fill:#e2e3e5,stroke:#6c757d,color:#000"),
];

struct Scratch {
    home: PathBuf,
    store: PathBuf,
    path: OsString,
}

struct Claim {
    label: String,
    reading: String,
    body: String,
}

struct View<'a> {
    named: &'a str,
    title: &'a str,
    term: &'a str,
    machines: &'a [(String, &'a str)],
}

fn scratch(name: &str, target: &Path, path: &OsString) -> Scratch {
    let dir = target.join("tmp").join(format!("praxis-diagram-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let (home, bin, store) = (dir.join("home"), dir.join("bin"), dir.join("store"));
    [&home.join(".ssh"), &bin, &store]
        .iter()
        .for_each(|folder| std::fs::create_dir_all(folder).unwrap());
    std::os::unix::fs::symlink(target.join("release").join("praxis"), bin.join("praxis")).unwrap();
    let keyed = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(keyed.success(), "ssh-keygen: {keyed}");
    Scratch {
        home,
        store,
        path: std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(path)))
            .unwrap(),
    }
}

fn shell(scratch: &Scratch, script: &str) -> String {
    let ran = Command::new("sh")
        .args(["-e", "-c", script])
        .current_dir(&scratch.store)
        .env("HOME", &scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap();
    assert!(ran.status.success(), "{script}: {ran:?}");
    String::from_utf8(ran.stdout).unwrap()
}

fn block<'a>(text: &'a str, opening: &str) -> &'a str {
    text.split_once(opening)
        .and_then(|(_, rest)| rest.split_once("```"))
        .map(|(block, _)| block)
        .unwrap_or_else(|| panic!("no block opens with {opening:?}"))
}

fn titled<'a>(page: &'a str, title: &str) -> &'a str {
    page.split("```mermaid\n")
        .skip(1)
        .filter_map(|rest| rest.split_once("```").map(|(block, _)| block))
        .find(|block| block.contains(&format!("  accTitle: {title}\n")))
        .unwrap_or_else(|| panic!("no diagram has the title {title:?}"))
}

fn node(label: &str) -> String {
    label.replace(['-', ' '], "")
}

fn query(scratch: &Scratch, named: &str, term: &str) -> Vec<String> {
    shell(scratch, &format!("praxis query --view {named} '{term}'"))
        .lines()
        .map(str::to_owned)
        .collect()
}

fn diagram(scratch: &Scratch, view: &View<'_>) -> String {
    let claims: Vec<Claim> = query(scratch, view.named, view.term)
        .iter()
        .map(|line| {
            let (label, rest) = line.split_once(" [").unwrap();
            let (reading, body) = rest.split_once("] ").unwrap();
            Claim {
                label: label.to_owned(),
                reading: reading.to_owned(),
                body: body.to_owned(),
            }
        })
        .collect();
    let drawn = |label: &str| claims.iter().any(|claim| claim.label == label);
    let named: Vec<(String, &str)> = view
        .machines
        .iter()
        .map(|(file, name)| {
            (
                shell(scratch, &format!("shasum -a 256 {file}"))
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .to_owned(),
                *name,
            )
        })
        .collect();
    let class = |reading: &str| {
        [
            ("in a contradiction", "contradiction"),
            ("contested", "contested"),
            ("revised", "revised"),
        ]
        .iter()
        .find(|(word, _)| reading.contains(word))
        .map_or(
            if reading.starts_with("accepted") {
                "accepted"
            } else {
                "notaccepted"
            },
            |(_, class)| class,
        )
    };
    let nodes = claims.iter().map(|claim| {
        let extra: Vec<&str> = claim
            .reading
            .split(", ")
            .filter(|part| {
                !["accepted", "not accepted"].contains(part)
                    && !part.starts_with("not accepted without")
                    && !part.starts_with("revised by")
            })
            .collect();
        let (words, open, close) = match claim.body.strip_prefix('{') {
            None => (
                format!("{}: {}", claim.label, claim.body.replace('"', "#quot;")),
                "[\"",
                "\"]",
            ),
            Some(rest) if rest.ends_with(", no conclusion") => {
                (format!("{}: NOT", claim.label), "{{\"", "\"}}")
            }
            Some(_) => (claim.label.clone(), "([\"", "\"])"),
        };
        let text = if extra.is_empty() {
            words
        } else {
            format!("{words}<br/>{}", extra.join(", "))
        };
        format!(
            "  {}{open}{text}{close}:::{}",
            node(&claim.label),
            class(&claim.reading)
        )
    });
    let structure = claims.iter().flat_map(|claim| {
        claim
            .body
            .strip_prefix('{')
            .and_then(|rest| rest.split_once('}'))
            .map_or_else(Vec::new, |(premises, rest)| {
                premises
                    .split(", ")
                    .filter(|premise| drawn(premise))
                    .map(|premise| format!("  {} --> {}", node(premise), node(&claim.label)))
                    .chain(
                        rest.strip_prefix(" ⇒ ")
                            .filter(|conclusion| drawn(conclusion))
                            .map(|conclusion| {
                                format!("  {} --> {}", node(&claim.label), node(conclusion))
                            }),
                    )
                    .collect()
            })
    });
    let revisions = claims.iter().filter_map(|claim| {
        claim
            .reading
            .strip_prefix("revised by ")
            .filter(|revision| drawn(revision))
            .map(|revision| {
                format!(
                    "  {} -. revised by .-> {}",
                    node(&claim.label),
                    node(revision)
                )
            })
    });
    let assigned: Vec<(String, &str, &str)> = claims
        .iter()
        .flat_map(|claim| {
            let on = |relation: &str| {
                query(
                    scratch,
                    view.named,
                    &format!("(image {relation} \"{}\")", claim.label),
                )
            };
            let (accepts, rejects) = (on("accept"), on("reject"));
            on("assignment")
                .into_iter()
                .filter_map(|line| {
                    let hash = line.strip_prefix("machine ")?;
                    let name = named.iter().find(|(id, _)| id == hash)?.1;
                    let outcome = match (accepts.contains(&line), rejects.contains(&line)) {
                        (true, _) => "proved",
                        (false, true) => "not proved",
                        (false, false) => "unsigned",
                    };
                    Some((claim.label.clone(), name, outcome))
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let machine_nodes = named
        .iter()
        .filter(|(_, name)| assigned.iter().any(|(_, used, _)| used == name))
        .map(|(_, name)| format!("  {}[[\"{name}\"]]", node(name)));
    let assignments = assigned
        .iter()
        .map(|(label, name, outcome)| format!("  {} ---|{outcome}| {}", node(label), node(name)));
    let used: Vec<&str> = claims.iter().map(|claim| class(&claim.reading)).collect();
    let classes = CLASSES
        .iter()
        .filter(|(name, _)| used.contains(name))
        .map(|(name, style)| format!("  classDef {name} {style}"));
    [
        "flowchart LR".to_owned(),
        format!("  accTitle: {}", view.title),
    ]
    .into_iter()
    .chain(nodes)
    .chain(machine_nodes)
    .chain(structure)
    .chain(revisions)
    .chain(assignments)
    .chain(classes)
    .map(|line| format!("{line}\n"))
    .collect()
}

fn differences(scratch: &Scratch, checked: &[(&str, &str, String)]) -> Vec<String> {
    checked
        .iter()
        .filter_map(|(page, title, drawn)| {
            let text = std::fs::read_to_string(format!("../docs/{page}")).unwrap();
            let shown = titled(&text, title);
            (shown != drawn).then(|| {
                let kept = scratch
                    .store
                    .with_file_name(format!("{}.mmd", title.replace(' ', "-")));
                std::fs::write(&kept, drawn).unwrap();
                format!(
                    "docs/{page}'s diagram {title:?} shows:\n{shown}\nand its store draws, as {} holds:\n{drawn}",
                    kept.display()
                )
            })
        })
        .collect()
}

fn missed(scratch: &Scratch, checked: &[(&str, &str, String)]) {
    let missed = differences(scratch, checked);
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}

#[test]
fn the_first_stores_diagram_is_drawn_from_its_store() {
    let page = std::fs::read_to_string("../docs/03-first-store.md").unwrap();
    let made = scratch(
        "first-store",
        &std::fs::canonicalize("../target").expect("the target directory"),
        &std::env::var_os("PATH").unwrap(),
    );
    shell(&made, block(&page, "```sh\n"));
    let title = "The first store after the work";
    let drawn = diagram(
        &made,
        &View {
            named: "default",
            title,
            term: "*",
            machines: &[("sum".to_owned(), "sum")],
        },
    );
    missed(&made, &[("03-first-store.md", title, drawn)]);
}

#[test]
fn the_fleets_diagrams_are_drawn_from_the_fleet_sample() {
    let page = std::fs::read_to_string("../docs/19-fleet.md").unwrap();
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let sample = std::fs::canonicalize("../sample").expect("the sample directory");
    let made = scratch("fleet", &target, &std::env::var_os("PATH").unwrap());
    let run = block(&page, "```sh\n")
        .replace("/tmp/fleet", &made.store.display().to_string())
        .replace(
            "make -C sample",
            &format!(
                "make -C {} MACHINES={}",
                sample.display(),
                target.join("release").display()
            ),
        );
    let lines: Vec<&str> = run.lines().filter(|line| !line.contains('<')).collect();
    let changed = lines
        .iter()
        .position(|line| line.contains(" change "))
        .unwrap();
    let machines = [
        (
            target.join("release").join("what-if").display().to_string(),
            "what-if",
        ),
        (
            sample.join("calculator").display().to_string(),
            "calculator",
        ),
    ];
    let capacity = "(minus * (union \"px-6\" (union \"px-7\" (union \"px-8\" \"px-9\"))))";
    let draw = |(page, title, term): (&'static str, &'static str, &str)| {
        (
            page,
            title,
            diagram(
                &made,
                &View {
                    named: "fleet",
                    title,
                    term,
                    machines: &machines,
                },
            ),
        )
    };
    shell(&made, &lines[..changed].join("\n"));
    let before = [
        ("19-fleet.md", "The fleet after the first work", "*"),
        ("09-revisions.md", "Before the revision", capacity),
    ]
    .map(draw);
    shell(&made, &lines[changed..].join("\n"));
    let after = [
        ("19-fleet.md", "The fleet after the change", "*"),
        (
            "09-revisions.md",
            "After the revision and its work",
            capacity,
        ),
    ]
    .map(draw);
    missed(&made, &[before, after].concat());
}
