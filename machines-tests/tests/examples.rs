use std::collections::BTreeSet;
use std::process::Command;

struct Example {
    store: &'static str,
    claims: usize,
    machines: usize,
    sets: [(&'static str, &'static str); 5],
}

const EXAMPLES: [Example; 4] = [
    Example {
        store: "fleet",
        claims: 14,
        machines: 2,
        sets: [
            ("accepted", "px-2 px-3 px-5 px-6 px-7 px-9 px-10 px-12 px-14"),
            ("aside", "px-1 px-4"),
            ("goals", "px-8"),
            ("contested", ""),
            ("contradiction", ""),
        ],
    },
    Example {
        store: "tracker",
        claims: 21,
        machines: 4,
        sets: [
            (
                "accepted",
                "px-2 px-4 px-5 px-8 px-10 px-17 px-18 px-19 px-20 px-21",
            ),
            ("aside", "px-3 px-14"),
            ("goals", "px-1"),
            ("contested", ""),
            ("contradiction", "px-17 px-18 px-19 px-20"),
        ],
    },
    Example {
        store: "dinner",
        claims: 16,
        machines: 3,
        sets: [
            (
                "accepted",
                "px-1 px-2 px-3 px-4 px-5 px-7 px-8 px-9 px-12 px-13 px-15",
            ),
            ("aside", "px-6"),
            ("goals", ""),
            ("contested", "px-12"),
            ("contradiction", "px-2 px-3 px-4"),
        ],
    },
    Example {
        store: "decision",
        claims: 20,
        machines: 3,
        sets: [
            (
                "accepted",
                "px-1 px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 px-10 px-11 px-12 px-13 px-14 \
                 px-15 px-16 px-17 px-18 px-19 px-20",
            ),
            ("aside", ""),
            ("goals", "px-10"),
            ("contested", ""),
            ("contradiction", "px-1 px-3 px-15 px-18"),
        ],
    },
];

#[test]
fn examples_make_writes_each_folder_of_examples_as_a_store_in_its_own_view() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let release = target.join("release");
    let folder = target.join("tmp").join("praxis-examples");
    folder
        .exists()
        .then(|| std::fs::remove_dir_all(&folder).unwrap());
    std::fs::create_dir_all(&folder).unwrap();
    let made = Command::new(std::fs::canonicalize("../examples/make").unwrap())
        .arg(&folder)
        .current_dir(&folder)
        .env("HOME", &folder)
        .env(
            "PATH",
            std::env::join_paths(
                std::iter::once(release.clone())
                    .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
            )
            .unwrap(),
        )
        .output()
        .unwrap();
    assert!(made.status.success(), "examples/make: {made:?}");
    let named = |entries: std::fs::ReadDir, kept: &dyn Fn(&std::path::Path) -> bool| {
        entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| kept(path))
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect::<BTreeSet<String>>()
    };
    assert_eq!(
        named(std::fs::read_dir(&folder).unwrap(), &|path| path
            .join(".praxis")
            .join("praxis.db")
            .is_file()),
        named(std::fs::read_dir("../examples").unwrap(), &|path| path
            .is_dir()),
        "examples/make writes one store for each folder of examples"
    );
    assert!(
        !folder.join("view").exists(),
        "examples/make writes no view that the stores share"
    );
    EXAMPLES.iter().for_each(|example| {
        let store = folder.join(example.store);
        let view = store.join("view");
        let read = |set: &str| -> Vec<String> {
            let ran = Command::new(release.join("praxis"))
                .arg("query")
                .arg("--store")
                .arg(&store)
                .arg("--view")
                .arg(&view)
                .arg(set)
                .env("HOME", &folder)
                .output()
                .unwrap();
            assert!(ran.status.success(), "praxis query {set}: {ran:?}");
            String::from_utf8(ran.stdout)
                .unwrap()
                .lines()
                .filter_map(|line| line.split_whitespace().next())
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(
            read("*"),
            (1..=example.claims)
                .map(|number| format!("px-{number}"))
                .collect::<Vec<_>>(),
            "{}: the claims",
            example.store
        );
        example.sets.iter().for_each(|(set, labels)| {
            assert_eq!(read(set).join(" "), *labels, "{}: {set}", example.store);
        });
        let lines = std::fs::read_to_string(&view).unwrap();
        assert_eq!(
            (
                lines
                    .lines()
                    .filter(|line| line.starts_with("machine "))
                    .count(),
                lines.lines().filter(|line| line.starts_with("key ")).count(),
            ),
            (example.machines, 2),
            "{}: the view trusts the store's machines and the build's two keys: {lines}",
            example.store
        );
    });
}
