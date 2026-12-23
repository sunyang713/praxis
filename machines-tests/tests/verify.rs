use fips205::slh_dsa_sha2_128s::PrivateKey;
use fips205::traits::{SerDes, Signer};
use rusqlite::{Connection, ToSql};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const PRAXIS: &str = "../target/release/praxis";
const ONE: &[u8] = b"2 + 2 = 4";
const TWO: &[u8] = b"4 is even";
const ABSENT: [u8; 32] = [0xab; 32];

type Ran = (i32, Vec<u8>, Vec<u8>);

struct Store<'a> {
    run: &'a dyn Fn(&str, &[&str]) -> Ran,
    dir: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hashed(bytes: &[u8]) -> Vec<u8> {
    Sha256::digest(bytes).to_vec()
}

fn id(bytes: &[u8]) -> String {
    hex(&hashed(bytes))
}

fn praxis(store: &Store<'_>, verb: &[&str], rest: &[&str]) -> Ran {
    let named: [&str; 2] = ["--store", &store.dir];
    let parts: [&[&str]; 3] = [verb, &named, rest];
    (store.run)(PRAXIS, &parts.concat())
}

fn store<'a>(run: &'a dyn Fn(&str, &[&str]) -> Ran, name: &str) -> Store<'a> {
    let store = Store {
        run,
        dir: format!("../target/tmp/{name}"),
    };
    let made = [
        run("rm", &["-rf", &store.dir]),
        run("mkdir", &["-p", &store.dir]),
        praxis(&store, &["init"], &[]),
        run(
            "sh",
            &[
                "-c",
                &format!(
                    "cd {} && ../../release/praxis key me && ../../release/praxis key judge",
                    store.dir
                ),
            ],
        ),
        praxis(&store, &["claim"], &["--key", "me", "2 + 2 = 4"]),
        praxis(&store, &["claim"], &["--key", "me", "4 is even"]),
        praxis(
            &store,
            &["claim"],
            &["--key", "me", "--premise", "px-1", "--conclusion", "px-2"],
        ),
        praxis(&store, &["sign"], &["--key", "judge", "px-1", "1"]),
    ];
    assert!(
        made.iter().all(|(code, _, _)| *code == 0),
        "two statements, the claim that the first implies the second, and a judgement of the \
         first make a store of three claims and four actions: {made:?}"
    );
    store
}

fn opened(store: &Store<'_>) -> Connection {
    Connection::open(Path::new(&store.dir).join(".praxis/praxis.db")).unwrap()
}

fn logged(store: &Store<'_>) -> Vec<Vec<u8>> {
    opened(store)
        .prepare("SELECT entry FROM action ORDER BY seq")
        .unwrap()
        .query_map([], |row| Ok(row.get_unwrap::<usize, Vec<u8>>(0)))
        .unwrap()
        .map(|entry| entry.unwrap())
        .collect()
}

fn latest(store: &Store<'_>) -> Vec<u8> {
    hashed(&logged(store).into_iter().next_back().unwrap())
}

fn private(store: &Store<'_>, name: &str) -> Vec<u8> {
    (store.run)("cat", &[&format!("{}/.praxis/keys/{name}", store.dir)]).1
}

fn key(store: &Store<'_>, name: &str) -> String {
    hex(&private(store, name).into_iter().skip(32).collect::<Vec<u8>>())
}

fn signed(store: &Store<'_>, name: &str, claim: &[u8], exit: u8, from: &[Vec<u8>]) -> Vec<u8> {
    let private = private(store, name);
    let stated = [
        private.iter().skip(32).copied().collect(),
        claim.to_vec(),
        vec![exit],
        from.concat(),
    ]
    .concat();
    let signature = PrivateKey::try_from_bytes(&<[u8; 64]>::try_from(private.as_slice()).unwrap())
        .unwrap()
        .try_sign(&stated, &[], false)
        .unwrap();
    [stated, signature.to_vec()].concat()
}

fn changed(store: &Store<'_>, sql: &str, values: &[&dyn ToSql]) {
    let rows = opened(store).execute(sql, values).unwrap();
    assert!(rows == 1, "{sql} changes one row of the store's file");
}

fn appended(store: &Store<'_>, entry: &[u8]) {
    changed(
        store,
        "INSERT INTO action (id, entry) VALUES (?1, ?2)",
        &[&id(entry), &entry],
    );
}

fn replaced(store: &Store<'_>, entry: &[u8]) {
    changed(
        store,
        "UPDATE action SET id = ?1, entry = ?2 WHERE seq = 4",
        &[&id(entry), &entry],
    );
}

fn given(store: &Store<'_>, entry: &[u8]) {
    changed(
        store,
        "INSERT INTO claim (id, entry) VALUES (?1, ?2)",
        &[&id(entry), &entry],
    );
}

