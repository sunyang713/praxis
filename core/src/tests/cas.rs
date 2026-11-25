#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::store;
use crate::cas;

const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn a_blob_is_named_by_its_sha256() {
    let store = store("cas-named", std::process::id());
    assert_eq!(cas::put(&store.conn, b"").unwrap().to_string(), EMPTY);
    assert_eq!(cas::put(&store.conn, b"abc").unwrap().to_string(), ABC);
    assert_eq!(
        store
            .conn
            .query_row("SELECT content FROM blobs WHERE hash = ?1", [ABC], |r| {
                r.get::<_, Vec<u8>>(0)
            })
            .unwrap(),
        b"abc"
    );
}

#[test]
fn storing_the_same_bytes_twice_is_one_blob() {
    let store = store("cas-once", std::process::id());
    let first = cas::put(&store.conn, b"abc").unwrap();
    assert_eq!(cas::put(&store.conn, b"abc").unwrap(), first);
    let rows: i64 = store
        .conn
        .query_row("SELECT count(*) FROM blobs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 1);
}

#[test]
fn blobs_are_immutable() {
    let store = store("cas-immutable", std::process::id());
    cas::put(&store.conn, b"abc").unwrap();
    ["UPDATE blobs SET content = x'00'", "DELETE FROM blobs"]
        .iter()
        .for_each(|sql| {
            assert!(
                store
                    .conn
                    .execute(sql, [])
                    .unwrap_err()
                    .to_string()
                    .contains("blobs are immutable"),
                "{sql}"
            );
        });
}
