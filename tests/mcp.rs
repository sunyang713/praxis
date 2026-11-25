#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis::mcp::{Session, respond};
use praxis_core::{Detail, Of, Place, Point, Store};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

const ABBREV: &str = "3f9a2c";

fn store(dir: &Path) -> Store {
    dir.exists().then(|| std::fs::remove_dir_all(dir).unwrap());
    praxis_core::open(Place::At(dir)).unwrap()
}

fn send(conn: &mut Store, session: &Session, message: &Value) -> Option<Value> {
    respond(conn, session.clone(), &message.to_string()).1
}

fn at(reply: Option<Value>, pointer: &str) -> Option<Value> {
    reply.and_then(|reply| reply.pointer(pointer).cloned())
}

fn call(conn: &mut Store, session: &Session, tool: &str, arguments: &Value) -> (String, bool) {
    let reply = send(
        conn,
        session,
        &json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call",
                "params": {"name": tool, "arguments": arguments}}),
    );
    assert_eq!(at(reply.clone(), "/id"), Some(json!(7)));
    (
        at(reply.clone(), "/result/content/0/text")
            .and_then(|text| text.as_str().map(str::to_owned))
            .unwrap(),
        at(reply, "/result/isError")
            .and_then(|failed| failed.as_bool())
            .unwrap(),
    )
}

fn ok(conn: &mut Store, session: &Session, tool: &str, arguments: &Value) -> String {
    let (text, failed) = call(conn, session, tool, arguments);
    assert!(!failed, "{tool} {arguments} failed: {text}");
    text
}

#[test]
fn the_protocol_answers_requests_and_not_notifications() {
    let mut conn =
        store(&std::env::temp_dir().join(format!("praxis-mcp-protocol-{}", std::process::id())));
    let c = &mut conn;
    let s = &Session::new(ABBREV.into());
    let (named, init) = respond(
        c,
        Session::new(ABBREV.into()),
        &json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}).to_string(),
    );
    assert_eq!(&named, s);
    assert_eq!(
        at(
            send(
                c,
                s,
                &json!({"jsonrpc": "2.0", "id": 9, "method": "initialize"})
            ),
            "/error/code"
        ),
        Some(json!(-32602))
    );
    assert_eq!(at(init.clone(), "/id"), Some(json!(0)));
    assert_eq!(
        at(init.clone(), "/result/protocolVersion"),
        Some(json!("2025-03-26"))
    );
    assert_eq!(
        at(init.clone(), "/result/serverInfo/name"),
        Some(json!("praxis"))
    );
    assert_eq!(at(init, "/result/serverInfo/version"), Some(json!(ABBREV)));
    assert_eq!(
        send(
            c,
            s,
            &json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        ),
        None
    );
    assert_eq!(respond(c, s.clone(), "  ").1, None);
    assert_eq!(
        at(
            send(
                c,
                s,
                &json!({"jsonrpc": "2.0", "id": "p", "method": "ping"})
            ),
            "/result"
        ),
        Some(json!({}))
    );
    assert_eq!(
        at(
            send(
                c,
                s,
                &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})
            ),
            "/result/tools"
        )
        .and_then(|tools| {
            tools.as_array().map(|tools| {
                tools
                    .iter()
                    .filter_map(|tool| tool.get("name").cloned())
                    .collect::<Vec<_>>()
            })
        }),
        Some(vec![json!("query"), json!("mutate")])
    );
    assert_eq!(
        at(
            send(
                c,
                s,
                &json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list"})
            ),
            "/error/code"
        ),
        Some(json!(-32601))
    );
    assert_eq!(
        at(respond(c, s.clone(), "{").1, "/error/code"),
        Some(json!(-32700))
    );
    assert_eq!(
        at(respond(c, s.clone(), "{\"id\": 3}").1, "/error/code"),
        Some(json!(-32600))
    );
    assert_eq!(
        at(
            send(
                c,
                s,
                &json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {}})
            ),
            "/error/code"
        ),
        Some(json!(-32602))
    );
}

