use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn init_makes_a_store_in_the_directory_and_changes_nothing_where_a_store_is() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-init");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let trial = dir.join("trial");
    std::fs::create_dir_all(&trial).unwrap();
    let praxis = |folder: &Path, args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(folder)
            .output()
            .unwrap()
    };
    let store = trial.join(".praxis");
    let made = praxis(&trial, &["init"]);
    assert!(
        made.status.success()
            && made.stderr.is_empty()
            && made.stdout == Vec::from(format!("made a store in {}\n", store.display()))
            && store.join("praxis.db").is_file(),
        "praxis init makes the store: {made:?}"
    );
    let found = praxis(&trial, &["init"]);
    assert!(
        found.status.success()
            && found.stderr.is_empty()
            && found.stdout
                == Vec::from(format!(
                    "found a store in {}; nothing changed\n",
                    store.display()
                )),
        "this version opens a store it made: {found:?}"
    );
    let named = praxis(&dir, &["init", "--store", "named"]);
    assert!(
        named.status.success()
            && named.stdout
                == Vec::from(format!(
                    "made a store in {}\n",
                    dir.join("named/.praxis").display()
                ))
            && !dir.join(".praxis").exists(),
        "praxis init --store makes the store in the folder named: {named:?}"
    );
}

#[test]
fn a_store_whose_tables_differ_is_refused_before_anything_is_written() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-other-tables");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let store = dir.join(".praxis");
    std::fs::create_dir_all(&store).unwrap();
    let earlier = rusqlite::Connection::open(store.join("praxis.db")).unwrap();
    earlier
        .execute_batch(
            "CREATE TABLE action (seq INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT NOT NULL UNIQUE, \
             entry TEXT NOT NULL);",
        )
        .unwrap();
    let tables = || -> Vec<Vec<u8>> {
        earlier
            .prepare("SELECT name FROM sqlite_master ORDER BY name")
            .unwrap()
            .query_map([], |row| Ok(Vec::from(row.get_unwrap::<usize, String>(0))))
            .unwrap()
            .map(|table| table.unwrap())
            .collect()
    };
    let before = tables();
    let refused = Command::new(&program)
        .args(["query", "*"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        refused.status.code().unwrap() == 1
            && refused.stdout.is_empty()
            && refused.stderr
                == Vec::from(format!(
                    "praxis: {} is a store whose tables differ from those this version of \
                     Praxis makes; move the folder aside to start a new store there\n",
                    store.display()
                ))
            && tables() == before,
        "a store whose action table keeps text is refused, and stays as it was: {refused:?}"
    );
}

#[test]
fn bytes_are_a_statement_unless_they_are_the_encoding_of_a_claim_with_premises() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-encoding");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let fed = |args: &[&str], input: &[u8]| {
        let child = Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.as_ref().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    };
    let made = [fed(&["init"], b""), fed(&["key", "me"], b"")];
    let record = |role: u8, digit: u8| -> Vec<u8> {
        std::iter::once(role)
            .chain(std::iter::repeat_n(digit, 32))
            .collect()
    };
    let (conclusion, premise) = (0x00, 0x01);
    let (one, two, three) = (b'1', b'2', b'3');
    let refused = [
        record(premise, one),
        [
            record(conclusion, three),
            record(premise, one),
            record(premise, two),
        ]
        .concat(),
    ]
    .map(|bytes| fed(&["claim", "--key", "me"], &bytes));
    assert!(
        refused.iter().all(|wrote| {
            wrote.status.code().unwrap() == 1
                && wrote.stdout.is_empty()
                && wrote.stderr
                    == b"praxis: a statement that is the encoding of a claim with premises is \
                         that claim: write it with its premises\n"
        }),
        "the encoding of a claim with premises is no statement: {made:?} {refused:?}"
    );
    let statements = [
        [record(premise, two), record(premise, one)].concat(),
        [record(premise, one), record(premise, one)].concat(),
        record(conclusion, one),
        [record(premise, one), record(conclusion, two)].concat(),
        [
            record(conclusion, one),
            record(conclusion, two),
            record(premise, three),
        ]
        .concat(),
        record(0x02, one),
        record(premise, one).into_iter().take(32).collect(),
    ];
    let wrote: Vec<i32> = statements
        .iter()
        .map(|bytes| {
            fed(&["claim", "--key", "me"], bytes)
                .status
                .code()
                .unwrap()
        })
        .collect();
    let listed = fed(&["query", "*"], b"");
    assert!(
        wrote == [0; 7]
            && listed.stdout
                == statements
                    .iter()
                    .enumerate()
                    .flat_map(|(index, bytes)| {
                        [
                            Vec::from(format!("px-{} [not accepted] ", index + 1)),
                            bytes.clone(),
                            b"\n".to_vec(),
                        ]
                        .concat()
                    })
                    .collect::<Vec<u8>>(),
        "premises that descend, a premise twice, a conclusion alone, a conclusion after a \
         premise, two conclusions, another role byte, and a short record are each a statement \
         that reads back as its bytes: {listed:?}"
    );
}

