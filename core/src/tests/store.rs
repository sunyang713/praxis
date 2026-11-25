#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{gives, now, person, stated, store};
use crate::cas::Hash;
use crate::context::{Context, encode};
use crate::{Detail, Interface, Place, Work};
use std::path::Path;

#[test]
fn a_persons_execution_records_the_interface_the_context_and_the_text() {
    let mut store = store("persons-execution", std::process::id());
    let nodes = crate::claim(&mut store, &stated("The fleet has 100 nodes")).unwrap();
    let rate = crate::claim(&mut store, &stated("Each node serves 1,000")).unwrap();
    let capacity = crate::claim(&mut store, &stated("Capacity is 100,000")).unwrap();
    let product = crate::claim(&mut store, &gives(&[&nodes, &rate], Some(&capacity))).unwrap();
    let mcp = Interface {
        client: Some("claude-code 2.1.37".to_owned()),
        ..person("mcp")
    };
    let first = crate::execute(&mut store, &nodes, &person("tui"), 0, b"counted").unwrap();
    let second = crate::execute(&mut store, "px-4", &mcp, 3, b"wrong").unwrap();
    let context = encode(&Context {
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
    let read: Vec<(String, String, Work, i32)> = now(&store)
        .events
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
                    machine: Hash::of(b"interface 10\ntui 3f9a2c\n").to_string(),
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
                    machine: Hash::of(b"interface 10\nmcp 3f9a2c\nclient 18\nclaude-code 2.1.37\n")
                        .to_string(),
                    context: Hash::of(&context).to_string(),
                    trace: Hash::of(b"wrong").to_string(),
                    answer: Hash::of(b"wrong").to_string(),
                },
                3
            ),
        ]
    );
    assert_eq!(
        store
            .conn
            .query_row(
                "SELECT content FROM blobs WHERE hash = ?1",
                [Hash::of(&context).to_string()],
                |r| r.get::<_, Vec<u8>>(0)
            )
            .unwrap(),
        context,
        "the premises' statements, in the order of their ids"
    );
}

#[test]
fn a_store_is_found_from_where_a_command_starts_upward() {
    let root = std::env::temp_dir().join(format!("praxis-found-{}", std::process::id()));
    root.exists()
        .then(|| std::fs::remove_dir_all(&root).unwrap());
    let deep = root.join("workspace/project/src");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(root.join("workspace/project/.praxis")).unwrap();
    let home = root.join("home");
    let found = |start: &Path| {
        crate::open(Place::Nearest { start, home: &home })
            .unwrap()
            .dir
    };
    assert_eq!(found(&deep), home.join(".praxis"));
    crate::open(Place::At(&root.join("workspace"))).unwrap();
    assert_eq!(found(&deep), root.join("workspace/.praxis"));
    crate::open(Place::At(&root.join("workspace/project"))).unwrap();
    assert_eq!(found(&deep), root.join("workspace/project/.praxis"));
    assert_eq!(
        found(&root.join("workspace")),
        root.join("workspace/.praxis")
    );
}
