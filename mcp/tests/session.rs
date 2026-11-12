//! A session of JSON-RPC lines through `respond`, against a store in memory:
//! the protocol's methods, then the graph built and worked through `mutate`
//! and read back through `query`, then each refusal. Only `initialize`
//! changes the session, so the other lines leave theirs.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::store::{self, Connection};
use praxis_mcp::{Session, respond};
use serde_json::{Value, json};
use std::path::Path;

// The abbrev `main` would read off an executable (PD47).
const ABBREV: &str = "3f9a2c";

fn send(conn: &mut Connection, session: &Session, message: &Value) -> Option<Value> {
    respond(conn, session.clone(), &message.to_string()).1
}

// The value at a JSON pointer into a reply.
fn at(reply: Option<Value>, pointer: &str) -> Option<Value> {
    reply.and_then(|reply| reply.pointer(pointer).cloned())
}

// A tool's reply text and whether it is an error.
fn call(conn: &mut Connection, session: &Session, tool: &str, arguments: &Value) -> (String, bool) {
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

fn ok(conn: &mut Connection, session: &Session, tool: &str, arguments: &Value) -> String {
    let (text, failed) = call(conn, session, tool, arguments);
    assert!(!failed, "{tool} {arguments} failed: {text}");
    text
}

fn refused(conn: &mut Connection, session: &Session, tool: &str, arguments: &Value) -> String {
    let (text, failed) = call(conn, session, tool, arguments);
    assert!(failed, "{tool} {arguments} was not refused: {text}");
    text
}

#[test]
fn the_protocol_answers_requests_and_not_notifications() {
    let mut conn = store::open(Path::new(":memory:")).unwrap();
    let c = &mut conn;
    let s = &Session::new(ABBREV.into());
    // An `initialize` that names no client leaves the server alone in the
    // session; one with no params at all is refused.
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
fn a_session_builds_and_works_the_graph() {
    let mut conn = store::open(Path::new(":memory:")).unwrap();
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
        ok(c, s, "mutate", &json!({"request": "ship praxis"})),
        "px-1 [open] ship praxis"
    );
    // Nesting makes parts; a key names a new claim to its sibling's edge.
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"id": "px-1", "parts": [
                {"request": "design the store", "key": "design"},
                {"request": "build the server", "depends_on": ["design"],
                 "parts": [{"request": "answer tools/list"}]},
            ]})
        ),
        "px-1 [open] ship praxis\n\
         px-2 [open] design the store — part of px-1\n\
         px-3 [open] build the server — part of px-1; depends on px-2\n\
         px-4 [open] answer tools/list — part of px-3"
    );
    // An edge between two claims that exist.
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"id": "px-4", "depends_on": ["px-2"]})
        ),
        "px-4 [open] answer tools/list — part of px-3; depends on px-2"
    );
    assert_eq!(
        ok(
            c,
            s,
            "query",
            &json!({"q": "(image (converse part) \"px-1\")"})
        ),
        "px-2 [open] design the store — part of px-1\n\
         px-3 [open] build the server — part of px-1; depends on px-2"
    );
    assert_eq!(
        ok(c, s, "query", &json!({"q": "(match \"TOOLS/LIST\")"})),
        "px-4 [open] answer tools/list — part of px-3; depends on px-2"
    );
    assert_eq!(ok(c, s, "query", &json!({"q": "true"})), "no claims");

    // A request on an id is a revise.
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"id": "px-2", "request": "design the tables"})
        ),
        "px-2 [open] design the tables — part of px-1"
    );
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"id": "px-2", "proof": "claim, proof, part"})
        ),
        "px-2 [proved] design the tables — part of px-1"
    );
    // The proof's work names the server and its client (PD44).
    assert_eq!(
        c.query_row(
            "SELECT m.content, a.content FROM work w
             JOIN blobs m ON m.hash = w.machine JOIN blobs a ON a.hash = w.answer",
            [],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
        )
        .unwrap(),
        (
            store::interface(
                "praxis-mcp 3f9a2c",
                Some("a-test-client 1.0")
            ),
            b"claim, proof, part".to_vec()
        )
    );
    assert_eq!(
        ok(c, s, "mutate", &json!({"id": "px-2", "action": "accept"})),
        "px-2 [true] design the tables — part of px-1"
    );
    assert!(
        refused(c, s, "mutate", &json!({"id": "px-3", "action": "accept"}))
            .contains("unresolved parts block accept")
    );
    // A reject drops the proof (PD52): px-2 is open again, and a new prove
    // goes stale at the next revise.
    assert_eq!(
        ok(c, s, "mutate", &json!({"id": "px-2", "action": "reject"})),
        "px-2 [open] design the tables — part of px-1"
    );
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"id": "px-2", "proof": "claim, proof, part"})
        ),
        "px-2 [proved] design the tables — part of px-1"
    );
    assert_eq!(
        ok(
            c,
            s,
            "mutate",
            &json!({"id": "px-2", "request": "design the schema"})
        ),
        "px-2 [proved, stale] design the schema — part of px-1"
    );

    // One claim in full; times and the CAS hash vary, so they are cut.
    let shown: Vec<String> = ok(c, s, "query", &json!({"id": "px-2"}))
        .lines()
        .map(|line| {
            match line
                .strip_prefix('#')
                .map(|rest| rest.splitn(3, ' ').collect::<Vec<_>>())
                .as_deref()
            {
                Some([seq, _, tail]) if tail.starts_with("on px-2: prove ") => {
                    format!("#{seq} on px-2: prove")
                }
                Some([seq, _, tail]) => format!("#{seq} {tail}"),
                _ if line.starts_with("created: ") => "created:".to_owned(),
                _ => line.to_owned(),
            }
        })
        .collect();
    assert_eq!(
        shown,
        [
            "px-2 [proved, stale]",
            "created:",
            "part of: px-1",
            "parts: —",
            "depends on: —",
            "depended on by: px-3, px-4",
            "supersedes: —",
            "superseded by: —",
            "request:",
            "design the schema",
            "history:",
            "#2 on px-1: compose; new px-2, px-3, px-4; part px-2→px-1, px-3→px-1, px-4→px-3; dep px-3→px-2; supersede —",
            "#3 on px-4: compose; new —; part —; dep px-4→px-2; supersede —",
            "#4 on px-2: revise to design the tables",
            "#5 on px-2: prove",
            "#6 on px-2: accept",
            "#7 on px-2: reject",
            "#8 on px-2: prove",
            "#9 on px-2: revise to design the schema",
            "proof:",
            "claim, proof, part",
        ]
    );
}

