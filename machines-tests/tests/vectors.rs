use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const VECTORS: &str = "../core/vectors";
const NODES: &str = "7a75e690fa8f96b13f5c386f526abc1910d4be7edd5d03500ea0823f2d9fd403";
const EACH: &str = "9fbb92fd631770f14f874b424a1b699cb04bba0667f448a21573d41befd5e359";
const SUMMED: &str = "d319a15a6304c0bf4ef574d276362a27f3f0328c8358ba1f03a1acd84a9471be";
const HUNDRED: &str = "16e0bd9b2cd09a48c82fee7ae170f40e759f7d4455823e4326989459974bb63e";
const HUNDRED_FIFTY: &str = "db41c78b9cebfe2685c0a106326be54c91b0733f942b2e7196aac6398518ce00";

const STATEMENTS: [(&str, &[u8]); 5] = [
    (NODES, b"The fleet has 100 nodes"),
    (
        EACH,
        b"Each node of the fleet has a capacity of 1,000 requests a second",
    ),
    (
        SUMMED,
        b"The fleet's capacity is the sum of the capacities of its nodes",
    ),
    (HUNDRED, b"The fleet's capacity is 100,000 requests a second"),
    (
        HUNDRED_FIFTY,
        b"The fleet's capacity is 150,000 requests a second",
    ),
];

const PREMISED: [(&str, &[&str], &[&str]); 3] = [
    (
        "d2830c3363c57ccfa3234d3d706dd0b0affe20983fb8879e509ce4b70b13534b",
        &[NODES, EACH, SUMMED],
        &[HUNDRED],
    ),
    (
        "80a720495e75c57ad5227dd7f028964363b30000cd587064cc0bb9df207b04be",
        &[NODES, EACH, SUMMED],
        &[HUNDRED_FIFTY],
    ),
    (
        "f4535d395f1561faac376a6de1b85d44135bb66825f556ac8476030c9347e256",
        &[HUNDRED, HUNDRED_FIFTY],
        &[],
    ),
];

fn scratch(name: &str) -> PathBuf {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join(name);
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn vector(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(VECTORS).join(name)).unwrap()
}

