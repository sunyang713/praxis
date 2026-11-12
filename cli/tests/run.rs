//! `praxis run <id>` (PD51), as a script calls it: the store nearest its
//! directory (PD53), the one machine in `$HOME/.praxis/machines/` (PD49),
//! how the machine ended on stdout, and exit 0 only when it answered.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::store;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

// `praxis run` with `args`, started in `dir` with HOME `home`: its exit
// code, stdout, and stderr.
fn praxis(dir: &Path, home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_praxis"))
        .args(args)
        .current_dir(dir)
        .env("HOME", home)
        .output()
        .unwrap();
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn a_run_finds_the_store_from_where_it_starts_and_says_how_the_machine_ended() {
    let root = std::env::temp_dir().join(format!("praxis-cli-run-{}", std::process::id()));
    let (deep, home) = (root.join("project/src"), root.join("home"));
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(home.join(".praxis/machines")).unwrap();
    std::fs::create_dir_all(root.join("project/.praxis")).unwrap();
    let mut conn = store::open(&root.join("project/.praxis/praxis.db")).unwrap();
    let claim = store::claim(&mut conn, "say done").unwrap();
    let machine = home.join(".praxis/machines/the-machine");
    let install = |script: &str| {
        std::fs::write(&machine, script).unwrap();
        std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    install("#!/bin/sh\nprintf why >&2\nexit 3\n");
    assert_eq!(
        praxis(&deep, &home, &["run", &claim]),
        (Some(1), "exit 3, unproved\n".into(), String::new())
    );
    install("#!/bin/sh\nprintf done\n");
    assert_eq!(
        praxis(&deep, &home, &["run", &claim]),
        (Some(0), "answered, proved\n".into(), String::new())
    );
    assert_eq!(
        store::proofs(&conn, &store::snapshot(&conn).unwrap())
            .unwrap()
            .get(&claim),
        Some(&b"done".to_vec())
    );
    assert_eq!(
        store::work(&conn)
            .unwrap()
            .iter()
            .map(|done| done.end)
            .collect::<Vec<_>>(),
        [
            store::End::Exit(std::num::NonZeroI32::new(3).unwrap()),
            store::End::Answered
        ]
    );
    assert_eq!(
        praxis(&deep, &home, &[]),
        (
            Some(1),
            String::new(),
            "praxis: usage: praxis run [--store DIR] <id>\n".into()
        )
    );
    std::fs::remove_dir_all(&root).unwrap();
}