fn premised(store: &Store<'_>, premise: &[u8]) -> String {
    let not = [&[0x01][..], premise].concat();
    appended(
        store,
        &signed(store, "me", &hashed(&not), 0x00, &[latest(store)]),
    );
    given(store, &not);
    id(&not)
}

fn breaks(store: &Store<'_>, named: &str, rule: &str) {
    let (code, out, err) = praxis(store, &["verify"], &[]);
    let said = String::from_utf8(err).unwrap();
    assert!(
        code == 1
            && out.is_empty()
            && [format!("praxis: {named} breaks a rule: {rule}\n")].contains(&said),
        "praxis verify exits 1 and names {named} and the rule that it breaks: {code} {out:?} \
         {said}"
    );
}

#[test]
fn verify_counts_the_claims_and_the_actions_of_a_sound_store_and_takes_no_key() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-sound");
    let sound = praxis(&store, &["verify"], &[]);
    let keyed = praxis(&store, &["verify"], &["--key", "me"]);
    let elsewhere = run(
        PRAXIS,
        &["verify", "--store", "../target/tmp/praxis-verify-no-store"],
    );
    assert!(
        sound
            == (
                0,
                b"checked 3 claims and 4 actions: each claim's id, and each action's id, \
                  signature, and from\n"
                    .to_vec(),
                Vec::new()
            )
            && keyed.0 == 1
            && keyed.1.is_empty()
            && keyed
                .2
                .starts_with(b"praxis: praxis verify signs no action and takes no --key")
            && elsewhere.0 == 1
            && elsewhere.1.is_empty()
            && elsewhere.2.starts_with(b"praxis: no store in ")
            && logged(&store).len() == 4,
        "praxis verify prints one line that counts what it checked in a sound store and \
         exits 0, refuses a key, refuses a directory with no store, and signs nothing: \
         {sound:?} {keyed:?} {elsewhere:?}"
    );
}

#[test]
fn verify_names_a_claim_whose_id_is_not_the_hash_of_its_bytes() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-claim-id");
    changed(
        &store,
        "UPDATE claim SET entry = ?1 WHERE number = 1",
        &[&b"2 + 2 = 5".to_vec()],
    );
    breaks(
        &store,
        &format!("the claim {}", id(ONE)),
        &format!(
            "an id is the SHA-256 of the encoding under it, and this encoding's is {}",
            id(b"2 + 2 = 5")
        ),
    );
}

#[test]
fn verify_names_an_action_whose_id_is_not_the_hash_of_its_bytes() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-action-id");
    let first = logged(&store).into_iter().next().unwrap();
    changed(
        &store,
        "UPDATE action SET id = ?1 WHERE seq = 1",
        &[&hex(&ABSENT)],
    );
    breaks(
        &store,
        &format!("the action {}", hex(&ABSENT)),
        &format!(
            "an id is the SHA-256 of the encoding under it, and this encoding's is {}",
            id(&first)
        ),
    );
}

#[test]
fn verify_names_an_action_whose_signature_does_not_verify_under_its_key() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-signature");
    let last = logged(&store).into_iter().next_back().unwrap();
    let altered: Vec<u8> = last
        .iter()
        .enumerate()
        .map(|(at, byte)| {
            if at + 1 == last.len() {
                byte ^ 0xff
            } else {
                *byte
            }
        })
        .collect();
    replaced(&store, &altered);
    breaks(
        &store,
        &format!("the action {}", id(&altered)),
        &format!(
            "the signature is not valid under the key {}: sign the action's bytes before the \
             signature with the private key of that key",
            key(&store, "judge")
        ),
    );
}

#[test]
fn verify_names_an_action_whose_from_lists_an_action_that_the_log_lacks() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-from");
    let forged = signed(&store, "judge", &hashed(ONE), 0x01, &[ABSENT.to_vec()]);
    replaced(&store, &forged);
    breaks(
        &store,
        &format!("the action {}", id(&forged)),
        &format!(
            "the from lists the action {}, which is not in the log: an action lists actions \
             that the log already has",
            hex(&ABSENT)
        ),
    );
}

#[test]
fn verify_names_an_action_whose_from_is_not_in_ascending_order() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-from-order");
    let descending: Vec<Vec<u8>> = logged(&store)
        .iter()
        .map(|entry| hashed(entry))
        .collect::<BTreeSet<Vec<u8>>>()
        .into_iter()
        .rev()
        .collect();
    let forged = signed(&store, "judge", &hashed(TWO), 0x01, &descending);
    appended(&store, &forged);
    breaks(
        &store,
        &format!("the action {}", id(&forged)),
        "a from that does not list its ids in ascending order: each id of a from is greater \
         than the id before it",
    );
}