#[test]
fn a_claim_whose_premise_or_conclusion_has_premises_is_refused() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-premise-with-premises");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
        &["claim", "--key", "me", "4 is even"],
    ]
    .map(praxis);
    let joined = praxis(&[
        "claim",
        "--key",
        "me",
        "--premise",
        "px-1",
        "--conclusion",
        "px-2",
    ]);
    let refused = [
        praxis(&[
            "claim",
            "--key",
            "me",
            "--premise",
            "px-3",
            "--conclusion",
            "px-1",
        ]),
        praxis(&[
            "claim",
            "--key",
            "me",
            "--premise",
            "px-1",
            "--conclusion",
            "px-3",
        ]),
    ];
    let said: Vec<u8> = [
        b"praxis: ".to_vec(),
        joined.stdout.iter().take(64).copied().collect(),
        b" is a claim with premises: each premise and each conclusion is a statement\n".to_vec(),
    ]
    .concat();
    assert!(
        joined.status.success()
            && refused.iter().all(|wrote| {
                wrote.status.code().unwrap() == 1 && wrote.stdout.is_empty() && wrote.stderr == said
            }),
        "a premise and a conclusion are statements: {made:?} {joined:?} {refused:?}"
    );
}

#[test]
fn a_named_views_file_has_its_lines_and_any_other_line_is_refused() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-view-lines");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let views = dir.join(".praxis/views");
    std::fs::create_dir_all(&views).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let made = praxis(&["init"]);
    let [a, b, c, d, e] =
        ['a', 'b', 'c', 'd', 'e'].map(|digit| std::iter::repeat_n(digit, 64).collect::<String>());
    let lines = format!(
        "trust {a}\naside {c}\ngoal {c}\nassign {b} *\nmachine {b} {d}\nname {a} the forecaster\n"
    );
    std::fs::write(views.join("five"), &lines).unwrap();
    let read = praxis(&["query", "--view", "five", "aside"]);
    let trusted = praxis(&["view", "trust", "--view", "five", &e]);
    let named = praxis(&["view", "name", "--view", "five", &e, " the solver "]);
    let after = format!(
        "trust {a}\ntrust {e}\naside {c}\ngoal {c}\nassign {b} *\nmachine {b} {d}\nname {a} the forecaster\nname {e} the solver\n"
    );
    assert!(
        made.status.success()
            && read.status.success()
            && read.stdout == Vec::from(format!("key {c}\n"))
            && trusted.status.success()
            && named.status.success()
            && named.stdout == Vec::from(after.clone())
            && std::fs::read(views.join("five")).unwrap() == Vec::from(after),
        "a named view's file has the lines trust, aside, goal, assign, machine and name, and \
         a change writes them back: {read:?} {trusted:?} {named:?}"
    );
    let kept = format!("{lines}name {e} the solver\n");
    let removed = praxis(&["view", "trust", "--view", "five", "--remove", &e]);
    let two = praxis(&["view", "name", "--view", "five", &a, &e, "both"]);
    let prefixed = praxis(&["view", "trust", "--view", "five", &format!("key:{e}")]);
    let unassignable = praxis(&["view", "assign", "--view", "five", &a, "*"]);
    assert!(
        removed.status.success()
            && removed.stdout == Vec::from(kept.clone())
            && [&two, &prefixed, &unassignable].iter().all(|refused| {
                refused.status.code().unwrap() == 1
                    && refused.stdout.is_empty()
                    && !refused.stderr.is_empty()
            })
            && std::fs::read(views.join("five")).unwrap() == Vec::from(kept),
        "--remove takes a key out and leaves its name, and the commands refuse a name for \
         two keys, a key with a prefix, and the assigning of a key with no machine line: \
         {removed:?} {two:?} {prefixed:?} {unassignable:?}"
    );
    let refused = [
        format!("key {a}\n"),
        format!("machine {a}\n"),
        format!("assign {a} *\n"),
        format!("trust {a} the forecaster\n"),
    ]
    .map(|line| {
        std::fs::write(views.join("other"), line).unwrap();
        praxis(&["query", "--view", "other", "*"])
    });
    assert!(
        refused.iter().all(|read| {
            read.status.code().unwrap() == 1 && read.stdout.is_empty() && !read.stderr.is_empty()
        }),
        "a key line, a machine line with no key, an assign line with no machine line, and a \
         trust line that ends in a name are refused: {refused:?}"
    );
    std::fs::write(views.join("bare"), format!("machine {b} {d}\nassign {b}\n")).unwrap();
    let bare = praxis(&["query", "--view", "bare", "*"]);
    assert!(
        bare.status.code().unwrap() == 1
            && bare.stdout.is_empty()
            && bare.stderr.ends_with(
                b"gives a machine's key and no query: write `assign <key> <query>`, as `assign \
                  <key> *` assigns the machine every claim\n"
            ),
        "a view file whose assign line gives a key and no query is refused: {bare:?}"
    );
    let pathed = ["./five", ".praxis/views/five"].map(|path| praxis(&["query", "--view", path, "*"]));
    assert!(
        pathed.iter().all(|read| {
            read.status.code().unwrap() == 1
                && read.stdout.is_empty()
                && read
                    .stderr
                    .starts_with(b"praxis: a named view's name is a name")
        }),
        "a named view named by a path is refused: {pathed:?}"
    );
}

