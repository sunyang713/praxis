use serde_json::{Value, json};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

fn served(praxis: &Path, home: &Path, sent: &[Value]) -> Vec<Value> {
    let mut child = Command::new(praxis)
        .args(["mcp", "--store"])
        .arg(home)
        .current_dir(home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            sent.iter()
                .map(|line| format!("{line}\n"))
                .collect::<String>()
                .as_bytes(),
        )
        .unwrap();
    let ended = child.wait_with_output().unwrap();
    assert!(ended.status.success(), "{ended:?}");
    String::from_utf8(ended.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn started(capabilities: &Value) -> [Value; 2] {
    [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": capabilities,
            "clientInfo": {"name": "praxis-machines-tests", "version": "0"}
        }}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ]
}

fn trusting(id: u64, machine: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
        "name": "trust",
        "arguments": {"trust": [machine]}
    }})
}

fn answered(question: &str, action: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": question, "result": {"action": action, "content": {}}})
}

fn text(reply: &Value) -> &str {
    reply["result"]["content"][0]["text"].as_str().unwrap()
}

#[test]
fn trust_asks_the_person_and_changes_the_named_view_only_on_an_accept() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let dir = target.join("tmp").join("praxis-mcp-trust");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let praxis = target.join("release").join("praxis");
    let made = Command::new(&praxis)
        .arg("init")
        .current_dir(&home)
        .output()
        .unwrap();
    assert!(made.status.success(), "praxis init makes the store: {made:?}");
    let named = home.join(".praxis/views/default");
    let (accepted, declined, unasked) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));

    let asked = served(
        &praxis,
        &home,
        &started(&json!({"elicitation": {}}))
            .into_iter()
            .chain([
                trusting(2, &accepted),
                answered("praxis-trust-2", "accept"),
                trusting(3, &declined),
                answered("praxis-trust-3", "decline"),
            ])
            .collect::<Vec<_>>(),
    );
    assert_eq!(asked.len(), 5, "{asked:?}");
    assert_eq!(asked[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(asked[1]["method"], "elicitation/create", "{asked:?}");
    assert!(
        asked[1]["params"]["message"]
            .as_str()
            .unwrap()
            .contains(&accepted),
        "{asked:?}"
    );
    assert_eq!(asked[2]["id"], 2);
    assert_eq!(asked[2]["result"]["isError"], false, "{asked:?}");
    assert_eq!(asked[3]["method"], "elicitation/create", "{asked:?}");
    assert_eq!(asked[4]["id"], 3);
    assert!(text(&asked[4]).contains("unchanged"), "{asked:?}");
    let trusted = std::fs::read_to_string(&named).unwrap();
    assert!(
        trusted.contains(&format!("trust {accepted}")) && !trusted.contains(&declined),
        "{trusted}"
    );

    let unanswerable = served(
        &praxis,
        &home,
        &started(&json!({}))
            .into_iter()
            .chain([trusting(2, &unasked)])
            .collect::<Vec<_>>(),
    );
    assert_eq!(unanswerable.len(), 2, "{unanswerable:?}");
    assert_eq!(
        unanswerable[1]["result"]["isError"], true,
        "{unanswerable:?}"
    );
    assert!(
        text(&unanswerable[1]).contains(&format!("praxis view trust --view default {unasked}")),
        "{unanswerable:?}"
    );
    assert_eq!(std::fs::read_to_string(&named).unwrap(), trusted);
}

#[test]
fn work_runs_an_assigned_machine_and_signs_its_exit_with_the_machines_key() {
    let target = std::fs::canonicalize("../target").unwrap();
    let dir = target.join("tmp").join("praxis-mcp-work");
    let cleared = std::fs::remove_dir_all(&dir);
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let praxis = target.join("release").join("praxis");
    let did = |args: &[&str]| {
        Command::new(&praxis)
            .args(args)
            .current_dir(&home)
            .output()
            .unwrap()
    };
    let yes = home.join("yes");
    std::fs::write(&yes, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&yes, std::fs::Permissions::from_mode(0o700)).unwrap();
    let made = [did(&["init"]), did(&["view", "machine", "yes"])];
    let signer: String = std::fs::read_dir(home.join(".praxis/keys"))
        .unwrap()
        .flat_map(|entry| std::fs::read(entry.unwrap().path()).unwrap())
        .skip(32)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let claimed = [
        did(&["key", "me"]),
        did(&["claim", "--key", "me", "2 + 2 = 4"]),
        did(&["view", "assign", &signer]),
    ];
    let call: Value = serde_json::from_str(
        r#"{"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "work", "arguments": {"q": ["px-1"]}}}"#,
    )
    .unwrap();
    let replies = served(
        &praxis,
        &home,
        &started(&json!({}))
            .into_iter()
            .chain([call])
            .collect::<Vec<_>>(),
    );
    let trusted = did(&["view", "trust", &signer]);
    let accepted = did(&["query", "accepted"]);
    let printed = String::from_utf8_lossy(&accepted.stdout);
    let listed: &str = &printed;
    match listed {
        "px-1 [accepted] 2 + 2 = 4\n" => (),
        _ => panic!(
            "the tool work runs the assigned machine and signs its exit with the machine's \
             key, so the claim is accepted once the named view trusts that key: {cleared:?} {made:?} \
             {claimed:?} {replies:?} {trusted:?} {accepted:?}"
        ),
    }
}
