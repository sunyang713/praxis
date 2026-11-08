//! The CAS of complete-spec `:81-93`: content addressing and immutability.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::{Error, Hash};
use rusqlite::Connection;

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    praxis_cas::init(&conn).unwrap();
    conn
}

// FIPS 180-2 test vectors.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn a_blob_is_named_by_its_sha256() {
    let conn = db();
    assert_eq!(praxis_cas::put(&conn, b"").unwrap().to_string(), EMPTY);
    assert_eq!(praxis_cas::put(&conn, b"abc").unwrap().to_string(), ABC);
    assert_eq!(
        praxis_cas::get(&conn, &ABC.parse().unwrap()).unwrap(),
        b"abc"
    );
}

#[test]
fn storing_the_same_bytes_twice_is_one_blob() {
    let conn = db();
    let first = praxis_cas::put(&conn, b"abc").unwrap();
    assert_eq!(praxis_cas::put(&conn, b"abc").unwrap(), first);
    let rows: i64 = conn
        .query_row("SELECT count(*) FROM blobs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 1);
}

#[test]
fn blobs_are_immutable() {
    let conn = db();
    praxis_cas::put(&conn, b"abc").unwrap();
    ["UPDATE blobs SET content = x'00'", "DELETE FROM blobs"]
        .iter()
        .for_each(|sql| {
            assert!(
                conn.execute(sql, [])
                    .unwrap_err()
                    .to_string()
                    .contains("blobs are immutable"),
                "{sql}"
            );
        });
}

#[test]
fn an_absent_hash_is_missing() {
    let conn = db();
    assert!(matches!(
        praxis_cas::get(&conn, &Hash::of(b"never stored")),
        Err(Error::Missing(_))
    ));
}

#[test]
fn a_hash_reads_back_from_its_hex() {
    let hash = Hash::of(b"abc");
    assert_eq!(hash.to_string().parse::<Hash>().unwrap(), hash);
    let short: String = ABC.chars().skip(1).collect();
    [short.clone(), ABC.to_uppercase(), format!("{short}g")]
        .iter()
        .for_each(|text| {
            assert!(
                matches!(text.parse::<Hash>(), Err(Error::NotAHash(_))),
                "{text}"
            );
        });
}