#[test]
fn a_session_claims_executes_and_revises() {
    let mut conn =
        store(&std::env::temp_dir().join(format!("praxis-mcp-session-{}", std::process::id())));
    let c = &mut conn;
    let (session, _) = respond(
        c,
        Session::new(ABBREV.into()),
        &json!({"jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": {"clientInfo": {"name": "a-test-client", "version": "1.0"}}})
        .to_string(),
    );
    let s = &session;

    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"statement": "The fleet has 100 nodes"})
        ),
        "px-1 [not accepted] The fleet has 100 nodes"
    );
    ok(
        c,
        s,
        "mutate",
        &json!({"statement": "Each node serves 1,000"}),
    );
    ok(c, s, "mutate", &json!({"statement": "Capacity is 100,000"}));
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"premises": ["px-2", "px-1"], "conclusion": "px-3"})
        ),
        "px-4 [not accepted] {px-1, px-2} ⇒ px-3"
    );
    assert_eq!(
        ok(c, s, "mutate", &json!({"id": "px-1", "exit": 0})),
        "px-1 [accepted] The fleet has 100 nodes"
    );
    ok(c, s, "mutate", &json!({"id": "px-2", "exit": 0}));
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"id": "px-4", "exit": 0, "answer": "100 × 1,000"})
        ),
        "px-4 [accepted] {px-1, px-2} ⇒ px-3"
    );
    assert_eq!(
        ok(c, s, "query", &json!({"q": "(minus accepted \"px-4\")"})),
        "px-1 [accepted] The fleet has 100 nodes\n\
         px-2 [accepted] Each node serves 1,000\n\
         px-3 [accepted] Capacity is 100,000"
    );
    let machine: String =
        Sha256::digest(b"interface 10\nmcp 3f9a2c\nclient 17\na-test-client 1.0\n")
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
    let last = praxis_core::at(c, Point::Live, &|_| true)
        .unwrap()
        .events
        .into_iter()
        .filter_map(|event| match event.detail {
            Detail::Execute(execution) => Some(execution),
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .next_back()
        .unwrap();
    let mut answer = Vec::new();
    praxis_core::trace(
        c,
        &Of::Execution(last.id.clone()),
        std::time::Duration::from_millis(50),
        &mut answer,
    )
    .unwrap();
    assert_eq!(
        (last.work.machine, answer),
        (machine.clone(), "100 × 1,000".as_bytes().to_vec()),
        "a person's execution keeps its text as its trace and its answer"
    );

    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"statement": "The fleet has 10 nodes", "of": "px-1"})
        ),
        "px-5 [not accepted] The fleet has 10 nodes\n\
         px-6 [not accepted, queued] {px-2, px-5} ⇒ px-3"
    );
    ok(c, s, "mutate", &json!({"id": "px-5", "exit": 0}));
    assert_eq!(
        ok(c, s, "mutate", &json!({"premises": ["px-3"]})),
        "px-7 [not accepted] {px-3}, no conclusion"
    );
    assert_eq!(
        ok(c, s, "mutate", &json!({"id": "px-6", "exit": 1})),
        "px-6 [not accepted, queued] {px-2, px-5} ⇒ px-3"
    );
    assert_eq!(
        ok(c, s, "query", &json!({"q": "*"})),
        "px-2 [accepted] Each node serves 1,000\n\
         px-3 [not accepted] Capacity is 100,000\n\
         px-4 [accepted] {px-1, px-2} ⇒ px-3\n\
         px-5 [accepted] The fleet has 10 nodes\n\
         px-6 [not accepted, queued] {px-2, px-5} ⇒ px-3\n\
         px-7 [not accepted] {px-3}, no conclusion"
    );
    assert_eq!(
        ok(
            c,
            s,
            "query",
            &json!({"q": "(union \"px-1\" (image revision \"px-5\"))"})
        ),
        "no claims"
    );

    let shown: Vec<String> = ok(c, s, "query", &json!({"id": "px-1"}))
        .lines()
        .map(|line| {
            match line
                .strip_prefix('#')
                .map(|rest| rest.splitn(3, ' ').collect::<Vec<_>>())
                .as_deref()
            {
                Some([seq, _, tail]) => format!("#{seq} {tail}"),
                _ if line.starts_with("id: ") => "id:".to_owned(),
                _ => line.to_owned(),
            }
        })
        .collect();
    assert_eq!(
        shown,
        [
            "px-1 [replaced by px-5]".to_owned(),
            "id:".to_owned(),
            "premises: —".to_owned(),
            "conclusion: —".to_owned(),
            "premise of: px-4".to_owned(),
            "concluded by: —".to_owned(),
            "revision of: —".to_owned(),
            "revised by: px-5".to_owned(),
            "statement:".to_owned(),
            "The fleet has 100 nodes".to_owned(),
            "history:".to_owned(),
            "#1 on px-1: claim".to_owned(),
            "#4 on px-4: claim".to_owned(),
            format!(
                "#5 on px-1: execute, machine {}, exit 0",
                machine.chars().take(6).collect::<String>()
            ),
            "#9 on px-5: revise, of px-1".to_owned(),
        ]
    );
}

