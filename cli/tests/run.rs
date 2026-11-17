#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::store;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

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
            "praxis: usage: praxis run [--store DIR] <id>\n       praxis work [--store DIR]\n"
                .into()
        )
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_drain_runs_the_queue_and_a_second_drain_on_the_store_is_refused() {
    let root = std::env::temp_dir().join(format!("praxis-cli-work-{}", std::process::id()));
    let home = root.join("home");
    std::fs::create_dir_all(home.join(".praxis/machines")).unwrap();
    let mut conn = store::open(&home.join(".praxis/praxis.db")).unwrap();
    let first = store::claim(&mut conn, "first").unwrap();
    let then = store::compose(
        &mut conn,
        &first,
        &store::Compose {
            claims: vec!["then".into()],
            deps: vec![(store::Ref::New(0), store::Ref::Existing(first.clone()))],
            ..store::Compose::default()
        },
    )
    .unwrap()
    .concat();
    store::enqueue(&mut conn, &[then.clone(), first.clone()]).unwrap();
    let machine = home.join(".praxis/machines/the-machine");
    let go = root.join("go");
    std::fs::write(
        &machine,
        format!(
            "#!/bin/sh\ni=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf done\n",
            go.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    let draining = Command::new(env!("CARGO_BIN_EXE_praxis"))
        .arg("work")
        .current_dir(&root)
        .env("HOME", &home)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    (0..200)
        .find(|_| {
            std::thread::sleep(std::time::Duration::from_millis(25));
            store::snapshot(&conn).unwrap().leased.contains(&first)
        })
        .unwrap();
    let (code, out, err) = praxis(&root, &home, &["work"]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(
        err.starts_with(&format!(
            "praxis: another drain holds {}: ",
            home.join(".praxis/drain").display()
        )),
        "{err}"
    );
    std::fs::write(&go, b"").unwrap();
    let drained = draining.wait_with_output().unwrap();
    assert_eq!(
        (
            drained.status.code(),
            String::from_utf8_lossy(&drained.stdout).into_owned()
        ),
        (
            Some(0),
            format!("{first}: answered, proved, accepted\n{then}: answered, proved, accepted\n")
        )
    );
    assert_eq!(store::snapshot(&conn).unwrap().truth, [first, then].into());
    assert_eq!(
        praxis(&root, &home, &["work"]),
        (Some(0), "nothing runnable\n".into(), String::new())
    );
    std::fs::remove_dir_all(&root).unwrap();
}
