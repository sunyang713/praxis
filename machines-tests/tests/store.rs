use std::path::{Path, PathBuf};
use std::io::Write;
use std::process::{Command, Output, Stdio};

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

fn fed(home: &Path, args: &[&str], input: &[u8]) -> (Option<i32>, String, String) {
    let child = Command::new(std::fs::canonicalize("../target/release/praxis").unwrap())
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_ref().unwrap().write_all(input).unwrap();
    let Output {
        status,
        stdout,
        stderr,
    } = child.wait_with_output().unwrap();
    (
        status.code(),
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}

fn keyed(name: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::create_dir_all(dir.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(dir.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    dir
}

#[test]
fn bytes_are_a_statement_unless_they_are_the_encoding_of_a_claim_with_premises() {
    let dir = keyed("praxis-encoding");
    let [one, two, three] = ["1", "2", "3"].map(|digit| digit.repeat(64));
    [
        format!("premise {one}\n"),
        format!("premise {one}\npremise {two}\nconclusion {three}\n"),
    ]
    .iter()
    .for_each(|bytes| {
        assert_eq!(
            fed(&dir, &["claim", "--store", "."], bytes.as_bytes()),
            (
                Some(1),
                String::new(),
                "praxis: a statement that is the encoding of a claim with premises is that \
                 claim: write it with its premises\n"
                    .to_owned()
            ),
            "{bytes:?}"
        );
    });
    let statements = [
        format!("premise {two}\npremise {one}\n"),
        format!("premise {one}\npremise {one}\n"),
        format!("conclusion {one}\n"),
        format!("premise {one}\nconclusion {two}\nconclusion {three}\n"),
        format!("premise {}\n", "A".repeat(64)),
        "premise 1234\n".to_owned(),
        format!("premise {one}\nconclusion {two}"),
    ];
    statements.iter().for_each(|bytes| {
        let wrote = fed(&dir, &["claim", "--store", "."], bytes.as_bytes());
        assert_eq!((wrote.0, wrote.2.as_str()), (Some(0), ""), "{bytes:?}");
    });
    assert_eq!(
        praxis(&dir, &dir, &["query", "--store", ".", "*"]),
        (
            Some(0),
            statements
                .iter()
                .enumerate()
                .map(|(index, bytes)| {
                    let text = bytes.trim_end();
                    format!(
                        "px-{} [not accepted] {}\n",
                        index + 1,
                        text.split_once('\n')
                            .map_or_else(|| text.to_owned(), |(line, _)| format!("{line} …"))
                    )
                })
                .collect::<String>(),
            String::new()
        ),
        "each statement reads back as the statement it was written as"
    );
}

#[test]
fn a_claim_whose_premise_or_conclusion_has_premises_is_refused() {
    let dir = keyed("praxis-premise-with-premises");
    ["2 + 2 = 4", "4 is even"].iter().for_each(|statement| {
        let wrote = praxis(&dir, &dir, &["claim", "--store", ".", statement]);
        assert_eq!(wrote.0, Some(0), "{wrote:?}");
    });
    let (code, joined, err) = praxis(
        &dir,
        &dir,
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
    );
    assert_eq!((code, err.as_str()), (Some(0), ""), "{joined}");
    let joined = joined.trim_end();
    [
        ["--premise", joined, "--conclusion", "px-1"],
        ["--premise", "px-1", "--conclusion", joined],
    ]
    .iter()
    .for_each(|args| {
        assert_eq!(
            praxis(&dir, &dir, &[&["claim"][..], &args[..]].concat()),
            (
                Some(1),
                String::new(),
                format!(
                    "praxis: {joined} is a claim with premises: each premise and each \
                     conclusion is a statement\n"
                )
            ),
            "praxis claim {args:?}"
        );
    });
}

#[test]
fn a_named_view_is_read_from_its_file_in_the_views_folder_and_its_change_is_written_there() {
    let dir = scratch("praxis-views-folder");
    let views = dir.join(".praxis/views");
    std::fs::create_dir_all(&views).unwrap();
    let (kept, added) = ("a".repeat(64), "b".repeat(64));
    std::fs::write(views.join("old"), format!("machine {kept}\n")).unwrap();
    assert_eq!(
        praxis(&dir, &dir, &["view", "trust", "--store", ".", "--view", "old", &added]),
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
}

#[test]
fn praxis_trust_name_writes_a_name_on_the_line_and_each_later_change_keeps_it() {
    let dir = scratch("praxis-views-names");
    let views = dir.join(".praxis/views");
    std::fs::create_dir_all(&views).unwrap();
    std::fs::write(views.join("named"), "").unwrap();
    let (solver, other) = ("a".repeat(64), "b".repeat(64));
    assert_eq!(
        praxis(
            &dir,
            &dir,
            &["view", "trust", "--store", ".", "--view", "named", "--name", " the z3 solver ", &solver]
        ),
        (
            Some(0),
            format!("machine {solver} the z3 solver\n"),
            String::new()
        )
    );
    assert_eq!(
        praxis(&dir, &dir, &["view", "trust", "--store", ".", "--view", "named", &other, &solver]),
        (
            Some(0),
            format!("machine {solver} the z3 solver\nmachine {other}\n"),
            String::new()
        )
    );
    let (code, out, err) = praxis(
        &dir,
        &dir,
        &["view", "trust", "--store", ".", "--view", "named", "--name", "both", &solver, &other],
    );
    assert!(
        code == Some(1) && out.is_empty() && err.contains("--name"),
        "praxis view trust refuses a name for two members: {code:?} {out} {err}"
    );
    assert_eq!(
        praxis(
            &dir,
            &dir,
            &["view", "trust", "--store", ".", "--view", "named", "--remove", &solver]
        ),
        (Some(0), format!("machine {other}\n"), String::new())
    );
    assert_eq!(
        std::fs::read_to_string(views.join("named")).unwrap(),
        format!("machine {other}\n"),
        "praxis view trust --remove removes the line with its name"
    );
}

#[test]
fn view_trust_remove_takes_out_what_view_trust_added() {
    let dir = scratch("praxis-view-trust-remove");
    let views = dir.join(".praxis/views");
    std::fs::create_dir_all(&views).unwrap();
    let (kept, machine, key) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));
    std::fs::write(views.join("trial"), format!("machine {kept}\n")).unwrap();
    let member = format!("key:{key}");
    assert_eq!(
        praxis(
            &dir,
            &dir,
            &["view", "trust", "--store", ".", "--view", "trial", &machine, &member]
        ),
        (
            Some(0),
            format!("machine {kept}\nmachine {machine}\nkey {key}\n"),
            String::new()
        )
    );
    assert_eq!(
        praxis(
            &dir,
            &dir,
            &["view", "trust", "--store", ".", "--view", "trial", "--remove", &machine, &member]
        ),
        (Some(0), format!("machine {kept}\n"), String::new())
    );
    assert_eq!(
        std::fs::read_to_string(views.join("trial")).unwrap(),
        format!("machine {kept}\n"),
        "the named view's file is as it was before praxis view trust"
    );
}

#[test]
fn a_view_and_a_machines_program_are_in_the_stores_folder_and_a_view_named_by_a_path_is_refused() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = scratch("praxis-store-folder");
    let (home, folder) = (dir.join("home"), dir.join("folder"));
    let (apart, views) = (home.join(".praxis/views"), folder.join(".praxis/views"));
    std::fs::create_dir_all(&apart).unwrap();
    std::fs::create_dir_all(&views).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&folder)
            .env_clear()
            .env("HOME", &home)
            .output()
            .unwrap()
    };
    let kept = concat!(
        "machine ", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa",
        "aaaaaaaa", "aaaaaaaa", "\n"
    );
    let added = concat!(
        "bbbbbbbb", "bbbbbbbb", "bbbbbbbb", "bbbbbbbb", "bbbbbbbb", "bbbbbbbb", "bbbbbbbb",
        "bbbbbbbb"
    );
    std::fs::write(apart.join("trial"), kept).unwrap();
    std::fs::write(dir.join("kept"), kept).unwrap();
    std::fs::write(dir.join("added"), format!("machine {added}\n")).unwrap();
    std::fs::write(views.join("trial"), b"").unwrap();
    std::fs::write(folder.join("sum"), b"#!/bin/sh\nexit 0\n").unwrap();
    assert!(
        praxis(&["init"]).status.success(),
        "praxis init makes the store"
    );
    let trusted = praxis(&["view", "trust", "--view", "trial", added]);
    assert!(
        trusted.status.success()
            && trusted.stderr.is_empty()
            && trusted.stdout == std::fs::read(dir.join("added")).unwrap(),
        "the command reads the named view in the store's folder, and none in the home folder: \
         {trusted:?}"
    );
    let assigned = praxis(&["view", "assign", "--view", "trial", "sum"]);
    assert!(
        assigned.status.success()
            && assigned.stderr.is_empty()
            && std::fs::read(views.join("trial")).unwrap() == assigned.stdout,
        "the command writes the named view in the store's folder: {assigned:?}"
    );
    let programs: Vec<Vec<u8>> = std::fs::read_dir(folder.join(".praxis/machines"))
        .unwrap()
        .map(|entry| std::fs::read(entry.unwrap().path()).unwrap())
        .collect();
    assert!(
        programs == [std::fs::read(folder.join("sum")).unwrap()],
        "the command keeps the machine's program in the store's folder: {programs:?}"
    );
    assert!(
        std::fs::read(apart.join("trial")).unwrap() == std::fs::read(dir.join("kept")).unwrap(),
        "the home folder's file of the same name is as it was"
    );
    assert!(
        !home.join(".praxis/machines").exists(),
        "no program is kept in the home folder"
    );
    ["./trial", ".praxis/views/trial"]
        .into_iter()
        .for_each(|path| {
            let refused = praxis(&["query", "--view", path, "*"]);
            assert!(
                refused.status.code().unwrap() == 1
                    && refused.stdout.is_empty()
                    && refused
                        .stderr
                        .starts_with(b"praxis: a named view's name is a name"),
                "praxis query --view {path} is refused: {refused:?}"
            );
        });
}

