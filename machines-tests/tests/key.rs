use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

#[test]
fn key_makes_a_private_key_in_the_store_once_and_prints_its_key() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let praxis = |folder: &Path, home: &[(&str, &Path)], args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(folder)
            .env_clear()
            .envs(home.iter().copied())
            .output()
            .unwrap()
    };
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-key");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let below = dir.join("below");
    std::fs::create_dir_all(&below).unwrap();
    assert!(
        praxis(&dir, &[], &["init"]).status.success(),
        "praxis init makes the store"
    );
    let made = praxis(&below, &[], &["key", "me"]);
    assert!(
        made.status.success()
            && made.stderr.is_empty()
            && made.stdout.len() == 65
            && made.stdout.ends_with(b"\n")
            && made
                .stdout
                .iter()
                .take(64)
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)),
        "the command prints 64 hexadecimal digits and a newline: {made:?}"
    );
    let file = dir.join(".praxis").join("keys").join("me");
    assert!(file.is_file(), "{}", file.display());
    assert!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o777 == 0o600,
        "only the owner reads the private key"
    );
    let private = std::fs::read(&file).unwrap();
    let shown = praxis(&below, &[], &["key", "--public", "me"]);
    assert!(
        shown.status.success() && shown.stderr.is_empty() && shown.stdout == made.stdout,
        "the second form prints the same key: {shown:?}"
    );
    let again = praxis(&below, &[], &["key", "me"]);
    assert!(
        again.status.code().unwrap() == 1 && again.stdout.is_empty() && !again.stderr.is_empty(),
        "a second making under the name is refused: {again:?}"
    );
    assert!(
        std::fs::read(&file).unwrap() == private,
        "the refusal leaves the file as it was"
    );
    assert!(
        !below.join(".praxis").exists(),
        "the key is in the nearest store's folder"
    );
}

#[test]
fn key_with_store_makes_and_prints_a_key_in_the_named_store() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-key-store");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let other = dir.join("other");
    std::fs::create_dir_all(&other).unwrap();
    let [init, made, shown, turned] = [
        &["init", "--store", "../made"][..],
        &["key", "--store", "../made", "me"],
        &["key", "--store", "../made", "--public", "me"],
        &["key", "--public", "--store", "../made", "me"],
    ]
    .map(|args| {
        Command::new(&program)
            .args(args)
            .current_dir(&other)
            .env_clear()
            .output()
            .unwrap()
    });
    assert!(init.status.success(), "praxis init --store makes the store: {init:?}");
    assert!(
        made.status.success() && made.stderr.is_empty() && made.stdout.len() == 65,
        "praxis key --store prints the key: {made:?}"
    );
    assert!(
        dir.join("made").join(".praxis").join("keys").join("me").is_file(),
        "the private key is in the named store's folder"
    );
    assert!(
        shown.status.success() && shown.stderr.is_empty() && shown.stdout == made.stdout,
        "--public with --store prints the same key: {shown:?}"
    );
    assert!(
        turned.status.success() && turned.stdout == made.stdout,
        "--store follows --public as it precedes it: {turned:?}"
    );
    assert!(
        !other.join(".praxis").exists(),
        "the folder that the command ran in has no store"
    );
}
