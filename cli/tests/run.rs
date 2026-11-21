#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::store::{self, Detail, Parts};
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

fn stated(statement: &str) -> Parts {
    Parts {
        statement: statement.as_bytes().to_vec(),
        ..Parts::default()
    }
}

fn gives(premises: &[&String], conclusion: Option<&String>) -> Parts {
    Parts {
        statement: Vec::new(),
        premises: premises.iter().map(|id| (*id).clone()).collect(),
        conclusion: conclusion.cloned(),
    }
}

const USAGE: &str = "praxis: usage: praxis run [--store DIR] <id>\n       praxis work [--store DIR]\n       praxis diff [--store DIR] <earlier seq> <later seq>\n";

#[test]
fn a_run_finds_the_store_from_where_it_starts_and_says_how_the_machine_ended() {
    let root = std::env::temp_dir().join(format!("praxis-cli-run-{}", std::process::id()));
    let (deep, home) = (root.join("project/src"), root.join("home"));
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(home.join(".praxis/machines")).unwrap();
    std::fs::create_dir_all(root.join("project/.praxis")).unwrap();
    let mut conn = store::open(&root.join("project/.praxis/praxis.db")).unwrap();
    let claim = store::claim(&mut conn, &stated("Peak load is 60,000")).unwrap();
    let machine = home.join(".praxis/machines/the-machine");
    let install = |script: &str| {
        std::fs::write(&machine, script).unwrap();
        std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    install("#!/bin/sh\nprintf why >&2\nexit 3\n");
    assert_eq!(
        praxis(&deep, &home, &["run", "px-1"]),
        (Some(1), "exit 3, not accepted\n".into(), String::new())
    );
    install("#!/bin/sh\nprintf done\n");
    assert_eq!(
        praxis(&deep, &home, &["run", &claim]),
        (Some(0), "accepted\n".into(), String::new())
    );
    assert_eq!(
        store::log(&conn)
            .unwrap()
            .into_iter()
            .filter_map(|event| match event.detail {
                Detail::Execute(execution) => Some((event.claim, execution.code)),
                Detail::Claim(_) | Detail::Revise { .. } => None,
            })
            .collect::<Vec<_>>(),
        [(claim.clone(), 3), (claim, 0)]
    );
    assert_eq!(
        praxis(&deep, &home, &["run", "px-2"]),
        (Some(1), String::new(), "praxis: no claim px-2\n".into())
    );
    assert_eq!(
        praxis(&deep, &home, &[]),
        (Some(1), String::new(), USAGE.into())
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn work_reconciles_the_queue_and_a_second_on_the_store_is_refused() {
    let root = std::env::temp_dir().join(format!("praxis-cli-work-{}", std::process::id()));
    let home = root.join("home");
    std::fs::create_dir_all(home.join(".praxis/machines")).unwrap();
    let mut conn = store::open(&home.join(".praxis/praxis.db")).unwrap();
    let first = store::claim(&mut conn, &stated("first")).unwrap();
    let then = store::claim(&mut conn, &stated("then")).unwrap();
    let machine = home.join(".praxis/machines/the-machine");
    let go = root.join("go");
    let script = format!(
        "#!/bin/sh\ni=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf done\n",
        go.display()
    );
    std::fs::write(&machine, &script).unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    let hash = store::Hash::of(script.as_bytes()).to_string();
    store::enqueue(
        &mut conn,
        &[(then.clone(), hash.clone()), (first.clone(), hash.clone())],
    )
    .unwrap();
    let working = Command::new(env!("CARGO_BIN_EXE_praxis"))
        .arg("work")
        .current_dir(&root)
        .env("HOME", &home)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    (0..200)
        .find(|_| {
            std::thread::sleep(std::time::Duration::from_millis(25));
            store::live(&conn)
                .unwrap()
                .leased
                .contains(&(then.clone(), hash.clone()))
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
    let worked = working.wait_with_output().unwrap();
    assert_eq!(
        (
            worked.status.code(),
            String::from_utf8_lossy(&worked.stdout).into_owned()
        ),
        (
            Some(0),
            "px-2 the-machine: accepted\npx-1 the-machine: accepted\n".to_owned()
        )
    );
    assert_eq!(
        praxis(&root, &home, &["work"]),
        (Some(0), "nothing queued\n".into(), String::new())
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn diff_prints_each_violation_between_two_points_with_its_reason_and_its_cause() {
    let root = std::env::temp_dir().join(format!("praxis-cli-diff-{}", std::process::id()));
    std::fs::create_dir_all(root.join(".praxis")).unwrap();
    let mut conn = store::open(&root.join(".praxis/praxis.db")).unwrap();
    let [hundred, rate, peak, capacity, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000 requests a second",
        "Peak load is 60,000",
        "Capacity is 100,000",
        "The fleet serves peak load",
    ]
    .map(|statement| store::claim(&mut conn, &stated(statement)).unwrap());
    let product = store::claim(&mut conn, &gives(&[&hundred, &rate], Some(&capacity))).unwrap();
    let margin = store::claim(&mut conn, &gives(&[&capacity, &peak], Some(&serves))).unwrap();
    let by = |conn: &mut store::Connection, machine: &[u8], claim: &String| {
        store::execute(conn, claim, machine, 0, b"").unwrap()
    };
    let last = |conn: &store::Connection| store::log(conn).unwrap().last().unwrap().seq;
    [&hundred, &rate, &peak, &serves]
        .into_iter()
        .for_each(|claim| drop(by(&mut conn, b"a person", claim)));
    [&product, &margin]
        .into_iter()
        .for_each(|claim| drop(by(&mut conn, b"a calculator", claim)));
    let t0 = last(&conn).to_string();
    let ten = store::revise(&mut conn, &stated("The fleet has 10 nodes"), &hundred).unwrap();
    by(&mut conn, b"a person", &ten);
    let less = store::revise(&mut conn, &stated("Capacity is 10,000"), &capacity).unwrap();
    let revised = store::revise(
        &mut conn,
        &gives(&[&ten, &rate], Some(&less)),
        &gives(&[&ten, &rate], Some(&capacity)).id(),
    )
    .unwrap();
    by(&mut conn, b"a calculator", &revised);
    let not = store::claim(&mut conn, &gives(&[&less, &peak, &serves], None)).unwrap();
    by(&mut conn, b"a calculator", &not);
    let t3 = last(&conn).to_string();
    assert_eq!(
        praxis(&root, &root, &["diff", &t0, &t3]),
        (
            Some(1),
            "violation: The fleet serves peak load\n  cannot stand with: Capacity is 10,000 · Peak load is 60,000\n  cause: The fleet has 10 nodes\n"
                .into(),
            String::new()
        )
    );
    assert_eq!(
        praxis(&root, &root, &["diff", &t0, &t0]),
        (Some(0), "no violations\n".into(), String::new())
    );
    std::fs::remove_dir_all(&root).unwrap();
}
