use praxis_core::{Claim, Key};
use ssh_key::private::Ed25519Keypair;
use ssh_key::{HashAlg, LineEnding, PrivateKey};
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn the_published_vectors_hold_the_bytes_whose_hashes_are_a_claims_and_an_actions_ids() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("praxis-core-vectors");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let mut store = praxis_core::open(&dir).unwrap();
    let private = PrivateKey::from(Ed25519Keypair::from_seed(&[1; 32]));
    let id = praxis_core::hex(private.public_key().fingerprint(HashAlg::Sha256).as_bytes());
    let key = Key {
        id: &id,
        signature: &|lines| {
            private
                .sign("praxis", HashAlg::Sha512, lines)
                .and_then(|signature| signature.to_pem(LineEnding::LF))
                .map(String::into_bytes)
                .map_err(std::io::Error::other)
        },
    };
    let [nodes, serves, capacity] = [
        "The fleet has 100 nodes",
        "Each node serves at most 1,000 requests a second",
        "The fleet serves at most 100,000 requests a second",
    ]
    .map(|text| {
        praxis_core::claim(
            &mut store,
            &Claim {
                statement: text.as_bytes().to_vec(),
                ..Claim::default()
            },
            &key,
        )
        .unwrap()
    });
    let premised = praxis_core::claim(
        &mut store,
        &Claim {
            statement: Vec::new(),
            premises: BTreeSet::from([nodes.clone(), serves.clone()]),
            conclusion: Some(capacity.clone()),
        },
        &key,
    )
    .unwrap();
    let not = praxis_core::claim(
        &mut store,
        &Claim {
            statement: Vec::new(),
            premises: BTreeSet::from([capacity.clone()]),
            conclusion: None,
        },
        &key,
    )
    .unwrap();
    let written: BTreeSet<String> = praxis_core::reconcile(
        &store,
        &praxis_core::last(&store).unwrap(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::from([id.clone()]),
    )
    .unwrap()
    .actions
    .iter()
    .map(|action| action.id.clone())
    .chain([nodes, serves, capacity, premised, not])
    .collect();
    let vectors = Path::new(env!("CARGO_MANIFEST_DIR")).join("vectors");
    let published: BTreeSet<String> = std::fs::read_dir(&vectors)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "key.pub")
        .collect();
    assert_eq!(
        published, written,
        "each file of core/vectors/ is named by the id of a claim or an action the acts wrote"
    );
    assert!(
        published
            .iter()
            .all(|name| praxis_core::hash(&std::fs::read(vectors.join(name)).unwrap()) == *name),
        "an entry's id is the SHA-256 of the bytes its file holds"
    );
    assert_eq!(
        std::fs::read_to_string(vectors.join("key.pub")).unwrap(),
        format!("{}\n", private.public_key().to_openssh().unwrap()),
        "core/vectors/key.pub is the public key whose signatures the actions carry"
    );
}
