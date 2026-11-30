use praxis::mcp::{Session, respond};
use praxis_core::{Place, Store};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

const ABBREV: &str = "3f9a2c";

fn store(name: &str) -> (Store, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-mcp-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(dir.join("home/.ssh")).unwrap();
    let keyed = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "tester", "-f"])
        .arg(dir.join("home/.ssh/id_ed25519"))
        .status()
        .unwrap();
    assert_eq!(keyed.code(), Some(0));
    (praxis_core::open(Place::At(&dir)).unwrap(), dir)
}

fn session(dir: &Path) -> Session {
    Session {
        tag: praxis::TAG.to_owned(),
        person: praxis::person(&dir.join("home")),
        home: dir.join("home"),
        start: dir.to_owned(),
        abbrev: ABBREV.to_owned(),
        clock: || UNIX_EPOCH,
    }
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
    assert!(!failed, "{tool} {arguments} failed: {text}");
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
fn a_session_claims_judges_assigns_holds_and_revises() {
    let (mut store, dir) = store("session");
    std::fs::write(dir.join("accepts"), "#!/bin/sh\nexit 0\n").unwrap();
    let machine = praxis_core::hash(b"#!/bin/sh\nexit 0\n");
    let me = praxis::person(&dir.join("home")).unwrap().id;
    let (s, empty) = ok(&mut store, session(&dir), "query", &json!({"q": "*"}));
    assert_eq!(
        empty.lines().collect::<Vec<_>>(),
        ["at the empty log in the tag default, 1 machines", "nothing"]
    );
    let (s, a) = ok(&mut store, s, "mutate", &json!({"statement": "a"}));
    assert_eq!(body(&a), ["px-1 [not accepted] a"]);
    let (s, accepted) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"id": "px-1", "word": "yes"}),
    );
    assert_eq!(body(&accepted), ["px-1 [accepted] a"]);
    let (s, by) = ok(&mut store, s, "query", &json!({"q": "(image accept *)"}));
    assert_eq!(body(&by), [format!("machine {me}")]);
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
        .and_then(|line| line.strip_prefix("action "))
        .unwrap()
        .to_owned();
    let (s, none) = ok(&mut store, s, "query", &json!({"q": "unexecuted"}));
    assert_eq!(
        body(&none),
        ["nothing"],
        "the tag does not hold the machine"
    );
    let (s, held) = ok(&mut store, s, "mutate", &json!({"hold": ["accepts"]}));
    assert_eq!(
        held.lines().next(),
        Some("the tag default holds 2 machines")
    );
    let (s, unexecuted) = ok(&mut store, s, "query", &json!({"q": "unexecuted"}));
    assert_eq!(
        body(&unexecuted),
        ["px-3 [not accepted, unexecuted] {px-1} ⇒ px-2"]
    );
    let (s, shown) = ok(&mut store, s, "query", &json!({"id": "px-3"}));
    assert_eq!(
        (
            shown.lines().find(|line| line.starts_with("assigned to: ")),
            shown.lines().any(|line| line.starts_with(&format!(
                "{} assign, machine {}, by {}",
                &assign[..8],
                &machine[..8],
                &me[..8]
            )))
        ),
        (
            Some(format!("assigned to: {}", &machine[..8]).as_str()),
            true
        ),
        "{shown}"
    );
    let (s, rebuilt) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"statement": "a, revised", "supersedes": ["px-1"]}),
    );
    assert_eq!(
        body(&rebuilt),
        [
            "px-4 [not accepted, unexecuted] a, revised",
            "px-5 [not accepted, unexecuted] {px-4} ⇒ px-2"
        ],
        "the revision is owed the word of the person who accepted the claim it supersedes, \
         and the claim built again has the assignment of the claim it was built from"
    );
    let (s, _) = ok(&mut store, s, "mutate", &json!({"withdraw": [assign]}));
    let (s, after) = ok(&mut store, s, "query", &json!({"q": "unexecuted"}));
    assert_eq!(body(&after), ["px-4 [not accepted, unexecuted] a, revised"]);
    let (s, emptied) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"unhold": [me, "accepts"], "tag": "nobody"}),
    );
    assert_eq!(
        emptied.lines().next(),
        Some("the tag nobody holds 0 machines")
    );
    let (s, unread) = ok(&mut store, s, "query", &json!({"q": "accepted"}));
    assert_eq!(
        (s.tag.as_str(), body(&unread)),
        ("nobody", vec!["nothing"]),
        "a reconciliation in no machines reads no claim as accepted"
    );
    let (_, fresh) = ok(
        &mut store,
        session(&dir),
        "query",
        &json!({"q": "accepted"}),
    );
    assert_eq!(body(&fresh), ["px-1 [accepted] a"]);
}

#[test]
fn each_refusal_names_the_fix() {
    let (mut store, dir) = store("refusals");
    let refused = |store: &mut Store, session: Session, tool: &str, arguments: Value| {
        let (_, text, failed) = call(store, session, tool, &arguments);
        assert!(failed, "{tool} {arguments}: {text}");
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
            json!({"statement": "x", "word": "yes"})
        ),
        write
    );
    let read = refused(&mut store, session(&dir), "query", json!({}));
    assert!(read.starts_with("a query takes exactly one of"), "{read}");
    assert_eq!(
        refused(&mut store, session(&dir), "query", json!({"q": "(foo *)"})),
        "expected union, intersect, minus, image, accepted, or match, found `foo` at 1"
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
    assert_eq!(
        refused(
            &mut store,
            s.clone(),
            "mutate",
            json!({"id": "px-1", "word": "maybe"})
        ),
        "`word` is yes or no"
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
            json!({"id": "px-1", "word": "yes"})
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
