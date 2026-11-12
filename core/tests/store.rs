//! A person's prove (PD32) records a work like a machine's (PD44): the
//! interface as its machine, the claim's context as it reads, the text as
//! trace and answer, and when it began.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::Hash;
use praxis_core::context::{self, Context, Dependency, Name};
use praxis_core::store::{self, Compose, Ref, Work};
use rusqlite::Connection;
use std::collections::BTreeMap;

#[test]
fn a_persons_prove_records_the_interface_the_context_and_the_text() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
    let root = store::claim(&mut conn, "ship X").unwrap();
    // build depends on design, proved, and on docs, open.
    let [design, _, build]: [String; 3] = store::compose(
        &mut conn,
        &root,
        &Compose {
            claims: vec!["design X".into(), "document X".into(), "build X".into()],
            deps: vec![(Ref::New(2), Ref::New(0)), (Ref::New(2), Ref::New(1))],
            ..Compose::default()
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    let tui = store::interface("praxis-tui 3f9a2c", None);
    assert_eq!(tui, b"interface 17\npraxis-tui 3f9a2c\n");
    store::prove(&mut conn, &design, &tui, b"the design", 1_700_000_000.0).unwrap();
    let mcp = store::interface("praxis-mcp 3f9a2c", Some("claude-code 2.1.37"));
    assert_eq!(
        mcp,
        b"interface 17\npraxis-mcp 3f9a2c\nclient 18\nclaude-code 2.1.37\n"
    );
    store::prove(&mut conn, &build, &mcp, b"built", 1_700_000_001.5).unwrap();
    // The context holds design, which has a proof, and not docs.
    let context = context::encode(&Context {
        request: b"build X".to_vec(),
        dependencies: BTreeMap::from([(
            design.parse::<Name>().unwrap(),
            Dependency {
                request: b"design X".to_vec(),
                proof: b"the design".to_vec(),
            },
        )]),
    });
    let built = Work {
        machine: Hash::of(&mcp).to_string(),
        context: Hash::of(&context).to_string(),
        trace: Hash::of(b"built").to_string(),
        answer: Hash::of(b"built").to_string(),
    };
    assert_eq!(
        store::snapshot(&conn).unwrap().proof.get(&build),
        Some(&built)
    );
    let rows: Vec<(String, String, String, i64, String)> = conn
        .prepare("SELECT claim, machine, \"end\", code, started FROM work ORDER BY id")
        .unwrap()
        .query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        rows,
        [
            (
                design,
                Hash::of(&tui).to_string(),
                "answered".into(),
                0,
                "2023-11-14T22:13:20.000Z".into()
            ),
            (
                build,
                built.machine,
                "answered".into(),
                0,
                "2023-11-14T22:13:21.500Z".into()
            ),
        ]
    );
    assert_eq!(
        praxis_cas::get(&conn, &Hash::of(&context)).unwrap(),
        context
    );
}

// The empty input's SHA-256 is e3b0c442…: its abbrev is its first six digits.
#[test]
fn an_abbrev_is_the_first_six_hex_digits_of_the_sha256() {
    assert_eq!(store::abbrev(b""), "e3b0c4");
}

// The nearest `.praxis/` holding a store, from the start upward; a
// `.praxis/` without one is passed over; none at all is HOME's (PD53).
#[test]
fn a_store_is_found_from_where_a_binary_starts_upward() {
    let root = std::env::temp_dir().join(format!("praxis-find-{}", std::process::id()));
    let deep = root.join("workspace/project/src");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(root.join("workspace/project/.praxis")).unwrap();
    let home = root.join("home");
    assert_eq!(store::find(&deep, &home), home.join(".praxis"));
    std::fs::create_dir_all(root.join("workspace/.praxis")).unwrap();
    std::fs::write(root.join("workspace/.praxis/praxis.db"), b"").unwrap();
    assert_eq!(store::find(&deep, &home), root.join("workspace/.praxis"));
    std::fs::write(root.join("workspace/project/.praxis/praxis.db"), b"").unwrap();
    assert_eq!(
        store::find(&deep, &home),
        root.join("workspace/project/.praxis")
    );
    assert_eq!(
        store::find(&root.join("workspace"), &home),
        root.join("workspace/.praxis")
    );
}