#[test]
fn verify_names_an_action_of_a_length_that_no_action_has() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-length");
    let short: Vec<u8> = logged(&store)
        .into_iter()
        .next_back()
        .unwrap()
        .into_iter()
        .skip(1)
        .collect();
    replaced(&store, &short);
    breaks(
        &store,
        &format!("the action {}", id(&short)),
        "an action of 7952 bytes: an action has 7,921 bytes and 32 more for each action that \
         its from lists",
    );
}

#[test]
fn verify_names_an_action_whose_exit_is_not_0_1_or_77() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-exit");
    let forged = signed(&store, "judge", &hashed(TWO), 0x02, &[latest(&store)]);
    appended(&store, &forged);
    breaks(
        &store,
        &format!("the action {}", id(&forged)),
        "the exit byte 0x02: a sign names exit 0, 1, or 77 with the byte 0x00, 0x01, or 0x4d",
    );
}

#[test]
fn verify_accepts_two_signs_of_one_key_on_one_claim_and_a_write_of_a_second_is_refused() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-signed-twice");
    appended(
        &store,
        &signed(&store, "judge", &hashed(ONE), 0x01, &[latest(&store)]),
    );
    let alike = praxis(&store, &["verify"], &[]);
    appended(
        &store,
        &signed(&store, "judge", &hashed(ONE), 0x00, &[latest(&store)]),
    );
    let unlike = praxis(&store, &["verify"], &[]);
    let again = praxis(&store, &["sign"], &["--key", "judge", "px-1", "77"]);
    assert!(
        alike
            == (
                0,
                b"checked 3 claims and 5 actions: each claim's id, and each action's id, \
                  signature, and from\n"
                    .to_vec(),
                Vec::new()
            )
            && unlike
                == (
                    0,
                    b"checked 3 claims and 6 actions: each claim's id, and each action's id, \
                      signature, and from\n"
                        .to_vec(),
                    Vec::new()
                )
            && again.0 == 1
            && again.1.is_empty()
            && again.2.starts_with(&Vec::from(format!(
                "praxis: the key {} has already signed an exit on the claim {}",
                key(&store, "judge"),
                id(ONE)
            )))
            && logged(&store).len() == 6,
        "praxis verify exits 0 on a store whose file contains a second valid sign of one key \
         on one claim, of the same exit and then of another exit, and praxis sign refuses to \
         write a further sign of that key on that claim and adds no action: {alike:?} \
         {unlike:?} {again:?}"
    );
}

#[test]
fn verify_names_an_action_that_names_a_claim_that_the_store_lacks() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-claim-absent");
    changed(&store, "DELETE FROM claim WHERE number = 2", &[]);
    breaks(
        &store,
        &format!(
            "the action {}",
            id(&logged(&store).into_iter().nth(1).unwrap())
        ),
        &format!(
            "the sign names the claim {}, which is not in the store and which the write does \
             not give",
            id(TWO)
        ),
    );
}

#[test]
fn verify_names_a_claim_whose_premise_has_premises() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-premise-with-premises");
    let third = hashed(&[&[0x00][..], &hashed(TWO), &[0x01], &hashed(ONE)].concat());
    let not = premised(&store, &third);
    breaks(
        &store,
        &format!("the claim {not}"),
        &format!(
            "{} is a claim with premises: each premise and each conclusion is a statement",
            hex(&third)
        ),
    );
}

#[test]
fn verify_names_a_claim_whose_premise_the_store_lacks() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-premise-absent");
    breaks(
        &store,
        &format!("the claim {}", premised(&store, &ABSENT)),
        &format!(
            "{} is not in the store: each premise and each conclusion is a statement in the \
             store",
            hex(&ABSENT)
        ),
    );
}

#[test]
fn verify_names_a_statement_that_is_empty() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-empty-statement");
    appended(
        &store,
        &signed(&store, "me", &hashed(b""), 0x00, &[latest(&store)]),
    );
    given(&store, b"");
    breaks(
        &store,
        &format!("the claim {}", id(b"")),
        "empty statement: a claim with no premises has a statement",
    );
}

#[test]
fn verify_names_a_claim_that_no_action_names() {
    let run = |program: &str, args: &[&str]| {
        let ran = Command::new(program).args(args).output().unwrap();
        (ran.status.code().unwrap(), ran.stdout, ran.stderr)
    };
    let store = store(&run, "praxis-verify-claim-unnamed");
    given(&store, b"no action names this statement");
    breaks(
        &store,
        &format!("the claim {}", id(b"no action names this statement")),
        "every claim of a store is named by an action, and no action names this claim",
    );
}
