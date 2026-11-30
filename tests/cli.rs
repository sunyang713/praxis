use praxis_core::{At, By, End, Executed, Exit, Machine, Parts, Place, Revision, Store};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const LIMIT: Duration = Duration::from_secs(10);

fn fixed() -> SystemTime {
    UNIX_EPOCH
}

fn keyed(home: &Path) -> praxis::Person {
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "tester", "-f"])
        .arg(home.join(".ssh/id_ed25519"))
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    praxis::person(home).unwrap()
}

fn root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-cli-{name}"));
    root.exists()
        .then(|| std::fs::remove_dir_all(&root).unwrap());
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn praxis(root: &Path, start: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let ran = Command::new(env!("CARGO_BIN_EXE_praxis"))
        .args(args)
        .current_dir(start)
        .env("HOME", root.join("home"))
        .output()
        .unwrap();
    (
        String::from_utf8(ran.stdout).unwrap(),
        String::from_utf8(ran.stderr).unwrap(),
        ran.status.code(),
    )
}

fn stated(text: &str) -> Parts {
    Parts {
        statement: text.as_bytes().to_vec(),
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

fn claim(store: &mut Store, parts: &Parts) -> String {
    praxis_core::claim(
        store,
        parts,
        &By {
            machine: &Machine::Bytes(b"#!/bin/sh\nexec cat >/dev/null\n".to_vec()),
            answer: &|_| Ok(Vec::new()),
            limit: LIMIT,
        },
    )
    .unwrap()
    .id
}

fn last(store: &Store) -> String {
    praxis_core::reconcile(store, &At::Now(fixed), &BTreeSet::new())
        .unwrap()
        .actions
        .last()
        .unwrap()
        .id
        .clone()
}

#[test]
fn hold_assign_and_work_find_the_store_from_where_they_start() {
    let root = root("work");
    let me = keyed(&root.join("home"));
    let project = root.join("project");
    let deep = project.join("a/b");
    std::fs::create_dir_all(&deep).unwrap();
    let mut store = praxis_core::open(Place::At(&project)).unwrap();
    let [claim, second] = ["Peak load is 60,000", "Capacity is 100,000"]
        .map(|statement| claim(&mut store, &stated(statement)));
    let script = "#!/bin/sh\ncat >/dev/null\nexit 0\n";
    std::fs::write(deep.join("accepts"), script).unwrap();
    let machine = praxis_core::hash(script.as_bytes());
    let (held, err, code) = praxis(&root, &deep, &["hold", "accepts"]);
    assert_eq!(
        (held.lines().collect::<BTreeSet<_>>(), code),
        (BTreeSet::from([me.id.as_str(), machine.as_str()]), Some(0)),
        "{err}"
    );
    let (idle, _, _) = praxis(&root, &deep, &["work"]);
    assert_eq!(idle, "nothing to work\n");
    let (assigned, err, code) = praxis(&root, &deep, &["assign", "px-1", "accepts"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(assigned.trim(), last(&store));
    let (worked, err, code) = praxis(&root, &deep, &["work"]);
    assert_eq!(
        (worked, err.as_str(), code),
        (format!("px-1 {}: accepted\n", &machine[..8]), "", Some(0))
    );
    assert_eq!(
        praxis_core::reconcile(&store, &At::Now(fixed), &BTreeSet::from([machine.clone()]))
            .unwrap()
            .accept,
        BTreeSet::from([(claim, machine.clone())])
    );
    let (again, _, code) = praxis(&root, &deep, &["work"]);
    assert_eq!((again.as_str(), code), ("nothing to work\n", Some(0)));
    let (dropped, _, _) = praxis(&root, &deep, &["unhold", &machine]);
    assert_eq!(dropped, format!("{}\n", me.id));
    let asks = "#!/bin/sh\ntail -n 1 | grep -q '^the word$' && exit 0\nprintf 'the word'\nexit 2\n";
    std::fs::write(deep.join("asks"), asks).unwrap();
    let asking = praxis_core::hash(asks.as_bytes());
    let (_, err, code) = praxis(&root, &deep, &["hold", "asks"]);
    assert_eq!(code, Some(0), "{err}");
    let (_, err, code) = praxis(&root, &deep, &["assign", "px-2", "asks"]);
    assert_eq!(code, Some(0), "{err}");
    let (offered, err, code) = praxis(&root, &deep, &["work"]);
    assert_eq!(
        (offered, err.as_str(), code),
        (format!("px-2 {}: accepted\n", &asking[..8]), "", Some(0)),
        "a worker offers what the machine printed on the run that gave no answer"
    );
    assert_eq!(
        praxis_core::reconcile(&store, &At::Now(fixed), &BTreeSet::from([asking.clone()]))
            .unwrap()
            .accept,
        BTreeSet::from([(second, asking)])
    );
}

#[test]
fn diff_prints_each_claim_made_worse_with_its_reason_and_its_cause() {
    let root = root("diff");
    let me = keyed(&root.join("home"));
    let mut store = praxis_core::open(Place::At(&root)).unwrap();
    let accept = |store: &mut Store, id: &String| {
        praxis::judge(store, &me, id, "yes", fixed).unwrap();
    };
    let [hundred, rate, capacity, peak, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000",
        "Capacity is 100,000",
        "Peak load is 60,000",
        "The fleet serves peak load",
    ]
    .map(|statement| claim(&mut store, &stated(statement)));
    let product = claim(&mut store, &gives(&[&hundred, &rate], Some(&capacity)));
    let margin = claim(&mut store, &gives(&[&capacity, &peak], Some(&serves)));
    [&hundred, &rate, &peak, &product, &margin]
        .into_iter()
        .for_each(|id| accept(&mut store, id));
    let before = last(&store);
    let ten = praxis::by(&me, |by| {
        praxis_core::revise(
            &mut store,
            &Revision::Claim(stated("The fleet has 10 nodes")),
            &[hundred],
            by,
        )
    })
    .unwrap()
    .id;
    accept(&mut store, &ten);
    let after = last(&store);
    let (printed, err, code) = praxis(&root, &root, &["diff", &before, &after]);
    assert_eq!(
        (printed.lines().collect::<BTreeSet<_>>(), code),
        (
            [
                "Capacity is 100,000",
                "The fleet serves peak load",
                "  no longer follows",
                "  cause: The fleet has 10 nodes",
            ]
            .into_iter()
            .collect(),
            Some(1)
        ),
        "{err}"
    );
    assert_eq!(printed.lines().count(), 6);
    let (to_now, _, _) = praxis(&root, &root, &["diff", &before]);
    assert_eq!(to_now, printed);
    let (none, _, code) = praxis(&root, &root, &["diff", &after, &after]);
    assert_eq!((none.as_str(), code), ("nothing made worse\n", Some(0)));
}

#[test]
fn a_persons_machine_accepts_the_word_its_key_signed_and_no_other() {
    let root = root("person");
    let me = keyed(&root.join("home"));
    let other = keyed(&root.join("other"));
    assert_ne!(me.id, other.id);
    let mut store = praxis_core::open(Place::At(&root)).unwrap();
    let first = claim(&mut store, &stated("first"));
    let second = claim(&mut store, &stated("second"));
    let stated = |store: &Store, claim: &String| {
        praxis_core::context(
            &praxis_core::reconcile(store, &At::Now(fixed), &BTreeSet::new())
                .unwrap()
                .claims,
            claim,
        )
        .unwrap()
    };
    let offered = |store: &mut Store, claim: &String, answer: &[u8]| match praxis::by(&me, |by| {
        praxis_core::execute(store, claim, &me.machine, answer, LIMIT, Some(by))
    })
    .unwrap()
    {
        Executed::Execution { exit, .. } => Ok(exit),
        Executed::NoAnswer(end) => Err(end),
    };
    let forged = praxis::signed(&other.key, &stated(&store, &first), "yes").unwrap();
    assert_eq!(offered(&mut store, &first, &forged), Err(End::Exit(2)));
    assert_eq!(offered(&mut store, &first, b""), Err(End::Exit(2)));
    let no = praxis::signed(&me.key, &stated(&store, &first), "no").unwrap();
    assert_eq!(
        offered(&mut store, &second, &no),
        Err(End::Exit(2)),
        "a word signed over one claim is no word on another"
    );
    assert_eq!(offered(&mut store, &first, &no), Ok(Exit::Reject));
    let yes = praxis::signed(&me.key, &stated(&store, &second), "yes").unwrap();
    assert_eq!(offered(&mut store, &second, &yes), Ok(Exit::Accept));
    assert_eq!(
        praxis::by(&other, |by| praxis_core::assign(
            &mut store,
            &first,
            &me.machine,
            &By {
                machine: &me.machine,
                ..*by
            }
        ))
        .map(|wrote| wrote.id)
        .map_err(|e| e.to_string()),
        Err(praxis_core::Refusal::NotAccepted {
            machine: me.id.clone(),
            end: End::Exit(2)
        }
        .to_string()),
        "an action another key signed is not by this person"
    );
}

#[test]
fn a_store_of_an_earlier_schema_is_refused_and_left_unwritten() {
    let root = root("earlier");
    std::fs::create_dir_all(root.join(".praxis")).unwrap();
    let db = root.join(".praxis/praxis.db");
    let made = Command::new("sqlite3")
        .arg(&db)
        .arg("CREATE TABLE event (seq INTEGER PRIMARY KEY);")
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    let before = std::fs::read(&db).unwrap();
    let (out, err, code) = praxis(&root, &root, &["work"]);
    assert_eq!((out.as_str(), code), ("", Some(1)), "{err}");
    assert!(err.contains("earlier schema"), "{err}");
    assert_eq!(std::fs::read(&db).unwrap(), before);
}
