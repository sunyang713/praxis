use ssh_key::HashAlg;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const VECTORS: &str = "../core/vectors";
const KEY: &str = "077a5d46eba4b45740f733f18844dd8ff77a21389b28c2b7dd41c0662fc0ee5a";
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

const ACTIONS: [&str; 10] = [
    "e445bbdf57aece3216c24aaf06f93355fc145d15be8bbbf83be884f6bfc25c06",
    "db2fc00b37bbc640e1f3d8bbcefe06cba50c455306aef0badbfa67185c8d286c",
    "b58fedf604ff31a026e13c29f36a72b95a3a40ad5badf4ed9fc9882213b7e38c",
    "438aae205d2a7cf6c2e54cb35fd38b4a68f1743519048078a9696391fed10492",
    "e7738ea7fb4d2eeecbcc109391081fc63a8634adf6c855a56cfa33f7da35c237",
    "ef0254a1439364eaadf8fae09c11cbedc13535e808f177420b4932d5b9704565",
    "f95f283fdaf17951701c22e457d52140a3cd925ab2dbf07649ee0261c0ff9307",
    "71dcd8d13e06baebdfd15d12f936ec24cfaa123470c078d07ac415fa111edd85",
    "96fbe175c88f265ebe837b66e53357f1bee0a84b95811d3a57fbac4dfad2af5f",
    "191cfc8cda6f22887873872067d802d909bf8554fbc22c1645078dc27f2120ea",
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
        .env("HOME", home)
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
fn each_vector_is_named_by_the_sha256_of_its_bytes_and_listed_in_the_readme() {
    let readme = std::fs::read_to_string(Path::new(VECTORS).join("README.md")).unwrap();
    let named: BTreeSet<String> = std::fs::read_dir(VECTORS)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !["README.md", "key.pub"].contains(&name.as_str()))
        .collect();
    assert_eq!(
        named,
        CLAIMS
            .iter()
            .map(|(id, _)| *id)
            .chain(ACTIONS)
            .map(str::to_owned)
            .collect::<BTreeSet<String>>(),
        "the files of {VECTORS} are the claims and the actions that this test names"
    );
    named.iter().for_each(|name| {
        assert_eq!(
            &HashAlg::Sha256
                .digest(&vector(name))
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
            name
        );
        assert!(readme.contains(&format!("`{name}`")), "README.md lists {name}");
    });
}

#[test]
fn praxis_claim_writes_each_claim_of_the_vectors_under_its_files_name() {
    let home = scratch("praxis-vectors-claims");
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    CLAIMS.iter().for_each(|(id, claim)| {
        let bytes = vector(id);
        let written = match claim {
            Claim::Statement(text) => {
                assert_eq!(bytes, text.as_bytes(), "{id}");
                praxis(&home, &["claim", "--store", "."], &bytes)
            }
            Claim::Premises(premises, conclusion) => {
                assert_eq!(
                    praxis(&home, &["claim", "--store", "."], &bytes),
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
                    &["claim", "--store", "."]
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
fn each_action_of_the_vectors_carries_a_signature_by_key_pub_that_the_readmes_script_verifies() {
    let dir = scratch("praxis-vectors-signatures");
    let vectors = std::fs::canonicalize(VECTORS).unwrap();
    let view = dir.join("view");
    std::fs::write(&view, "").unwrap();
    assert_eq!(
        praxis(
            &dir,
            &[
                "trust",
                "--view",
                view.to_str().unwrap(),
                vectors.join("key.pub").to_str().unwrap()
            ],
            b""
        ),
        (Some(0), format!("key {KEY}\n"), String::new()),
        "praxis reads the id of key.pub"
    );
    let readme = std::fs::read_to_string(vectors.join("README.md")).unwrap();
    let script = readme
        .split_once("```sh\n")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    ACTIONS.iter().for_each(|id| {
        assert!(
            String::from_utf8(vector(id))
                .unwrap()
                .contains(&format!("\nkey {KEY}\nsignature ")),
            "{id} is signed by key.pub"
        );
        let Output {
            status,
            stdout,
            stderr,
        } = Command::new("sh")
            .args(["-c", script, "sh"])
            .arg(vectors.join(id))
            .current_dir(&dir)
            .output()
            .unwrap();
        let said = String::from_utf8(stdout).unwrap();
        assert!(
            status.success() && said.starts_with("Good \"praxis\" signature for vectors"),
            "{id}: {status}: {said}{}",
            String::from_utf8_lossy(&stderr)
        );
    });
}

#[test]
fn a_store_that_holds_the_vectors_reads_each_claim_and_action_under_its_files_name() {
    let dir = scratch("praxis-vectors-store");
    let (code, _, err) = praxis(&dir, &["init", "--store", "."], b"");
    assert_eq!((code, err.as_str()), (Some(0), ""));
    let db = rusqlite::Connection::open(dir.join(".praxis").join("praxis.db")).unwrap();
    CLAIMS.iter().for_each(|(id, _)| {
        assert_eq!(
            db.execute(
                "INSERT INTO claim (id, entry) VALUES (?1, ?2)",
                rusqlite::params![*id, vector(id)],
            )
            .unwrap(),
            1
        );
    });
    ACTIONS.iter().for_each(|id| {
        assert_eq!(
            db.execute(
                "INSERT INTO action (id, entry) VALUES (?1, ?2)",
                rusqlite::params![*id, String::from_utf8(vector(id)).unwrap()],
            )
            .unwrap(),
            1
        );
    });
    let view = dir.join("view");
    std::fs::write(
        &view,
        format!("machine e0263707c14e9a0af0e2f8b3467588cf6aab1ec9c0d42235ca1187afb9fd6b37\nkey {KEY}\n"),
    )
    .unwrap();
    let view = view.to_str().unwrap();
    assert_eq!(
        praxis(&dir, &["query", "--store", ".", "--view", view, "*"], b""),
        (
            Some(0),
            "px-1 [not accepted] The fleet has 100 nodes\n\
             px-2 [not accepted] Each node of the fleet has a capacity of 1,000 requests a second\n\
             px-3 [not accepted] The fleet's capacity is the sum of the capacities of its nodes\n\
             px-4 [not accepted] The fleet's capacity is 100,000 requests a second\n\
             px-5 [not accepted] The fleet's capacity is 150,000 requests a second\n\
             px-6 [accepted] {px-1, px-2, px-3} ⇒ px-4\n\
             px-7 [not accepted] {px-1, px-2, px-3} ⇒ px-5\n\
             px-8 [not accepted] {px-4, px-5}, no conclusion\n"
                .to_owned(),
            String::new()
        ),
        "the store reads each record under its id, and the sign of exit 0 on px-6 is an accept"
    );
    assert_eq!(
        praxis(
            &dir,
            &[
                "query",
                "--store",
                ".",
                "--view",
                view,
                "(image (converse reject) (image reject *))"
            ],
            b""
        ),
        (
            Some(0),
            "px-7 [not accepted] {px-1, px-2, px-3} ⇒ px-5\n".to_owned(),
            String::new()
        ),
        "the sign of exit 1 on px-7 is a reject"
    );
}
