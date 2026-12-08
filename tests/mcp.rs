use praxis::mcp::{Session, respond};
use praxis_core::Store;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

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
    (praxis_core::open(&dir).unwrap(), dir)
}

fn session(dir: &Path) -> Session {
    Session {
        tag: praxis::TAG.to_owned(),
        person: praxis::person(&dir.join("home")),
        home: dir.join("home"),
        start: dir.to_owned(),
        abbrev: ABBREV.to_owned(),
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
        at(init.as_ref(), "/result/instructions")
            .as_ref()
            .and_then(Value::as_str)
            .and_then(|text| text.split("\n\n").next()),
        Some(
            "Praxis is the language of knowledge and work. Its graph is made of claims, and a \
             claim is a proposition and a task at once: a claim that no machine has accepted is \
             work to do. A machine judges a claim and gives a verdict, a key signs the verdict \
             into a log, and every reading is a function of the log and of the machines and the \
             keys a reader trusts."
        ),
        "the server tells a model's session what Praxis is, in a first paragraph that stands alone"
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
fn a_session_claims_assigns_trusts_works_and_revises() {
    let (mut store, dir) = store("session");
    std::fs::write(dir.join("accepts"), "#!/bin/sh\nexit 0\n").unwrap();
    let machine = praxis_core::hash(b"#!/bin/sh\nexit 0\n");
    let me = praxis::person(&dir.join("home")).unwrap();
    let (s, empty) = ok(&mut store, session(&dir), "query", &json!({"q": "*"}));
    assert_eq!(
        empty.lines().collect::<Vec<_>>(),
        [
            format!(
                "at the empty log in the tag default, 1 machine and 1 key; your machine is {}",
                me.id
            )
            .as_str(),
            "nothing"
        ]
    );
    let (s, a) = ok(&mut store, s, "mutate", &json!({"statement": "a"}));
    assert_eq!(body(&a), ["px-1 [not accepted] a"]);
    let (s, assigned) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"id": "px-1", "machine": "accepts"}),
    );
    let assign = assigned
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("action "))
        .unwrap()
        .to_owned();
    let (s, none) = ok(&mut store, s, "query", &json!({"q": "unsigned"}));
    assert_eq!(
        body(&none),
        ["nothing"],
        "the tag does not trust the machine"
    );
    let (s, idle) = ok(&mut store, s, "mutate", &json!({"work": "*"}));
    assert_eq!(
        idle.lines().next(),
        Some("nothing to work"),
        "a worker runs no machine it does not trust"
    );
    let (s, trusted) = ok(&mut store, s, "mutate", &json!({"trust": ["accepts"]}));
    assert_eq!(
        trusted.lines().next(),
        Some("the tag default trusts 2 machines and 1 key")
    );
    let (s, unsigned) = ok(&mut store, s, "query", &json!({"q": "unsigned"}));
    assert_eq!(body(&unsigned), ["px-1 [not accepted, unsigned] a"]);
    let (s, shown) = ok(&mut store, s, "query", &json!({"id": "px-1"}));
    assert_eq!(
        (
            shown.lines().find(|line| line.starts_with("assigned to: ")),
            shown.lines().any(|line| line.starts_with(&format!(
                "{} assign, machine {}, signed by the key {}",
                &assign[..8],
                &machine[..8],
                &me.key[..8]
            )))
        ),
        (
            Some(format!("assigned to: {}", &machine[..8]).as_str()),
            true
        ),
        "{shown}"
    );
    let (s, worked) = ok(&mut store, s, "mutate", &json!({"work": "*"}));
    assert_eq!(
        worked.lines().next(),
        Some(format!("px-1 {}: accepted", &machine[..8]).as_str())
    );
    let (s, accepted) = ok(&mut store, s, "query", &json!({"q": "accepted"}));
    assert_eq!(body(&accepted), ["px-1 [accepted] a"]);
    let (s, by) = ok(&mut store, s, "query", &json!({"q": "(image accept *)"}));
    assert_eq!(body(&by), [format!("machine {machine}")]);
    let (s, signed) = ok(&mut store, s, "query", &json!({"id": "px-1"}));
    assert!(
        signed.lines().any(|line| line.ends_with(&format!(
            "sign, accept by the machine {}, signed by the key {}",
            &machine[..8],
            &me.key[..8]
        ))),
        "{signed}"
    );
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
    let second = assigned
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("action "))
        .unwrap()
        .to_owned();
    let (s, rebuilt) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"statement": "a, revised", "supersedes": ["px-1"]}),
    );
    assert_eq!(
        body(&rebuilt),
        [
            "px-4 [not accepted, unsigned] a, revised",
            "px-5 [not accepted, unsigned] {px-4} ⇒ px-2"
        ],
        "the revision is owed the verdict of the machine that judged the claim it supersedes, \
         and the claim built again has the assignment of the claim it was built from"
    );
    let (s, _) = ok(&mut store, s, "mutate", &json!({"withdraw": [second]}));
    let (s, after) = ok(&mut store, s, "query", &json!({"q": "unsigned"}));
    assert_eq!(body(&after), ["px-4 [not accepted, unsigned] a, revised"]);
    let (s, emptied) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"distrust": [me.id, format!("key:{}", me.key), "accepts"], "tag": "nobody"}),
    );
    assert_eq!(
        emptied.lines().next(),
        Some("the tag nobody trusts 0 machines and 0 keys")
    );
    let (s, unread) = ok(&mut store, s, "query", &json!({"q": "accepted"}));
    assert_eq!(
        (s.tag.as_str(), body(&unread)),
        ("nobody", vec!["nothing"]),
        "a reconciliation that trusts no machine and no key reads no claim as accepted"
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
fn a_session_assigns_the_persons_machine_by_the_hash_each_reply_names() {
    let (mut store, dir) = store("person");
    let (s, a) = ok(
        &mut store,
        session(&dir),
        "mutate",
        &json!({"statement": "a"}),
    );
    let mine = a
        .lines()
        .find_map(|line| line.split_once("; your machine is "))
        .map(|(_, hash)| hash.to_owned())
        .unwrap();
    let (s, _) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"id": "px-1", "machine": mine}),
    );
    let (s, assigned) = ok(
        &mut store,
        s,
        "query",
        &json!({"q": format!("(image (converse assignment) \"{mine}\")")}),
    );
    assert_eq!(body(&assigned), ["px-1 [not accepted, unsigned] a"]);
    let (_, worked) = ok(&mut store, s, "mutate", &json!({"work": "*"}));
    assert_eq!(
        worked.lines().next(),
        Some(format!("px-1 {}: no verdict, exit 2", &mine[..8]).as_str()),
        "the store holds the machine's bytes, so a worker runs it, and with no terminal it asks no one"
    );
}

