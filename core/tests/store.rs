#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_cas::Hash;
use praxis_core::context::{self, Context};
use praxis_core::store::{self, Detail, Parts, Work};
use rusqlite::Connection;

fn stated(statement: &str) -> Parts {
    Parts {
        statement: statement.as_bytes().to_vec(),
        ..Parts::default()
    }
}

#[test]
fn a_persons_execution_records_the_interface_the_context_and_the_text() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    praxis_cas::init(&conn).unwrap();
    let nodes = store::claim(&mut conn, &stated("The fleet has 100 nodes")).unwrap();
    let rate = store::claim(&mut conn, &stated("Each node serves 1,000")).unwrap();
    let capacity = store::claim(&mut conn, &stated("Capacity is 100,000")).unwrap();
    let product = store::claim(
        &mut conn,
        &Parts {
            statement: Vec::new(),
            premises: [nodes.clone(), rate.clone()].into_iter().collect(),
            conclusion: Some(capacity),
        },
    )
    .unwrap();
    let tui = store::interface("praxis-tui 3f9a2c", None);
    assert_eq!(tui, b"interface 17\npraxis-tui 3f9a2c\n");
    let mcp = store::interface("praxis-mcp 3f9a2c", Some("claude-code 2.1.37"));
    assert_eq!(
        mcp,
        b"interface 17\npraxis-mcp 3f9a2c\nclient 18\nclaude-code 2.1.37\n"
    );
    let first = store::execute(&mut conn, &nodes, &tui, 0, b"counted").unwrap();
    let second = store::execute(&mut conn, &product, &mcp, 3, b"wrong").unwrap();
    let context = context::encode(&Context {
        statement: Vec::new(),
        premises: [
            (&nodes, "The fleet has 100 nodes"),
            (&rate, "Each node serves 1,000"),
        ]
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>()
        .into_values()
        .map(|statement| statement.as_bytes().to_vec())
        .collect(),
        conclusion: Some(b"Capacity is 100,000".to_vec()),
    });
    let read: Vec<(String, String, Work, i32)> = store::log(&conn)
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.detail {
            Detail::Execute(execution) => {
                Some((event.claim, execution.id, execution.work, execution.code))
            }
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .collect();
    assert_eq!(
        read,
        [
            (
                nodes,
                first,
                Work {
                    machine: Hash::of(&tui).to_string(),
                    context: Hash::of(b"statement 23\nThe fleet has 100 nodes\n").to_string(),
                    trace: Hash::of(b"counted").to_string(),
                    answer: Hash::of(b"counted").to_string(),
                },
                0
            ),
            (
                product,
                second,
                Work {
                    machine: Hash::of(&mcp).to_string(),
                    context: Hash::of(&context).to_string(),
                    trace: Hash::of(b"wrong").to_string(),
                    answer: Hash::of(b"wrong").to_string(),
                },
                3
            ),
        ]
    );
    assert_eq!(
        praxis_cas::get(&conn, &Hash::of(&context)).unwrap(),
        context,
        "the premises' statements, in the order of their ids"
    );
}

#[test]
fn an_abbrev_is_the_first_six_hex_digits_of_the_sha256() {
    assert_eq!(store::abbrev(b""), "e3b0c4");
}

#[test]
fn a_store_is_found_from_where_a_binary_starts_upward() {
    let root = std::env::temp_dir().join(format!("praxis-find-{}", std::process::id()));
    let deep = root.join("workspace/project/src");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(root.join("workspace/project/.praxis")).unwrap();
    let home = root.join("home");
    assert_eq!(store::find(&deep, &home), home);
    std::fs::create_dir_all(root.join("workspace/.praxis")).unwrap();
    std::fs::write(root.join("workspace/.praxis/praxis.db"), b"").unwrap();
    assert_eq!(store::find(&deep, &home), root.join("workspace"));
    std::fs::write(root.join("workspace/project/.praxis/praxis.db"), b"").unwrap();
    assert_eq!(store::find(&deep, &home), root.join("workspace/project"));
    assert_eq!(
        store::find(&root.join("workspace"), &home),
        root.join("workspace")
    );
}