fn praxis(home: &Path, args: &[&str], input: &[u8]) -> (Option<i32>, String, String) {
    let mut child = Command::new(std::fs::canonicalize("../target/release/praxis").unwrap())
        .args(args)
        .current_dir(home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let Output {
        status,
        stdout,
        stderr,
    } = child.wait_with_output().unwrap();
    (
        status.code(),
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}

#[test]
fn praxis_claim_writes_each_claim_of_the_vectors_under_its_files_name() {
    let home = scratch("praxis-vectors-claims");
    let made = [&["init", "--store", "."][..], &["key", "me"]].map(|args| praxis(&home, args, b"").0);
    assert!(made == [Some(0), Some(0)], "praxis init and praxis key me");
    let stated: Vec<(Option<i32>, String, String)> = STATEMENTS
        .iter()
        .map(|(id, _)| praxis(&home, &["claim", "--key", "me"], &vector(id)))
        .collect();
    let premised: Vec<(Option<i32>, String, String)> = PREMISED
        .iter()
        .map(|(_, premises, conclusion)| {
            praxis(
                &home,
                &["claim", "--key", "me"]
                    .into_iter()
                    .chain(premises.iter().flat_map(|premise| ["--premise", *premise]))
                    .chain(
                        conclusion
                            .iter()
                            .flat_map(|conclusion| ["--conclusion", *conclusion]),
                    )
                    .collect::<Vec<&str>>(),
                b"",
            )
        })
        .collect();
    let written = [stated, premised].concat();
    assert!(
        written
            == STATEMENTS
                .iter()
                .map(|(id, _)| id)
                .chain(PREMISED.iter().map(|(id, ..)| id))
                .map(|id| (Some(0), format!("{id}\n"), String::new()))
                .collect::<Vec<_>>(),
        "praxis claim prints each claim's id, which is the name of the claim's file: \
         {written:?}"
    );
    assert!(
        STATEMENTS
            .iter()
            .map(|(id, _)| vector(id))
            .collect::<Vec<_>>()
            == STATEMENTS
                .iter()
                .map(|(_, bytes)| bytes.to_vec())
                .collect::<Vec<_>>(),
        "a statement's file contains the statement's bytes"
    );
    assert!(
        PREMISED
            .iter()
            .map(|(id, ..)| vector(id))
            .collect::<Vec<_>>()
            == PREMISED
                .iter()
                .map(|(_, premises, conclusion)| {
                    Vec::from(
                        conclusion
                            .iter()
                            .map(|id| format!("00{id}\n"))
                            .chain(premises.iter().map(|id| format!("01{id}\n")))
                            .collect::<String>(),
                    )
                })
                .collect::<Vec<_>>(),
        "the file of a claim with premises has one line for each id, the role byte and the \
         id in hexadecimal digits, the conclusion first and the premises in ascending order"
    );
    let hashed: Vec<Vec<u8>> = PREMISED
        .iter()
        .map(|(id, ..)| {
            Command::new("sh")
                .args([
                    "-c",
                    r#"perl -e 'local $/; $_ = <STDIN>; s/\s//g; print pack("H*", $_)' <"$1" | shasum -a 256"#,
                    "sh",
                    *id,
                ])
                .current_dir(VECTORS)
                .output()
                .unwrap()
                .stdout
        })
        .collect();
    assert!(
        hashed
            == PREMISED
                .iter()
                .map(|(id, ..)| Vec::from(format!("{id}  -\n")))
                .collect::<Vec<_>>(),
        "the name of the file of a claim with premises is the SHA-256 of the bytes that the \
         file's digits state: {hashed:?}"
    );
}

#[test]
fn one_key_signs_the_same_action_twice_under_the_same_id() {
    let dir = scratch("praxis-vectors-one-signature");
    let (first, second) = (dir.join("first"), dir.join("second"));
    let made = [
        praxis(&dir, &["init", "--store", "first"], b""),
        praxis(&dir, &["init", "--store", "second"], b""),
        praxis(&first, &["key", "me"], b""),
        praxis(&first, &["key", "judge"], b""),
    ];
    std::fs::create_dir_all(second.join(".praxis/keys")).unwrap();
    let copied = ["me", "judge"].map(|name| {
        std::fs::copy(
            first.join(".praxis/keys").join(name),
            second.join(".praxis/keys").join(name),
        )
        .unwrap()
    });
    let signed = [&first, &second].map(|store| {
        [
            praxis(store, &["claim", "--key", "me"], &vector(NODES)),
            praxis(store, &["sign", "--key", "judge", "px-1", "1"], b""),
        ]
    });
    match &signed {
        [[wrote, judged], [again, rejudged]] => assert!(
            (wrote.0, judged.0) == (Some(0), Some(0)) && wrote == again && judged == rejudged,
            "the key judge signs exit 1 on one claim, from one action, in two stores, and \
             praxis sign prints one action id: {made:?} {copied:?} {signed:?}"
        ),
    }
}

#[test]
fn an_action_is_the_bytes_of_its_five_fields_and_its_id_is_their_hash() {
    let dir = scratch("praxis-vectors-actions");
    let first_claim = NODES;
    let ran = [
        praxis(&dir, &["init", "--store", "."], b""),
        praxis(&dir, &["key", "me"], b""),
        praxis(&dir, &["key", "judge"], b""),
        praxis(&dir, &["claim", "--key", "me"], &vector(first_claim)),
        praxis(&dir, &["sign", "--key", "judge", "px-1", "1"], b""),
    ];
    let key = |name: &str| -> Vec<u8> {
        std::fs::read(dir.join(".praxis/keys").join(name))
            .unwrap()
            .into_iter()
            .skip(32)
            .collect()
    };
    let unhex = |digits: &str| -> Vec<u8> {
        digits
            .chars()
            .map(|digit| digit.to_digit(16).unwrap())
            .collect::<Vec<u32>>()
            .chunks(2)
            .map(|pair| u8::try_from(pair.iter().fold(0, |byte, digit| byte * 16 + digit)).unwrap())
            .collect()
    };
    let hashed = |bytes: &[u8]| -> Vec<u8> {
        std::fs::write(dir.join("entry"), bytes).unwrap();
        Command::new("shasum")
            .args(["-a", "256", "entry"])
            .current_dir(&dir)
            .output()
            .unwrap()
            .stdout
            .into_iter()
            .take(64)
            .collect()
    };
    let db = rusqlite::Connection::open(dir.join(".praxis").join("praxis.db")).unwrap();
    let actions: Vec<(String, Vec<u8>)> = db
        .prepare("SELECT id, entry FROM action ORDER BY seq")
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get_unwrap::<usize, String>(0),
                row.get_unwrap::<usize, Vec<u8>>(1),
            ))
        })
        .unwrap()
        .map(|action| action.unwrap())
        .collect();
    let fields = |entry: &[u8], from: usize, count: usize| -> Vec<u8> {
        entry.iter().skip(from).take(count).copied().collect()
    };
    match actions.as_slice() {
        [(first, wrote), (second, judged)] => assert!(
            wrote.len() == 7921
                && fields(wrote, 0, 32) == key("me")
                && fields(wrote, 32, 32) == unhex(first_claim)
                && fields(wrote, 64, 1) == [0x00]
                && [first.clone()].contains(&String::from_utf8(hashed(wrote)).unwrap())
                && judged.len() == 7953
                && fields(judged, 0, 32) == key("judge")
                && fields(judged, 32, 32) == unhex(first_claim)
                && fields(judged, 64, 1) == [0x01]
                && fields(judged, 65, 32) == unhex(first)
                && [second.clone()].contains(&String::from_utf8(hashed(judged)).unwrap()),
            "writing a claim signs exit 0 on it with no action before it, and the judgement \
             of exit 1 lists that action in its from field; each id is the SHA-256 of the \
             action's bytes: {ran:?}"
        ),
        _ => panic!("the log has the two actions that the two commands signed: {ran:?}"),
    }
}
