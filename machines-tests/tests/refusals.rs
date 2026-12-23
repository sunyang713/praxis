use std::process::{Command, Stdio};

#[test]
fn a_command_that_signs_no_action_refuses_a_key_and_view_machine_refuses_an_unreadable_program() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-refusals");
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
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
    ]
    .map(praxis);
    let key: String = std::iter::repeat_n('a', 64).collect();
    let keyed = [
        &["init", "--key", "me"][..],
        &["query", "--key", "me", "*"],
        &["context", "--key", "me", "px-1"],
        &["diff", "--key", "me"],
        &["work", "--key", "me"],
        &["view", "trust", "--key", "me", &key],
        &["view", "aside", "--key", "me", "px-1"],
        &["view", "goal", "--key", "me", "px-1"],
        &["view", "assign", "--key", "me", &key],
        &["view", "machine", "--key", "me", "sum"],
        &["view", "mcp", "--key", "me"],
    ]
    .map(praxis);
    let absent = praxis(&["view", "machine", "absent"]);
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let keys = std::fs::read_dir(dir.join(".praxis/keys")).unwrap().count();
    assert!(
        made.iter().all(|ran| ran.status.success())
            && keyed.iter().all(|ran| {
                ran.status.code().unwrap() == 1
                    && ran.stdout.is_empty()
                    && within(&ran.stderr, b"takes no --key") == 1
            })
            && absent.status.code().unwrap() == 1
            && absent.stdout.is_empty()
            && absent.stderr.starts_with(b"praxis view machine: ")
            && within(
                &absent.stderr,
                &Vec::from(format!("{}", dir.join("absent").display()))
            ) == 1
            && within(&absent.stderr, b"panicked") == 0
            && !dir.join(".praxis/views").exists()
            && !dir.join(".praxis/machines").exists()
            && dir.join(".praxis/keys/me").is_file()
            && keys == 1,
        "each command that signs no action refuses --key and writes nothing, and view machine \
         refuses a program that it cannot read by the file's name, with no view, no copy, \
         and no pair made: {made:?} {keyed:?} {absent:?} {keys:?}"
    );
}

#[test]
fn a_command_other_than_init_is_refused_where_no_store_is_found() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let made = std::env::temp_dir().join("praxis-no-store");
    std::fs::create_dir_all(&made).unwrap();
    std::fs::remove_dir_all(&made).unwrap();
    std::fs::create_dir_all(&made).unwrap();
    let dir = std::fs::canonicalize(&made).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let key: String = std::iter::repeat_n('a', 64).collect();
    let said = format!(
        "no store in {} or above it. Make a store with `praxis init`\n",
        dir.display()
    );
    let refused: Vec<(Vec<u8>, std::process::Output)> = [
        ("praxis: ", &["query", "*"][..]),
        ("praxis: ", &["claim", "--key", "me", "2 + 2 = 4"]),
        ("praxis: ", &["sign", "--key", "me", "px-1", "0"]),
        ("praxis: ", &["context", "px-1"]),
        ("praxis: ", &["work"]),
        ("praxis: ", &["diff"]),
        ("praxis: ", &["view", "trust", &key]),
        ("praxis: ", &["view", "aside", "px-1"]),
        ("praxis: ", &["view", "goal", "px-1"]),
        ("praxis: ", &["view", "assign", &key]),
        ("praxis: ", &["view", "machine", "sum"]),
        ("praxis: ", &["wui"]),
        ("praxis tui: ", &["tui"]),
        ("praxis key: ", &["key", "me"]),
    ]
    .iter()
    .map(|(prefix, args)| (Vec::from(format!("{prefix}{said}")), praxis(args)))
    .collect();
    let named = praxis(&["query", "--store", "elsewhere", "*"]);
    assert!(
        refused.iter().all(|(line, ran)| {
            ran.status.code().unwrap() == 1 && ran.stdout.is_empty() && ran.stderr == *line
        }) && named.status.code().unwrap() == 1
            && named.stdout.is_empty()
            && named.stderr
                == Vec::from(format!(
                    "praxis: no store in {0}. Make a store there with `praxis init --store {0}`\n",
                    dir.join("elsewhere").display()
                ))
            && std::fs::read_dir(&dir).unwrap().count() == 0,
        "where neither the directory nor a directory above it has a store, each command \
         other than praxis init exits 1 with one line that says so and names praxis init, \
         and makes nothing; --store names a directory, and a directory with no store is \
         refused the same way: {refused:?} {named:?}"
    );
}

#[test]
fn a_session_started_with_a_key_makes_the_first_named_view_with_that_key_trusted() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-first-view");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let named = dir.join(".praxis/views/default");
    let made = [
        &["init"][..],
        &["key", "me"],
        &["key", "other"],
        &["claim", "--key", "me", "2 + 2 = 4"],
    ]
    .map(praxis);
    let key = praxis(&["key", "--public", "me"]).stdout;
    let sent = dir.join("sent");
    std::fs::write(
        &sent,
        "{\"jsonrpc\": \"2.0\", \"id\": 1, \"method\": \"tools/call\", \"params\": {\"name\": \
         \"query\", \"arguments\": {\"query\": \"*\"}}}\n",
    )
    .unwrap();
    let called = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .stdin(std::fs::File::open(&sent).unwrap())
            .output()
            .unwrap()
    };
    let keyless = called(&["mcp"]);
    let waited = praxis(&["mcp", "--key", "me"]);
    let before = named.exists();
    let started = called(&["mcp", "--key", "me"]);
    let first = std::fs::read(&named).unwrap();
    let accepted = praxis(&["query", "accepted"]);
    let again = called(&["mcp", "--key", "other"]);
    let second = std::fs::read(&named).unwrap();
    assert!(
        made.iter().all(|ran| ran.status.success())
            && keyless.status.success()
            && waited.status.success()
            && !before
            && started.status.success()
            && first == [b"trust ".to_vec(), key.clone()].concat()
            && accepted.stdout == b"px-1 [accepted] 2 + 2 = 4\n"
            && again.status.success()
            && second == first,
        "a session with no key makes no named view at a call of a tool, and a session with a \
         key makes none while no tool is called; at a call of a tool, a session started with \
         a key makes the named view default with that key trusted, so what the person wrote \
         is accepted in it; and a session leaves a named view that has a file as it is: \
         {made:?} {keyless:?} {waited:?} {started:?} {first:?} {accepted:?} {again:?} \
         {second:?}"
    );
}
