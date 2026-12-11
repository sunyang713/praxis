use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(name: &str) -> PathBuf {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join(name);
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn praxis(home: &Path, folder: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(std::fs::canonicalize("../target/release/praxis").unwrap())
        .args(args)
        .current_dir(folder)
        .env("HOME", home)
        .output()
        .unwrap();
    (
        status.code(),
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}

#[test]
fn init_makes_a_store_in_the_directory_and_changes_nothing_where_a_store_is() {
    let dir = scratch("praxis-init");
    let trial = dir.join("trial");
    std::fs::create_dir_all(&trial).unwrap();
    let store = trial.join(".praxis");
    assert_eq!(
        praxis(&dir, &trial, &["init"]),
        (
            Some(0),
            format!("made a store in {}\n", store.display()),
            String::new()
        )
    );
    assert!(store.join("praxis.db").is_file());
    assert_eq!(
        praxis(&dir, &trial, &["init"]),
        (
            Some(0),
            format!("found a store in {}; nothing changed\n", store.display()),
            String::new()
        ),
        "this version opens a store it made"
    );
    assert_eq!(
        praxis(&dir, &dir, &["init", "--store", "named"]),
        (
            Some(0),
            format!("made a store in {}\n", dir.join("named/.praxis").display()),
            String::new()
        )
    );
    assert!(!dir.join(".praxis").exists(), "{}", dir.display());
}

#[test]
fn a_store_whose_tables_differ_is_refused_before_anything_is_written() {
    let dir = scratch("praxis-other-tables");
    let store = dir.join(".praxis");
    std::fs::create_dir_all(&store).unwrap();
    let earlier = rusqlite::Connection::open(store.join("praxis.db")).unwrap();
    earlier
        .execute_batch(
            "CREATE TABLE action (seq INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT NOT NULL UNIQUE, \
             entry TEXT NOT NULL);\n\
             CREATE TABLE lease (claim TEXT NOT NULL, machine TEXT NOT NULL, worker TEXT NOT NULL, \
             token INTEGER NOT NULL CHECK (token > 0), expires REAL NOT NULL, \
             PRIMARY KEY (claim, machine));",
        )
        .unwrap();
    let tables = || -> Vec<String> {
        earlier
            .prepare("SELECT name FROM sqlite_master ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };
    let before = tables();
    assert_eq!(
        praxis(&dir, &dir, &["query", "*"]),
        (
            Some(1),
            String::new(),
            format!(
                "praxis: {} is a store whose tables differ from those this version of Praxis \
                 makes; move the folder aside to start a new store there\n",
                store.display()
            )
        )
    );
    assert_eq!(tables(), before, "the refused store is as it was");
}

#[test]
fn a_named_view_in_the_earlier_folder_is_read_and_its_change_is_written_to_the_views_folder() {
    let dir = scratch("praxis-earlier-views");
    let (earlier, views) = (
        dir.join(".config/praxis/tags"),
        dir.join(".config/praxis/views"),
    );
    std::fs::create_dir_all(&earlier).unwrap();
    let (kept, added) = ("a".repeat(64), "b".repeat(64));
    std::fs::write(earlier.join("old"), format!("machine {kept}\n")).unwrap();
    assert_eq!(
        praxis(&dir, &dir, &["trust", "--view", "old", &added]),
        (
            Some(0),
            format!("machine {kept}\nmachine {added}\n"),
            String::new()
        )
    );
    assert_eq!(
        std::fs::read_to_string(views.join("old")).unwrap(),
        format!("machine {kept}\nmachine {added}\n")
    );
    assert_eq!(
        std::fs::read_to_string(earlier.join("old")).unwrap(),
        format!("machine {kept}\n"),
        "the earlier folder is as it was"
    );
}
