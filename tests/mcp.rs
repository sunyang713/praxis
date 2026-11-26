#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis::mcp::{Session, respond};
use praxis_core::{Place, Store};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const ABBREV: &str = "3f9a2c";

fn store(name: &str) -> (Store, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-mcp-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    (praxis_core::open(Place::At(&dir)).unwrap(), dir)
}

fn session(dir: &Path) -> Session {
    Session::new(
        ABBREV.to_owned(),
        Ok(praxis_core::hash(b"tester")),
        dir.to_owned(),
    )
}

fn at(reply: Option<&Value>, pointer: &str) -> Option<Value> {
    reply.and_then(|reply| reply.pointer(pointer).cloned())
}

fn call(
    store: &mut Store,
    session: Session,
    tool: &str,
    arguments: &Value,
) -> (Session, String, bool) {
    let (session, reply) = respond(
        store,
        session,
        &json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call",
                "params": {"name": tool, "arguments": arguments}})
        .to_string(),
    );
    assert_eq!(at(reply.as_ref(), "/id"), Some(json!(7)));
    (
        session,
        at(reply.as_ref(), "/result/content/0/text")
            .and_then(|text| text.as_str().map(str::to_owned))
            .unwrap(),
        at(reply.as_ref(), "/result/isError")
            .and_then(|failed| failed.as_bool())
            .unwrap(),
    )
}

fn ok(store: &mut Store, session: Session, tool: &str, arguments: &Value) -> (Session, String) {
    let (session, text, failed) = call(store, session, tool, arguments);
    assert_eq!(failed, false, "{tool} {arguments} failed: {text}");
    (session, text)
}

fn body(text: &str) -> Vec<&str> {
    text.lines()
        .skip_while(|line| !line.starts_with("at "))
        .skip(1)
        .collect()
}

#[test]
fn the_protocol_answers_requests_and_not_notifications() {
    let (mut store, dir) = store("protocol");
    let s = session(&dir);
    let send =
        |store: &mut Store, message: &Value| respond(store, s.clone(), &message.to_string()).1;
    let init = send(
        &mut store,
        &json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}),
    );
    assert_eq!(
        (
            at(init.as_ref(), "/id"),
            at(init.as_ref(), "/result/protocolVersion"),
            at(init.as_ref(), "/result/serverInfo/name"),
            at(init.as_ref(), "/result/serverInfo/version"),
        ),
        (
            Some(json!(0)),
            Some(json!("2025-03-26")),
            Some(json!("praxis")),
            Some(json!(ABBREV))
        )
    );
    assert_eq!(
        send(
            &mut store,
            &json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        ),
        None
    );
    assert_eq!(respond(&mut store, s.clone(), "  ").1, None);
    assert_eq!(
        at(
            send(
                &mut store,
                &json!({"jsonrpc": "2.0", "id": "p", "method": "ping"})
            )
            .as_ref(),
            "/result"
        ),
        Some(json!({}))
    );
    assert_eq!(
        at(
            send(
                &mut store,
                &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})
            )
            .as_ref(),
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
    let codes: Vec<Option<Value>> = [
        json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list"}).to_string(),
        "{".to_owned(),
        "{\"id\": 3}".to_owned(),
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {}}).to_string(),
    ]
    .iter()
    .map(|line| {
        at(
            respond(&mut store, s.clone(), line).1.as_ref(),
            "/error/code",
        )
    })
    .collect();
    assert_eq!(
        codes,
        [
            Some(json!(-32601)),
            Some(json!(-32700)),
            Some(json!(-32600)),
            Some(json!(-32602))
        ]
    );
}