#[test]
fn each_refusal_names_the_fix() {
    let mut conn =
        store(&std::env::temp_dir().join(format!("praxis-mcp-refusals-{}", std::process::id())));
    let c = &mut conn;
    let s = &Session::new(ABBREV.into());
    ok(c, s, "mutate", &json!({"statement": "root"}));
    let write = "a mutation is exactly one act";
    let read = "a query takes exactly one of `q`";
    [
        ("mutate", json!({}), write),
        ("mutate", json!({"statement": "a", "id": "px-1"}), write),
        ("mutate", json!({"id": "px-1"}), write),
        (
            "mutate",
            json!({"id": "px-1", "exit": 0, "of": "px-1"}),
            write,
        ),
        ("query", json!({}), read),
        ("query", json!({"q": "*", "id": "px-1"}), read),
        (
            "mutate",
            json!({"statement": "a", "premise": ["px-1"]}),
            "unknown field `premise`",
        ),
        (
            "mutate",
            json!({"id": "px-1", "exit": "zero"}),
            "invalid type",
        ),
        (
            "query",
            json!({"q": "(union *"}),
            "expected a set, found the end",
        ),
        ("query", json!({"q": "nope"}), "no set is named nope"),
        ("query", json!({"id": "px-9"}), "no claim px-9"),
        ("mutate", json!({"id": "px-9", "exit": 0}), "no claim px-9"),
        (
            "mutate",
            json!({"premises": ["px-9"], "conclusion": "px-1"}),
            "no claim px-9",
        ),
        (
            "mutate",
            json!({"statement": ""}),
            "a claim with no premises has a statement",
        ),
        (
            "mutate",
            json!({"statement": "words", "premises": ["px-1"]}),
            "a claim with premises has an empty statement",
        ),
        (
            "mutate",
            json!({"conclusion": "px-1"}),
            "a claim with a conclusion has premises",
        ),
        (
            "mutate",
            json!({"statement": "root", "of": "px-1"}),
            "a claim is no revision of itself",
        ),
        (
            "revise",
            json!({}),
            "no tool revise: the tools are query and mutate",
        ),
    ]
    .iter()
    .for_each(|(tool, arguments, says)| {
        let (text, failed) = call(c, s, tool, arguments);
        assert!(failed && text.contains(says), "{tool} {arguments}: {text}");
    });
    assert_eq!(
        ok(c, s, "query", &json!({"q": "*"})),
        "px-1 [not accepted] root"
    );
}