#[test]
fn a_machines_revision_through_a_session_moves_the_tag_that_trusts_the_earlier_machine() {
    let (mut store, dir) = store("tag-moves");
    let earlier = "#!/bin/sh\nexit 0\n";
    let later = "#!/bin/sh\n\nexit 0\n";
    std::fs::write(dir.join("judge"), earlier).unwrap();
    let s = [
        json!({"statement": "a"}),
        json!({"id": "px-1", "machine": "judge"}),
        json!({"trust": ["judge"]}),
        json!({"work": "*"}),
    ]
    .iter()
    .fold(session(&dir), |s, arguments| {
        ok(&mut store, s, "mutate", arguments).0
    });
    std::fs::write(dir.join("judge"), later).unwrap();
    let (s, revised) = ok(
        &mut store,
        s,
        "mutate",
        &json!({"machine": "judge", "supersedes": [praxis_core::hash(earlier.as_bytes())]}),
    );
    assert_eq!(
        revised.lines().take(2).collect::<Vec<_>>(),
        [
            format!("machine {}", praxis_core::hash(later.as_bytes())).as_str(),
            "the tag default trusts it"
        ]
    );
    let (_, owed) = ok(&mut store, s, "query", &json!({"q": "unsigned"}));
    assert_eq!(body(&owed), ["px-1 [accepted, unsigned] a"]);
}

#[test]
fn a_mutation_names_the_key_that_signs_its_one_act() {
    let (mut store, dir) = store("key");
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "what-if", "-f"])
        .arg(dir.join("supposing"))
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    let signers = [
        praxis::holder(&dir.join("supposing")).unwrap().key,
        praxis::person(&dir.join("home")).unwrap().key,
    ];
    let (s, _) = ok(
        &mut store,
        session(&dir),
        "mutate",
        &json!({"statement": "a", "key": "supposing"}),
    );
    let (s, _) = ok(&mut store, s, "mutate", &json!({"statement": "b"}));
    let (s, first) = ok(&mut store, s, "query", &json!({"id": "px-1"}));
    let (_, second) = ok(&mut store, s, "query", &json!({"id": "px-2"}));
    assert_eq!(
        [first, second]
            .iter()
            .zip(&signers)
            .map(|(shown, key)| shown
                .lines()
                .any(|line| line.ends_with(&format!("claim, signed by the key {}", &key[..8]))))
            .collect::<Vec<_>>(),
        [true, true],
        "the first act is signed by the key its call names, and the next by the session's own"
    );
}

