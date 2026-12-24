use fips205::slh_dsa_sha2_128s::{KG, PrivateKey};
use fips205::traits::{KeyGen, SerDes, Signer};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

fn hashed(bytes: &[u8]) -> Vec<u8> {
    Sha256::digest(bytes).to_vec()
}

#[test]
fn log_prints_each_claim_and_each_action_in_order_shortened_or_whole() {
    let praxis = std::fs::canonicalize("../target/release/praxis").unwrap();
    let run = |dir: &Path, args: &[&str]| {
        let ran = Command::new(&praxis)
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        (
            ran.status.code().unwrap(),
            String::from_utf8(ran.stdout).unwrap(),
            String::from_utf8(ran.stderr).unwrap(),
        )
    };
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-log");
    let (home, empty) = (dir.join("store"), dir.join("empty"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    [&home, &empty]
        .iter()
        .for_each(|made| std::fs::create_dir_all(made).unwrap());
    let made = [run(&home, &["init"]), run(&empty, &["init"])];
    let [me, other, twin] = [
        ([9_u8; 16], [9_u8; 16]),
        ([1_u8; 16], [4_u8; 16]),
        ([2_u8; 16], [4_u8; 16]),
    ]
    .map(|(secret, public)| {
        let (key, private) = KG::keygen_with_seeds::<16>(&secret, &[3; 16], &public);
        (key.into_bytes(), private.into_bytes())
    });
    let keys = home.join(".praxis").join("keys");
    std::fs::create_dir_all(&keys).unwrap();
    [("me", &me), ("other", &other), ("twin", &twin)]
        .iter()
        .for_each(|(name, pair)| std::fs::write(keys.join(name), pair.1).unwrap());
    let wrote = [
        run(&home, &["claim", "--key", "me", "It rains"]),
        run(
            &home,
            &["claim", "--key", "me", "The street is wet\nafter the rain"],
        ),
        run(
            &home,
            &[
                "claim",
                "--key",
                "me",
                "--premise",
                "px-2",
                "--conclusion",
                "px-1",
            ],
        ),
        run(
            &home,
            &["claim", "--key", "me", "--premise", "px-2", "--premise", "px-1"],
        ),
        run(&home, &["sign", "--key", "other", "px-1", "0"]),
        run(&home, &["sign", "--key", "twin", "px-2", "1"]),
    ];
    let (rain, wet) = (
        hashed(b"It rains"),
        hashed(b"The street is wet\nafter the rain"),
    );
    let implies = hashed(
        &[
            [0x00_u8].as_slice(),
            rain.as_slice(),
            [0x01_u8].as_slice(),
            wet.as_slice(),
        ]
        .concat(),
    );
    let not = hashed(
        &BTreeSet::from([rain.clone(), wet.clone()])
            .iter()
            .flat_map(|premise| [vec![0x01_u8], premise.clone()].concat())
            .collect::<Vec<u8>>(),
    );
    let actions: Vec<String> = [
        (&me, &rain, 0_u8),
        (&me, &wet, 0),
        (&me, &implies, 0),
        (&me, &not, 0),
        (&other, &rain, 0),
        (&twin, &wet, 1),
    ]
    .iter()
    .fold(Vec::new(), |ids: Vec<Vec<u8>>, (pair, claim, exit)| {
        let stated = [
            pair.0.as_slice(),
            claim.as_slice(),
            [*exit].as_slice(),
            ids.iter()
                .rev()
                .take(1)
                .flatten()
                .copied()
                .collect::<Vec<u8>>()
                .as_slice(),
        ]
        .concat();
        let signature = PrivateKey::try_from_bytes(&pair.1)
            .unwrap()
            .try_sign(&stated, &[], false)
            .unwrap();
        [ids, vec![hashed(&[stated, signature.to_vec()].concat())]].concat()
    })
    .iter()
    .map(hex::encode)
    .collect();
    let [a1, a2, a3, a4, a5, a6] = <[String; 6]>::try_from(actions).unwrap();
    let [r, w, i, n] = [&rain, &wet, &implies, &not].map(hex::encode);
    let [k, o, t] = [me.0, other.0, twin.0].map(hex::encode);
    let whole = format!(
        "claims\n{r} It rains\n{w} The street is wet …\n{i} {{{w}}} ⇒ {r}\n{n} {{{r}, {w}}}, no \
         conclusion\nlog\n{a1} {k} 0 {r}\n{a2} {k} 0 {w} {a1}\n{a3} {k} 0 {i} {a2}\n{a4} {k} 0 \
         {n} {a3}\n{a5} {o} 0 {r} {a4}\n{a6} {t} 1 {w} {a5}\n"
    );
    let short = format!(
        "claims\npx-1 It rains\npx-2 The street is wet …\npx-3 {{px-2}} ⇒ px-1\npx-4 {{px-1, \
         px-2}}, no conclusion\nlog\n{a1:.8} {k:.8} 0 px-1\n{a2:.8} {k:.8} 0 px-2 \
         {a1:.8}\n{a3:.8} {k:.8} 0 px-3 {a2:.8}\n{a4:.8} {k:.8} 0 px-4 {a3:.8}\n{a5:.8} {o:.33} \
         0 px-1 {a4:.8}\n{a6:.8} {t:.33} 1 px-2 {a5:.8}\n"
    );
    let usage = run(&home, &["help"]).1;
    assert_eq!(
        made.map(|(code, _, err)| (code, err)),
        [(0, String::new()), (0, String::new())],
        "praxis init makes each store"
    );
    assert_eq!(
        wrote,
        [&r, &w, &i, &n, &a5, &a6].map(|id| (0, format!("{id}\n"), String::new())),
        "each claim's id is the hash of its encoding, and each sign's id is the hash of what \
         it states and its signature"
    );
    assert_eq!(
        [
            run(&home, &["log", "--full"]),
            run(&home, &["log", "--store", ".", "--full"]),
            run(&home, &["log", "--full", "--store", "."]),
        ],
        [(); 3].map(|()| (0, whole.clone(), String::new())),
        "praxis log --full prints each claim by its id and its statement, and each action as \
         its id, its key, its exit, its claim's id, and the ids of its from, all whole, with no \
         signature, and prints the same bytes at each run"
    );
    assert_eq!(
        [
            run(&home, &["log"]),
            run(&home, &["log", "--store", "."]),
            run(&home, &["log"]),
        ],
        [(); 3].map(|()| (0, short.clone(), String::new())),
        "praxis log prints each id and key as its first eight digits, the two keys made from \
         one public seed, which share 32 digits, as their first 33, and each claim by its \
         number, and prints the same bytes at each run"
    );
    assert_eq!(
        run(&home, &["query", "*"]),
        (
            0,
            "px-1 [not accepted] It rains\npx-2 [not accepted] The street is wet …\npx-3 [not \
             accepted] {px-2} ⇒ px-1\npx-4 [not accepted] {px-1, px-2}, no conclusion\n"
                .to_owned(),
            String::new()
        ),
        "praxis query prints each claim's number and statement as praxis log does, with the \
         claim's state between them"
    );
    assert_eq!(
        [run(&empty, &["log"]), run(&empty, &["log", "--full"])],
        [(); 2].map(|()| (0, "claims\nlog\n".to_owned(), String::new())),
        "praxis log prints an empty store as its two headings"
    );
    assert_eq!(
        [
            run(&home, &["log", "--help"]),
            run(&home, &["log", "--view", "default"]),
            run(&home, &["log", "px-1"]),
            run(&home, &["log", "--key", "me"]),
            run(&home, &["log", "--store", "absent"]),
        ],
        [
            (0, usage.clone(), String::new()),
            (1, String::new(), format!("praxis: {usage}")),
            (1, String::new(), format!("praxis: {usage}")),
            (
                1,
                String::new(),
                "praxis: praxis log signs no action and takes no --key. Run praxis log without \
                 --key: praxis claim and praxis sign take --key NAME\n"
                    .to_owned()
            ),
            (
                1,
                String::new(),
                format!(
                    "praxis: no store in {0}. Make a store there with `praxis init --store {0}`\n",
                    home.join("absent").display()
                )
            ),
        ],
        "praxis log takes --store and --full alone: it prints the usage for --help, refuses a \
         view, an argument, and a key, and names praxis init where it finds no store"
    );
}
