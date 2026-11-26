#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{TMP, assign, claim, declare, gives, head, now, stated, store};
use crate::{End, Error, Machine, Parts, Place, Term, Worker};
use std::path::Path;
use std::time::{Duration, Instant};

#[test]
fn a_store_is_found_from_where_a_command_starts_upward() {
    let root = Path::new("/tmp").join(format!("praxis-nearest-{}", std::process::id()));
    root.exists()
        .then(|| std::fs::remove_dir_all(&root).unwrap());
    let [home, project, deep] = [
        root.join("home"),
        root.join("project"),
        root.join("project/a/b"),
    ];
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    assert_eq!(
        crate::open(Place::Nearest {
            start: &deep,
            home: &home
        })
        .unwrap()
        .dir,
        home.join(".praxis")
    );
    crate::open(Place::At(&project)).unwrap();
    assert_eq!(
        crate::open(Place::Nearest {
            start: &deep,
            home: &home
        })
        .unwrap()
        .dir,
        project.join(".praxis")
    );
}

#[test]
fn a_store_of_an_earlier_schema_is_refused_and_left_as_it_was() {
    let root = Path::new(TMP).join(format!("earlier-{}", std::process::id()));
    root.exists()
        .then(|| std::fs::remove_dir_all(&root).unwrap());
    std::fs::create_dir_all(root.join(".praxis")).unwrap();
    let db = root.join(".praxis/praxis.db");
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch("CREATE TABLE log (seq INTEGER PRIMARY KEY);")
        .unwrap();
    let before = std::fs::read(&db).unwrap();
    assert_eq!(
        crate::open(Place::At(&root))
            .map(|_| ())
            .map_err(|e| e.to_string()),
        Err(Error::OtherSchema(root.join(".praxis")).to_string())
    );
    assert_eq!(std::fs::read(&db).unwrap(), before);
}

#[test]
fn a_blob_is_named_by_its_sha256_and_stored_once() {
    assert_eq!(
        crate::hash(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let mut store = store("cas-once", std::process::id());
    let a = claim(&mut store, &stated("a"));
    let script = b"#!/bin/sh\nexit 0\n".to_vec();
    assign(&mut store, &a, &Machine::Bytes(script.clone()));
    declare(&mut store, &[Machine::Bytes(script.clone())]);
    let conn = rusqlite::Connection::open(store.dir.join("praxis.db")).unwrap();
    assert_eq!(
        conn.query_row(
            "SELECT count(*), max(content) FROM blobs WHERE hash = ?1",
            [crate::hash(&script)],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?))
        )
        .unwrap(),
        (1, script)
    );
}

#[test]
fn a_context_is_the_statement_then_each_premise_then_the_conclusion() {
    let claims = [
        ("a", "The fleet has 100 nodes"),
        ("b", "b"),
        ("c", "Capacity is 100,000"),
    ]
    .into_iter()
    .map(|(id, statement)| (id.to_owned(), stated(statement)))
    .chain([(
        "k".to_owned(),
        gives(&[&"a".to_owned(), &"b".to_owned()], Some(&"c".to_owned())),
    )])
    .collect();
    assert_eq!(
        crate::context(&claims, "k").map(String::from_utf8),
        Some(Ok("statement 0\n\n\
             premise 23\nThe fleet has 100 nodes\n\
             premise 1\nb\n\
             conclusion 19\nCapacity is 100,000\n"
            .to_owned()))
    );
    assert_eq!(
        crate::context(&claims, "a"),
        Some(b"statement 23\nThe fleet has 100 nodes\n".to_vec())
    );
}

#[test]
fn a_shell_machine_reads_every_record_back() {
    let mut store = store("context-shell", std::process::id());
    let bytes = b"statement 3\nabc\n# heading\npremise 1\n\0\xff no newline".to_vec();
    let odd = claim(
        &mut store,
        &Parts {
            statement: bytes.clone(),
            ..Parts::default()
        },
    );
    let blank = claim(&mut store, &stated("\n\n"));
    let end = claim(&mut store, &stated("premise 5\n"));
    let k = claim(&mut store, &gives(&[&odd, &blank], Some(&end)));
    let reader = br#"#!/bin/sh
while IFS= read -r header; do
  printf '[%s]' "${header% *}"
  dd bs=1 count="${header##* }" 2>/dev/null
  [ -z "$(dd bs=1 count=1 2>/dev/null)" ] || exit 2
  printf ']'
done
"#
    .to_vec();
    assign(&mut store, &k, &Machine::Bytes(reader.clone()));
    let someone = super::person("someone");
    let environment = declare(&mut store, &[Machine::Bytes(reader), super::by(&someone)]);
    [&odd, &blank]
        .into_iter()
        .for_each(|premise| drop(super::execute(&mut store, premise, &someone, 0)));
    let parents = head(&store);
    let reconciled = crate::reconcile(
        &mut store,
        parents.first().map(String::as_str),
        &environment,
        &Term::Set(crate::Set::All),
        &Worker {
            name: "test",
            limit: Duration::from_secs(10),
            now: Instant::now,
        },
    )
    .unwrap();
    assert_eq!(
        reconciled
            .ended
            .iter()
            .map(|ended| ended.end)
            .collect::<Vec<_>>(),
        [End::Answered]
    );
    let answer = now(&store, &environment)
        .executions
        .iter()
        .find(|execution| execution.machine != someone)
        .unwrap()
        .answer
        .clone();
    let premises: Vec<&[u8]> = [(&odd, bytes.as_slice()), (&blank, b"\n\n".as_slice())]
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>()
        .into_values()
        .collect();
    let conn = rusqlite::Connection::open(store.dir.join("praxis.db")).unwrap();
    assert_eq!(
        conn.query_row("SELECT content FROM blobs WHERE hash = ?1", [answer], |r| {
            r.get::<_, Vec<u8>>(0)
        })
        .unwrap(),
        [
            &b"[statement]][premise]"[..],
            premises.first().unwrap(),
            b"][premise]",
            premises.get(1).unwrap(),
            b"][conclusion]premise 5\n]",
        ]
        .concat()
    );
}