#[test]
fn each_refusal_names_the_fix() {
    let mut conn = store::open(Path::new(":memory:")).unwrap();
    let c = &mut conn;
    let s = &Session::new(ABBREV.into());
    ok(c, s, "mutate", &json!({"request": "root"}));
    let write = "a mutation is exactly one event";
    let read = "a query takes exactly one of `q`";
    [
        ("mutate", json!({}), write),
        (
            "mutate",
            json!({"request": "a", "parts": [{"request": "b"}]}),
            write,
        ),
        (
            "mutate",
            json!({"id": "px-1", "request": "a", "proof": "b"}),
            write,
        ),
        (
            "mutate",
            json!({"id": "px-1", "proof": "b", "depends_on": ["px-1"]}),
            write,
        ),
        ("query", json!({}), read),
        ("query", json!({"q": "*", "id": "px-1"}), read),
        (
            "mutate",
            json!({"id": "px-1", "parts": [
                {"request": "a", "key": "k"}, {"request": "b", "key": "k"}]}),
            "the key k names two new claims",
        ),
        (
            "mutate",
            json!({"id": "px-1", "parts": [{"request": "a", "depends": ["px-1"]}]}),
            "unknown field `depends`",
        ),
        (
            "mutate",
            json!({"id": "px-1", "action": "approve"}),
            "unknown variant `approve`",
        ),
        (
            "query",
            json!({"q": "(union *"}),
            "expected a set, found the end",
        ),
        ("query", json!({"q": "nope"}), "no set is named nope"),
        ("query", json!({"id": "px-9"}), "no claim px-9"),
        (
            "mutate",
            json!({"id": "px-9", "action": "accept"}),
            "no claim px-9",
        ),
        (
            "mutate",
            json!({"id": "px-1", "parts": [{"request": "a", "depends_on": ["dsign"]}]}),
            "no claim dsign",
        ),
        (
            "mutate",
            json!({"id": "px-1", "parts": [{"request": "a", "key": "a"}], "depends_on": ["a"]}),
            "compose would close a cycle",
        ),
        (
            "revise",
            json!({}),
            "no tool revise: the tools are query and mutate",
        ),
    ]
    .iter()
    .for_each(|(tool, arguments, says)| {
        let text = refused(c, s, tool, arguments);
        assert!(text.contains(says), "{tool} {arguments}: {text}");
    });
    // Nothing a refusal sent was written.
    assert_eq!(ok(c, s, "query", &json!({"q": "*"})), "px-1 [open] root");
}
