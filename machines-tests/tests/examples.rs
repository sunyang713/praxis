use std::collections::BTreeSet;
use std::process::Command;

struct Example {
    store: &'static str,
    claims: usize,
    machines: usize,
    sets: [(&'static str, &'static str); 5],
}

const EXAMPLES: [Example; 7] = [
    Example {
        store: "fleet",
        claims: 109,
        machines: 8,
        sets: [
            (
                "accepted",
                "px-1 px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 px-10 px-11 px-12 px-13 px-14 \
                 px-15 px-16 px-17 px-18 px-19 px-20 px-21 px-22 px-23 px-24 px-25 px-26 px-27 \
                 px-28 px-29 px-30 px-31 px-32 px-33 px-34 px-35 px-36 px-37 px-38 px-39 px-40 \
                 px-41 px-42 px-43 px-44 px-45 px-46 px-47 px-48 px-49 px-50 px-51 px-52 px-53 \
                 px-54 px-55 px-56 px-57 px-58 px-59 px-60 px-61 px-62 px-63 px-64 px-65 px-66 \
                 px-67 px-68 px-69 px-70 px-71 px-72 px-73 px-74 px-75 px-76 px-77 px-78 px-79 \
                 px-80 px-81 px-82 px-83 px-84 px-85 px-86 px-87 px-88 px-89 px-90 px-92 px-93 \
                 px-94 px-95 px-96 px-97 px-98 px-99 px-100 px-101 px-102 px-103 px-104 px-105 \
                 px-106 px-107 px-108 px-109",
            ),
            ("aside", ""),
            ("goals", "px-96"),
            ("contested", "px-78 px-81"),
            (
                "contradiction",
                "px-15 px-17 px-20 px-21 px-37 px-74 px-85 px-86",
            ),
        ],
    },
    Example {
        store: "tracker",
        claims: 57,
        machines: 6,
        sets: [
            (
                "accepted",
                "px-2 px-7 px-10 px-11 px-13 px-14 px-15 px-16 px-18 px-19 px-21 px-22 px-24 \
                 px-28 px-29 px-30 px-31 px-38 px-39 px-40 px-41 px-43 px-44 px-45 px-46 px-47 \
                 px-49",
            ),
            ("aside", "px-3 px-6"),
            ("goals", "px-1 px-27 px-48"),
            ("contested", ""),
            ("contradiction", "px-43 px-44 px-45 px-46"),
        ],
    },
    Example {
        store: "tracker-2",
        claims: 28,
        machines: 6,
        sets: [
            (
                "accepted",
                "px-2 px-3 px-4 px-5 px-9 px-10 px-19 px-20 px-22",
            ),
            ("aside", "px-11"),
            ("goals", "px-1 px-18"),
            ("contested", "px-4"),
            ("contradiction", ""),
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
    Example {
        store: "drone",
        claims: 85,
        machines: 6,
        sets: [
            (
                "accepted",
                "px-1 px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 px-10 px-11 px-12 px-13 px-14 \
                 px-15 px-16 px-17 px-18 px-19 px-20 px-21 px-22 px-23 px-24 px-25 px-26 px-27 \
                 px-28 px-29 px-30 px-31 px-32 px-33 px-34 px-35 px-36 px-37 px-38 px-39 px-40 \
                 px-41 px-42 px-43 px-44 px-45 px-46 px-47 px-48 px-49 px-50 px-51 px-52 px-53 \
                 px-54 px-55 px-56 px-57 px-58 px-59 px-60 px-61 px-62 px-63 px-64 px-65 px-66 \
                 px-67 px-68 px-69 px-70 px-72 px-73 px-74 px-75 px-76 px-77 px-78 px-79 px-80 \
                 px-81 px-82 px-83 px-84 px-85",
            ),
            ("aside", ""),
            ("goals", "px-38 px-39 px-40"),
            ("contested", "px-12"),
            (
                "contradiction",
                "px-8 px-15 px-22 px-24 px-47 px-51 px-53 px-72",
            ),
        ],
    },
    Example {
        store: "drone-2",
        claims: 88,
        machines: 6,
        sets: [
            (
                "accepted",
                "px-1 px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 px-10 px-11 px-12 px-13 px-14 \
                 px-15 px-16 px-17 px-18 px-19 px-20 px-21 px-22 px-23 px-24 px-25 px-26 px-27 \
                 px-28 px-29 px-30 px-31 px-32 px-33 px-34 px-35 px-36 px-37 px-38 px-39 px-40 \
                 px-41 px-42 px-43 px-44 px-45 px-46 px-47 px-48 px-49 px-50 px-51 px-52 px-53 \
                 px-54 px-55 px-56 px-57 px-58 px-59 px-60 px-61 px-62 px-63 px-64 px-65 px-66 \
                 px-67 px-68 px-69 px-71 px-72 px-73 px-74 px-75 px-76 px-77 px-78 px-79 px-80 \
                 px-81 px-82 px-83 px-84 px-85 px-86 px-87 px-88",
            ),
            ("aside", ""),
            ("goals", "px-37 px-38 px-39"),
            ("contested", "px-25"),
            (
                "contradiction",
                "px-5 px-11 px-17 px-48 px-49 px-51 px-71",
            ),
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

#[test]
fn examples_make_takes_each_program_that_praxis_installs_from_the_folder_that_praxis_help_names() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let release = target.join("release");
    let tree = target.join("tmp").join("praxis-examples-installed");
    tree.exists()
        .then(|| std::fs::remove_dir_all(&tree).unwrap());
    let object = tree.join("store").join("praxis");
    let libexec = object.join("libexec").join("praxis");
    let home = tree.join("home");
    [
        object.join("bin"),
        libexec.clone(),
        tree.join("opt"),
        tree.join("bin"),
        home.clone(),
    ]
    .iter()
    .for_each(|folder| std::fs::create_dir_all(folder).unwrap());
    let makefile = std::fs::read_to_string("../Makefile").unwrap();
    let programs: Vec<&str> = makefile
        .lines()
        .find_map(|line| line.strip_prefix("programs = "))
        .expect("the Makefile's line of the programs that it installs in libexec/praxis")
        .split_whitespace()
        .collect();
    std::fs::hard_link(release.join("praxis"), object.join("bin").join("praxis")).unwrap();
    programs.iter().for_each(|program| {
        std::fs::hard_link(release.join(program), libexec.join(program)).unwrap();
    });
    std::os::unix::fs::symlink("../store/praxis", tree.join("opt").join("praxis")).unwrap();
    std::os::unix::fs::symlink("../opt/praxis/bin/praxis", tree.join("bin").join("praxis"))
        .unwrap();
    let praxis = tree.join("bin").join("praxis");
    let named = Command::new(&praxis)
        .args(["help", "--machines"])
        .output()
        .unwrap();
    assert_eq!(
        (named.status.success(), String::from_utf8(named.stdout).unwrap()),
        (true, format!("{}\n", libexec.display())),
        "praxis help --machines names libexec/praxis beside the bin folder of the file that the \
         link on PATH resolves to"
    );
    let stores = tree.join("stores");
    let made = Command::new(std::fs::canonicalize("../examples/make").unwrap())
        .arg(&stores)
        .current_dir(&tree)
        .env("HOME", &home)
        .env(
            "PATH",
            std::env::join_paths(
                std::iter::once(tree.join("bin")).chain(
                    std::env::split_paths(&std::env::var_os("PATH").unwrap())
                        .filter(|folder| *folder != release),
                ),
            )
            .unwrap(),
        )
        .output()
        .unwrap();
    assert!(
        made.status.success(),
        "examples/make with an installed tree first on PATH: {made:?}"
    );
    let hash: String = ssh_key::HashAlg::Sha256
        .digest(&std::fs::read(libexec.join("smt-decides")).unwrap())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert!(
        std::fs::read_to_string(stores.join("sudoku").join("view"))
            .unwrap()
            .lines()
            .any(|line| line == format!("machine {hash} the z3 solver")),
        "the Sudoku's view trusts the installed smt-decides by the hash of its bytes, and names it"
    );
    let waiting = Command::new(&praxis)
        .args([
            "query",
            "--store",
            "sudoku",
            "--view",
            "sudoku/view",
            "(minus goals accepted)",
        ])
        .current_dir(&stores)
        .env("HOME", &home)
        .output()
        .unwrap();
    assert!(
        waiting.status.success() && waiting.stdout.is_empty(),
        "the Sudoku's goal is accepted: {waiting:?}"
    );
}