#[test]
fn each_removed_command_exits_1_with_the_usage_and_help_view_prints_the_four() {
    let dir = scratch("praxis-removed-commands");
    let (code, usage, err) = praxis(&dir, &dir, &["help"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "{usage}");
    let machine = "a".repeat(64);
    [
        &["trust", machine.as_str()][..],
        &["distrust", machine.as_str()],
        &["aside", "px-1"],
        &["goal", "px-1"],
        &["order", machine.as_str()],
        &["run", "px-1"],
        &["view"],
        &["view", "distrust", machine.as_str()],
        &["view", "order", machine.as_str()],
    ]
    .iter()
    .for_each(|args| {
        assert_eq!(
            praxis(&dir, &dir, args),
            (Some(1), String::new(), usage.clone()),
            "praxis {args:?}"
        );
    });
    assert!(!dir.join(".praxis").exists(), "no named view was written");
    assert_eq!(
        praxis(&dir, &dir, &["view", "--help"]),
        (Some(0), usage.clone(), String::new()),
        "praxis view --help prints the usage"
    );
    let (code, described, err) = praxis(&dir, &dir, &["help", "view"]);
    assert!(
        code == Some(0)
            && err.is_empty()
            && described
                .lines()
                .filter_map(|line| line.strip_prefix("usage: praxis view "))
                .filter_map(|rest| rest.split(' ').next())
                .eq(["trust", "aside", "goal", "assign"]),
        "{code:?} {described:?} {err:?}"
    );
}