#[test]
fn view_machine_copies_the_program_under_its_hash_and_makes_its_pair_once() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-view-machine");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    std::fs::write(dir.join("sum"), b"#!/bin/sh\nexit 0\n").unwrap();
    let made = praxis(&["init"]);
    let added = praxis(&["view", "machine", "sum"]);
    let files = |folder: &str| -> Vec<std::path::PathBuf> {
        std::fs::read_dir(dir.join(".praxis").join(folder))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect()
    };
    let (programs, privates) = (files("machines"), files("keys"));
    match (programs.as_slice(), privates.as_slice()) {
        ([kept], [private]) => {
            let pair = std::fs::read(private).unwrap();
            let line = Vec::from(format!(
                "machine {} {}\n",
                pair.iter()
                    .skip(32)
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>(),
                Path::new(kept.file_name().unwrap()).display()
            ));
            let key: Vec<u8> = line.iter().skip(8).take(64).copied().collect();
            let again = praxis(&["view", "machine", "--view", "second", "sum"]);
            let assigned = praxis(&["view", "assign", &String::from_utf8(key).unwrap(), "*"]);
            let pathed = praxis(&["view", "assign", "sum", "*"]);
            assert!(
                made.status.success()
                    && added.status.success()
                    && added.stdout == line
                    && kept.file_name() == private.file_name()
                    && std::fs::read(kept).unwrap() == std::fs::read(dir.join("sum")).unwrap()
                    && std::fs::metadata(kept).unwrap().permissions().mode() & 0o777 == 0o555
                    && std::fs::metadata(private).unwrap().permissions().mode() & 0o777 == 0o600
                    && pair.len() == 64
                    && again.status.success()
                    && again.stdout == line
                    && std::fs::read(private).unwrap() == pair
                    && files("keys").len() == 1
                    && assigned.status.success()
                    && assigned.stdout.ends_with(&line)
                    && pathed.status.success()
                    && pathed.stdout == assigned.stdout,
                "the command copies the program into the store's folder under its hash, makes \
                 a pair under that hash once, and writes the machine line with the pair's \
                 key; view assign takes that key, and the program's path in its place: \
                 {added:?} {again:?} {assigned:?} {pathed:?}"
            );
        }
        _ => panic!("one program and one private key: {added:?} {programs:?} {privates:?}"),
    }
}

#[test]
fn each_removed_command_exits_1_with_the_usage_and_help_view_prints_the_six() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-removed-commands");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let made = praxis(&["init"]);
    let usage = praxis(&["help"]);
    let key: String = std::iter::repeat_n('a', 64).collect();
    let removed = [
        &["trust", &key][..],
        &["distrust", &key],
        &["aside", "px-1"],
        &["goal", "px-1"],
        &["order", &key],
        &["run", "px-1"],
        &["view"],
        &["view", "distrust", &key],
        &["view", "order", &key],
        &["view", "machine"],
        &["sign", "px-1", &key, "0"],
    ]
    .map(praxis);
    let described = praxis(&["help", "view"]);
    assert!(
        made.status.success()
            && usage.status.success()
            && removed.iter().all(|ran| {
                ran.status.code().unwrap() == 1
                    && ran.stdout.is_empty()
                    && ran.stderr == [b"praxis: ".to_vec(), usage.stdout.clone()].concat()
                    || ran.stderr == usage.stdout
            })
            && !dir.join(".praxis/views").exists()
            && described.status.success()
            && ["trust", "aside", "goal", "assign", "machine", "name"]
                .map(|word| Vec::from(format!("usage: praxis view {word} ")))
                .iter()
                .all(|line| {
                    described
                        .stdout
                        .windows(line.len())
                        .any(|window| window == line.as_slice())
                }),
        "each removed form prints the usage and writes nothing, and praxis help view \
         describes the six view commands: {removed:?} {described:?}"
    );
}
