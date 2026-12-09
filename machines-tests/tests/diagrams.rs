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

fn query(scratch: &Scratch, tag: &str, term: &str) -> Vec<String> {
    shell(scratch, &format!("praxis query --tag {tag} '{term}'"))
        .lines()
        .map(str::to_owned)
        .collect()
}

fn diagram(scratch: &Scratch, tag: &str, title: &str, machines: &[(&str, &str)]) -> String {
    let claims: Vec<Claim> = query(scratch, tag, "*")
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
    let named: Vec<(String, String)> = machines
        .iter()
        .map(|(file, name)| {
            (
                shell(scratch, &format!("shasum -a 256 {file}"))
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .to_owned(),
                (*name).to_owned(),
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
                    .map(|premise| format!("  {} --> {}", node(premise), node(&claim.label)))
                    .chain(rest.strip_prefix(" ⇒ ").map(|conclusion| {
                        format!("  {} --> {}", node(&claim.label), node(conclusion))
                    }))
                    .collect()
            })
    });
    let revisions = claims.iter().filter_map(|claim| {
        claim.reading.strip_prefix("revised by ").map(|revision| {
            format!(
                "  {} -. revised by .-> {}",
                node(&claim.label),
                node(revision)
            )
        })
    });
    let assigned: Vec<(String, String, &str)> = claims
        .iter()
        .flat_map(|claim| {
            let on = |relation: &str| {
                query(
                    scratch,
                    tag,
                    &format!("(image {relation} \"{}\")", claim.label),
                )
            };
            let (accepts, rejects) = (on("accept"), on("reject"));
            on("assignment")
                .into_iter()
                .filter_map(|line| {
                    let hash = line.strip_prefix("machine ")?;
                    let name = named.iter().find(|(id, _)| id == hash)?.1.clone();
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
    ["flowchart LR".to_owned(), format!("  accTitle: {title}")]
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
    let drawn = diagram(&made, "default", title, &[("sum", "sum")]);
    let shown = titled(&page, title);
    assert!(
        drawn == shown,
        "docs/03-first-store.md's diagram {title:?} shows:\n{shown}\nand its store draws:\n{drawn}"
    );
}
