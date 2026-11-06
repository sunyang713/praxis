//! The CAS of complete-spec `:81-93`: content addressing, immutability, and
//! the manifest encoding with its Merkle property.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::{Error, Hash, Manifest};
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

// The 32 raw bytes of a hash, read back from its hex.
fn raw(hash: &Hash) -> Vec<u8> {
    hash.to_string()
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn a_manifest_encodes_sorted_entries_byte_for_byte() {
    let (a, b) = (Hash::of(b"a"), Hash::of(b"b"));
    let manifest = Manifest::from([("src/z.rs".into(), b), ("a".into(), a)]);
    let bytes = praxis_cas::encode(&manifest).unwrap();
    let expected = [
        &1u32.to_le_bytes()[..],
        b"a",
        &raw(&a),
        &8u32.to_le_bytes()[..],
        b"src/z.rs",
        &raw(&b),
    ]
    .concat();
    assert_eq!(bytes, expected);
    assert_eq!(praxis_cas::decode(&bytes).unwrap(), manifest);
    assert_eq!(
        praxis_cas::decode(&praxis_cas::encode(&Manifest::new()).unwrap()).unwrap(),
        Manifest::new()
    );
}

#[test]
fn decode_refuses_what_encode_cannot_produce() {
    let one = |path: &str| {
        praxis_cas::encode(&Manifest::from([(path.into(), Hash::of(path.as_bytes()))])).unwrap()
    };
    let unsorted = [one("b"), one("a")].concat();
    let duplicated = [one("a"), one("a")].concat();
    [unsorted, duplicated].iter().for_each(|bytes| {
        assert!(matches!(
            praxis_cas::decode(bytes),
            Err(Error::NotCanonical)
        ));
    });
    // One entry for path "a" is 4 + 1 + 32 bytes; each cut lands in one field.
    [(3, "path length"), (4, "path"), (36, "hash")]
        .iter()
        .for_each(|(cut, field)| {
            let cut_short: Vec<u8> = one("a").into_iter().take(*cut).collect();
            assert_eq!(
                praxis_cas::decode(&cut_short).unwrap_err().to_string(),
                format!("manifest truncated in {field}")
            );
        });
}

#[test]
fn changing_a_referenced_blob_changes_the_manifest_hash() {
    let conn = db();
    let tree = |content: &[u8]| {
        let manifest = Manifest::from([
            ("README".into(), praxis_cas::put(&conn, b"same").unwrap()),
            (
                "src/lib.rs".into(),
                praxis_cas::put(&conn, content).unwrap(),
            ),
        ]);
        praxis_cas::put(&conn, &praxis_cas::encode(&manifest).unwrap()).unwrap()
    };
    let before = tree(b"fn a() {}");
    assert_eq!(tree(b"fn a() {}"), before);
    assert_ne!(tree(b"fn b() {}"), before);
    assert_eq!(
        praxis_cas::decode(&praxis_cas::get(&conn, &before).unwrap()).unwrap(),
        Manifest::from([
            ("README".into(), Hash::of(b"same")),
            ("src/lib.rs".into(), Hash::of(b"fn a() {}")),
        ])
    );
}