#[test]
fn a_claim_shows_its_provenance_and_what_it_is_not_accepted_without() {
    let (mut store, dir) = store("provenance");
    std::fs::write(dir.join("accepts"), "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::write(dir.join("rejects"), "#!/bin/sh\nexit 1\n").unwrap();
    let accepts = praxis_core::hash(b"#!/bin/sh\nexit 0\n");
    let rejects = praxis_core::hash(b"#!/bin/sh\nexit 1\n");
    let me = praxis::person(&dir.join("home")).unwrap();
    let s = [
        json!({"statement": "a"}),
        json!({"statement": "b"}),
        json!({"premises": ["px-1"], "conclusion": "px-2"}),
        json!({"id": "px-1", "machine": "accepts"}),
        json!({"id": "px-1", "machine": "rejects"}),
        json!({"id": "px-3", "machine": "accepts"}),
        json!({"trust": ["accepts", "rejects"]}),
        json!({"work": "*"}),
    ]
    .iter()
    .fold(session(&dir), |s, arguments| {
        ok(&mut store, s, "mutate", arguments).0
    });
    let (s, all) = ok(&mut store, s, "query", &json!({"q": "*"}));
    assert_eq!(
        body(&all),
        [
            "px-1 [accepted, contested] a",
            "px-2 [accepted, not accepted without the contested px-1] b",
            "px-3 [accepted] {px-1} ⇒ px-2",
        ],
        "b follows only through a, which is contested; the claim with premises has its own accept"
    );
    let (_, shown) = ok(&mut store, s, "query", &json!({"id": "px-2"}));
    let line = |label: &str| {
        shown
            .lines()
            .find_map(|line| line.strip_prefix(label))
            .unwrap_or_else(|| panic!("no {label}: {shown}"))
            .to_owned()
    };
    let by = |machine: &str| {
        format!(
            "by the machine {} under the key {}",
            &machine[..8],
            &me.key[..8]
        )
    };
    assert_eq!(
        line("accepted by: ")
            .split("; ")
            .map(str::to_owned)
            .collect::<std::collections::BTreeSet<_>>(),
        [
            format!("px-1 {}", by(&accepts)),
            format!("px-3 {}", by(&accepts))
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(line("longest chain of premises: "), "1");
    assert_eq!(
        line("contested in its provenance: ")
            .strip_prefix("px-1 (")
            .and_then(|verdicts| verdicts.strip_suffix(')'))
            .map(|verdicts| verdicts
                .split(", ")
                .map(str::to_owned)
                .collect::<std::collections::BTreeSet<_>>()),
        Some(
            [
                format!("accept {}", by(&accepts)),
                format!("reject {}", by(&rejects))
            ]
            .into_iter()
            .collect()
        ),
        "each contested claim is shown with the machine and the key of each of its verdicts"
    );
    assert_eq!(
        line("machines in its provenance: "),
        format!(
            "{}, 2 accepts, 0 rejects, and 1 verdict on contested claims",
            &accepts[..8]
        ),
        "a machine's counts are shown beside the claim, and no machine is ranked"
    );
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
            json!({"statement": "x", "work": "*"})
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
        refused(&mut store, s.clone(), "mutate", json!({"work": "(foo *)"})),
        "expected union, intersect, minus, image, accepted, or match, found `foo` at 1"
    );
    let absent = "0".repeat(64);
    assert_eq!(
        refused(
            &mut store,
            s.clone(),
            "mutate",
            json!({"id": "px-1", "machine": absent})
        ),
        format!("the store holds no bytes of the machine {absent}: name the machine's file"),
        "a hash that names no machine the store holds, such as one copied wrongly, is refused"
    );
    let keyless = Session {
        person: Err("no SSH public key".to_owned()),
        ..s
    };
    assert_eq!(
        refused(&mut store, keyless, "mutate", json!({"statement": "b"})),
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