#[test]
fn a_session_declares_claims_executes_assigns_and_revises() {
    let (mut store, dir) = store("session");
    std::fs::write(dir.join("accepts"), "#!/bin/sh\nexit 0\n").unwrap();
    let machine = praxis_core::hash(b"#!/bin/sh\nexit 0\n");
    let (s, empty) = ok(&mut store, session(&dir), "query", &json!({"q": "*"}));
    assert_eq!(
        empty.lines().collect::<Vec<_>>(),
        [
            "at the empty log in no environment (a mutation with `machines` declares one)",
            "no claims"
        ]
    );
    let (s, declared) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"machines": [], "person": true}),
    );
    let first = declared
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("environment "))
        .unwrap()
        .to_owned();
    assert_eq!(s.environment.as_deref(), Some(first.as_str()));
    let (s, a) = ok(&mut store, s, "mutate", &json!({"statement": "a"}));
    assert_eq!(body(&a), ["px-1 [not accepted] a"]);
    let (s, accepted) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"id": "px-1", "exit": 0, "answer": "seen"}),
    );
    assert_eq!(body(&accepted), ["px-1 [accepted] a"]);
    let (s, _) = ok(&mut store, s, "mutate", &json!({"statement": "b"}));
    let (s, k) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"premises": ["px-1"], "conclusion": "px-2"}),
    );
    assert_eq!(body(&k), ["px-3 [not accepted] {px-1} ⇒ px-2"]);
    let (s, assigned) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"id": "px-3", "machine": "accepts"}),
    );
    let assign = assigned
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("event "))
        .unwrap()
        .to_owned();
    let (s, none) = ok(&mut store, s, "query", &json!({"q": "pending"}));
    assert_eq!(
        body(&none),
        ["no claims"],
        "the environment does not hold the machine"
    );
    let (s, revised) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"machines": ["accepts"], "person": true, "of": first}),
    );
    assert_ne!(s.environment.as_deref(), Some(first.as_str()), "{revised}");
    let (s, pending) = ok(&mut store, s, "query", &json!({"q": "pending"}));
    assert_eq!(
        body(&pending),
        ["px-3 [not accepted, pending] {px-1} ⇒ px-2"]
    );
    let (s, shown) = ok(&mut store, s, "query", &json!({"id": "px-3"}));
    assert_eq!(
        (
            shown.lines().find(|line| line.starts_with("pairs: ")),
            shown
                .lines()
                .any(|line| line.ends_with(&format!("assign, machine {}", &machine[..8])))
        ),
        (
            Some(format!("pairs: {} (assign {})", &machine[..8], &assign[..8]).as_str()),
            true
        ),
        "{shown}"
    );
    let (s, rebuilt) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"statement": "a, revised", "of": "px-1"}),
    );
    assert_eq!(
        body(&rebuilt),
        [
            "px-4 [not accepted] a, revised",
            "px-5 [not accepted] {px-4} ⇒ px-2"
        ]
    );
    let (s, _) = ok(&mut store, s, "mutate", &json!({"unassign": [assign]}));
    let (s, after) = ok(&mut store, s, "query", &json!({"q": "pending"}));
    assert_eq!(body(&after), ["no claims"]);
    let (_, fresh) = ok(&mut store, session(&dir), "query", &json!({"q": "*"}));
    assert_eq!(
        fresh.lines().next(),
        after.lines().next(),
        "a new session reads from the store's newest event"
    );
    drop(s);
}

#[test]
fn each_refusal_names_the_fix() {
    let (mut store, dir) = store("refusals");
    let refused = |store: &mut Store, session: Session, tool: &str, arguments: Value| {
        let (_, text, failed) = call(store, session, tool, &arguments);
        assert_eq!(failed, true, "{tool} {arguments}: {text}");
        text
    };
    let write = refused(&mut store, session(&dir), "mutate", json!({}));
    assert!(
        write.starts_with("a mutation is exactly one act"),
        "{write}"
    );
    assert_eq!(
        refused(
            &mut store,
            session(&dir),
            "mutate",
            json!({"statement": "x", "exit": 0})
        ),
        write
    );
    let read = refused(&mut store, session(&dir), "query", json!({}));
    assert!(read.starts_with("a query takes exactly one of"), "{read}");
    assert_eq!(
        refused(&mut store, session(&dir), "query", json!({"q": "(foo *)"})),
        "expected union, intersect, minus, image, or match, found `foo` at 1"
    );
    assert_eq!(
        refused(&mut store, session(&dir), "query", json!({"q": "focus"})),
        "no set is named focus"
    );
    let (s, _) = ok(
        &mut store,
        session(&dir),
        "mutate",
        &json!({"statement": "a"}),
    );
    let keyless = Session {
        person: Err("no SSH public key".to_owned()),
        ..s
    };
    assert_eq!(
        refused(
            &mut store,
            keyless,
            "mutate",
            json!({"id": "px-1", "exit": 0})
        ),
        "no SSH public key"
    );
    assert_eq!(
        refused(
            &mut store,
            session(&dir),
            "mutate",
            json!({"premises": ["px-1"], "conclusion": "px-1", "statement": "x"})
        ),
        "a claim with premises has an empty statement"
    );
    assert_eq!(
        refused(&mut store, session(&dir), "other", json!({})),
        "no tool other: the tools are query and mutate"
    );
}
