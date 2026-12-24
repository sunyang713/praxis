use std::process::Command;

#[test]
fn examples_make_builds_a_store_whose_folder_has_its_keys_its_view_and_its_machines_programs() {
    let praxis = std::fs::canonicalize("../target/release/praxis").unwrap();
    let tree = std::fs::canonicalize("../target/tmp")
        .unwrap()
        .join("praxis-examples-built");
    let home = tree.join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::remove_dir_all(&tree).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let made = Command::new(std::fs::canonicalize("../examples/make").unwrap())
        .arg(&praxis)
        .arg(tree.join("stores"))
        .arg("picnic")
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", &home)
        .current_dir(&tree)
        .output()
        .unwrap();
    let store = tree.join("stores").join("picnic");
    let query = |view: &str, term: &str| {
        Command::new(&praxis)
            .args(["query", "--store"])
            .arg(&store)
            .args(["--view", view])
            .arg(term)
            .env_clear()
            .env("HOME", &home)
            .current_dir(&tree)
            .output()
            .unwrap()
            .stdout
    };
    let key = |name: &str| -> Vec<u8> {
        Vec::from(
            std::fs::read(store.join(".praxis/keys").join(name))
                .unwrap()
                .into_iter()
                .skip(32)
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
        )
    };
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let count = |folder: &str| {
        std::fs::read_dir(store.join(".praxis").join(folder))
            .unwrap()
            .count()
    };
    assert!(made.status.success(), "examples/make: {made:?}");
    let view = std::fs::read(store.join(".praxis/views/default")).unwrap();
    let (host, read) = (
        query("default", "(image accept px-1)"),
        query("default", "(image accept px-18)"),
    );
    let (goal, moved) = (
        query("default", "(intersect goals accepted)"),
        query("friday", "px-4"),
    );
    assert!(
        std::fs::read_dir(&home).unwrap().count() == 0
            && count("keys") == 4
            && count("machines") == 1
            && count("views") == 2
            && within(
                &view,
                &[b"trust ".to_vec(), key("host"), b" the host\n".to_vec()].concat()
            ) == 1
            && within(&view, b"\nmachine ") == 1
            && host == [b"key ".to_vec(), key("host"), b"\n".to_vec()].concat()
            && read.len() == 138
            && within(&read, &key("host")) == 1
            && goal.starts_with(b"px-16 [accepted")
            && moved.starts_with(b"px-4 [not accepted"),
        "the store's folder contains a key for each person and source, the program and the \
         key of its one machine, and its two named views, and the home folder stays empty; \
         the named view default trusts the host's key, which wrote each claim, so a \
         statement has the accept of the host's key and a claim with premises that accept \
         and the accept of the run that praxis work signed with the machine's key, and the \
         named view friday sets aside a statement that the host wrote: {made:?} {view:?} \
         {host:?} {read:?} {goal:?} {moved:?}"
    );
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
    [
        object.join("bin"),
        libexec.clone(),
        tree.join("opt"),
        tree.join("bin"),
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
}
