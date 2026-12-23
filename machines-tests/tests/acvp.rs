use fips205::slh_dsa_sha2_128s::{KG, PrivateKey, PublicKey, SIG_LEN};
use fips205::traits::{KeyGen, SerDes, Signer, Verifier};
use serde_json::{Value, json};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn bytes(case: &Value, field: &str) -> Vec<u8> {
    hex::decode(case[field].as_str().unwrap()).unwrap()
}

fn array<const N: usize>(case: &Value, field: &str) -> [u8; N] {
    bytes(case, field).try_into().unwrap()
}

fn agrees(file: &str, count: usize, made: impl Fn(&Value) -> (Vec<u8>, Vec<u8>)) {
    let stated: Value = serde_json::from_str(file).unwrap();
    let groups = stated["testGroups"].as_array().unwrap();
    let cases: Vec<&Value> = groups
        .iter()
        .flat_map(|group| group["tests"].as_array().unwrap())
        .collect();
    let failed: Vec<String> = cases
        .iter()
        .map(|case| (case["tcId"].as_u64().unwrap(), made(case)))
        .filter(|(_, (crate_made, file_states))| crate_made != file_states)
        .map(|(number, (crate_made, file_states))| {
            format!(
                "case {number}: the crate made {} and the file states {}",
                hex(&crate_made),
                hex(&file_states)
            )
        })
        .collect();
    assert!(
        groups
            .iter()
            .all(|group| group["parameterSet"] == json!("SLH-DSA-SHA2-128s"))
            && cases.len() == count
            && failed.is_empty(),
        "The files acvp-keyGen.json, acvp-sigGen.json and acvp-sigVer.json beside this test are \
         the cases that NIST publishes for its validation programme of FIPS 205. They were \
         copied without change on 23 December 2026 from the master branch of NIST's public \
         repository of that programme's server, out of the three sample files of expected \
         results for key generation, signature generation and signature verification of \
         SLH-DSA. The selection is every case of SLH-DSA-SHA2-128s for key generation (10 \
         cases), the deterministic cases of the external, pure interface for signing (7 cases), \
         and every case of the external, pure interface for verification (14 cases), each under \
         the tcId that it has in the original. This file has {count} cases of SLH-DSA-SHA2-128s \
         and the crate fips205 agrees with each. For verification, each side is two bytes. The \
         first is 01 for an accepted signature and 00 for a rejected signature. The second is \
         01, on the crate's side, where the signature's length is other than {SIG_LEN} bytes, \
         which the crate's interface admits no signature of, so this test counts the signature \
         rejected and calls no code of the crate; on the file's side it is 01 where the case's \
         stated reason is that the signature is too small or too large. A case whose signature \
         has {SIG_LEN} bytes is therefore rejected only by the crate's verification: {} cases, \
         {failed:#?}",
        cases.len()
    );
}

#[test]
fn the_crate_derives_the_stated_key_pair_from_the_seeds_of_each_case() {
    agrees(include_str!("acvp-keyGen.json"), 10, |case| {
        let (public, private) = KG::keygen_with_seeds::<16>(
            &array(case, "skSeed"),
            &array(case, "skPrf"),
            &array(case, "pkSeed"),
        );
        (
            [public.into_bytes().to_vec(), private.into_bytes().to_vec()].concat(),
            [bytes(case, "pk"), bytes(case, "sk")].concat(),
        )
    });
}

#[test]
fn the_crate_signs_deterministically_to_exactly_the_stated_signature_of_each_case() {
    agrees(include_str!("acvp-sigGen.json"), 7, |case| {
        (
            PrivateKey::try_from_bytes(&array(case, "sk"))
                .unwrap()
                .try_sign(&bytes(case, "message"), &bytes(case, "context"), false)
                .unwrap()
                .to_vec(),
            bytes(case, "signature"),
        )
    });
}

#[test]
fn the_crate_accepts_or_rejects_the_stated_signature_as_each_case_states() {
    agrees(include_str!("acvp-sigVer.json"), 14, |case| {
        (
            match <[u8; SIG_LEN]>::try_from(bytes(case, "signature")) {
                Ok(signature) => vec![
                    u8::from(PublicKey::try_from_bytes(&array(case, "pk")).unwrap().verify(
                        &bytes(case, "message"),
                        &signature,
                        &bytes(case, "context"),
                    )),
                    0,
                ],
                Err(_) => vec![0, 1],
            },
            vec![
                u8::from(case["testPassed"].as_bool().unwrap()),
                u8::from(
                    [
                        json!("invalid signature - too small"),
                        json!("invalid signature - too large"),
                    ]
                    .contains(&case["reason"]),
                ),
            ],
        )
    });
}
