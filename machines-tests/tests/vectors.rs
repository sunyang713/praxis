use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const VECTORS: &str = "../core/vectors";
const NODES: &str = "7a75e690fa8f96b13f5c386f526abc1910d4be7edd5d03500ea0823f2d9fd403";
const EACH: &str = "9fbb92fd631770f14f874b424a1b699cb04bba0667f448a21573d41befd5e359";
const SUMMED: &str = "d319a15a6304c0bf4ef574d276362a27f3f0328c8358ba1f03a1acd84a9471be";
const HUNDRED: &str = "16e0bd9b2cd09a48c82fee7ae170f40e759f7d4455823e4326989459974bb63e";
const HUNDRED_FIFTY: &str = "db41c78b9cebfe2685c0a106326be54c91b0733f942b2e7196aac6398518ce00";

enum Claim {
    Statement(&'static str),
    Premises(&'static [&'static str], Option<&'static str>),
}

const CLAIMS: [(&str, Claim); 8] = [
    (NODES, Claim::Statement("The fleet has 100 nodes")),
    (
        EACH,
        Claim::Statement("Each node of the fleet has a capacity of 1,000 requests a second"),
    ),
    (
        SUMMED,
        Claim::Statement("The fleet's capacity is the sum of the capacities of its nodes"),
    ),
    (
        HUNDRED,
        Claim::Statement("The fleet's capacity is 100,000 requests a second"),
    ),
    (
        HUNDRED_FIFTY,
        Claim::Statement("The fleet's capacity is 150,000 requests a second"),
    ),
    (
        "e7be7d780480f2fcc421e8ad711cf1dcf7703d592305461ad59698a4e68b3a04",
        Claim::Premises(&[NODES, EACH, SUMMED], Some(HUNDRED)),
    ),
    (
        "841710450191f87b0268e2560c7cccc6e36dc0abb71283a3a573fd5ced26de18",
        Claim::Premises(&[NODES, EACH, SUMMED], Some(HUNDRED_FIFTY)),
    ),
    (
        "ab08f065f6439233284704ca615b059929589d9f80ac01d6e0c01e4d8d01ea0f",
        Claim::Premises(&[HUNDRED, HUNDRED_FIFTY], None),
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
    CLAIMS.iter().for_each(|(id, claim)| {
        let bytes = vector(id);
        let written = match claim {
            Claim::Statement(text) => {
                assert_eq!(bytes, text.as_bytes(), "{id}");
                praxis(&home, &["claim", "--key", "me"], &bytes)
            }
            Claim::Premises(premises, conclusion) => {
                assert_eq!(
                    praxis(&home, &["claim", "--key", "me"], &bytes),
                    (
                        Some(1),
                        String::new(),
                        "praxis: a statement that is the encoding of a claim with premises is \
                         that claim: write it with its premises\n"
                            .to_owned()
                    ),
                    "the bytes of {id} parse as a claim with premises"
                );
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
            }
        };
        assert_eq!(written, (Some(0), format!("{id}\n"), String::new()), "{id}");
    });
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
    let (first_claim, _) = &CLAIMS[0];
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
