#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::{Interface, Parts, Place, Point, Store};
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

fn install(store: &Store, script: &str) -> String {
    let folder = store.dir.join("machines");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("the-machine"), script).unwrap();
    std::fs::set_permissions(
        folder.join("the-machine"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    praxis_core::at(store, Point::Live, &|_| true)
        .unwrap()
        .machines
        .into_keys()
        .next()
        .unwrap()
}

const USAGE: &str = "usage: praxis tui [--store DIR]\n       praxis mcp\n       praxis work [--store DIR]\n       praxis enqueue [--store DIR] <claim>\n       praxis diff [--store DIR] <earlier seq> <later seq>\n";

#[test]
fn enqueue_finds_the_store_from_where_it_starts_and_queues_the_claim_for_each_machine() {
    let root = std::env::temp_dir().join(format!("praxis-cli-enqueue-{}", std::process::id()));
    let (deep, home) = (root.join("project/src"), root.join("home"));
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let mut store = praxis_core::open(Place::At(&root.join("project"))).unwrap();
    let claim = praxis_core::claim(&mut store, &stated("Peak load is 60,000")).unwrap();
    assert_eq!(
        praxis(&deep, &home, &["enqueue", "px-1"]),
        (
            Some(1),
            String::new(),
            format!(
                "praxis: no machine in {} to queue for\n",
                root.canonicalize()
                    .unwrap()
                    .join("project/.praxis/machines")
                    .display()
            )
        )
    );
    let machine = install(&store, "#!/bin/sh\nprintf done\n");
    assert_eq!(
        praxis(&deep, &home, &["enqueue", "px-1"]),
        (Some(0), String::new(), String::new())
    );
    assert_eq!(
        praxis_core::at(&store, Point::Live, &|_| true)
            .unwrap()
            .queued,
        [(claim, machine)]
    );
    assert_eq!(
        praxis(&deep, &home, &["enqueue", "px-2"]),
        (Some(1), String::new(), "praxis: no claim px-2\n".into())
    );
    assert_eq!(
        praxis(&deep, &home, &["run", "px-1"]),
        (Some(1), String::new(), USAGE.into())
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
    std::fs::create_dir_all(&home).unwrap();
    let mut store = praxis_core::open(Place::At(&home)).unwrap();
    let first = praxis_core::claim(&mut store, &stated("first")).unwrap();
    let then = praxis_core::claim(&mut store, &stated("then")).unwrap();
    let go = root.join("go");
    let hash = install(
        &store,
        &format!(
            "#!/bin/sh\ni=0; while [ ! -e '{}' ] && [ $i -lt 200 ]; do i=$((i+1)); sleep 0.05; done; printf done\n",
            go.display()
        ),
    );
    praxis_core::enqueue(
        &mut store,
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
            praxis_core::at(&store, Point::Live, &|_| true)
                .unwrap()
                .leased
                .contains(&(then.clone(), hash.clone()))
        })
        .unwrap();
    let (code, out, err) = praxis(&root, &home, &["work"]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(
        err.starts_with(&format!(
            "praxis: another reconciliation holds {}: ",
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
    let mut store = praxis_core::open(Place::At(&root)).unwrap();
    let [hundred, rate, peak, capacity, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000 requests a second",
        "Peak load is 60,000",
        "Capacity is 100,000",
        "The fleet serves peak load",
    ]
    .map(|statement| praxis_core::claim(&mut store, &stated(statement)).unwrap());
    let product =
        praxis_core::claim(&mut store, &gives(&[&hundred, &rate], Some(&capacity))).unwrap();
    let margin =
        praxis_core::claim(&mut store, &gives(&[&capacity, &peak], Some(&serves))).unwrap();
    let by = |store: &mut Store, name: &str, claim: &String| {
        let machine = Interface {
            name: name.to_owned(),
            abbrev: "3f9a2c".to_owned(),
            client: None,
        };
        praxis_core::execute(store, claim, &machine, 0, b"").unwrap();
    };
    let last = |store: &Store| {
        praxis_core::at(store, Point::Live, &|_| true)
            .unwrap()
            .seq
            .to_string()
    };
    [&hundred, &rate, &peak, &serves]
        .into_iter()
        .for_each(|claim| by(&mut store, "person", claim));
    [&product, &margin]
        .into_iter()
        .for_each(|claim| by(&mut store, "calculator", claim));
    let t0 = last(&store);
    let ten = praxis_core::revise(&mut store, &stated("The fleet has 10 nodes"), &hundred).unwrap();
    by(&mut store, "person", &ten);
    let less = praxis_core::revise(&mut store, &stated("Capacity is 10,000"), &capacity).unwrap();
    let revised = praxis_core::revise(
        &mut store,
        &gives(&[&ten, &rate], Some(&less)),
        &gives(&[&ten, &rate], Some(&capacity)).id(),
    )
    .unwrap();
    by(&mut store, "calculator", &revised);
    let not = praxis_core::claim(&mut store, &gives(&[&less, &peak, &serves], None)).unwrap();
    by(&mut store, "calculator", &not);
    let t3 = last(&store);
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
