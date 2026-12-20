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
        .env("HOME", home)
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
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let praxis = target.join("release").join("praxis");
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
        trusted.contains(&format!("machine {accepted}")) && !trusted.contains(&declined),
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
fn work_runs_a_named_machine_and_names_the_command_for_me_where_the_client_cannot_ask() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let dir = target.join("tmp").join("praxis-mcp-work");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let home = dir.join("home");
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let praxis = target.join("release").join("praxis");
    let claimed = Command::new(&praxis)
        .args(["claim", "--store"])
        .arg(&home)
        .arg("2 + 2 = 4")
        .current_dir(&home)
        .env("HOME", &home)
        .output()
        .unwrap();
    assert!(claimed.status.success(), "{claimed:?}");
    let yes = home.join("yes");
    std::fs::write(&yes, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&yes, std::fs::Permissions::from_mode(0o700)).unwrap();
    let replies = served(
        &praxis,
        &home,
        &started(&json!({}))
            .into_iter()
            .chain([json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
                "name": "work",
                "arguments": {"q": ["px-1"], "machines": ["yes", "me"]}
            }})])
            .collect::<Vec<_>>(),
    );
    assert_eq!(replies.len(), 2, "{replies:?}");
    assert_eq!(replies[1]["result"]["isError"], false, "{replies:?}");
    let said: Vec<&str> = text(&replies[1]).lines().collect();
    assert!(
        said.len() == 2
            && said[0].starts_with("px-1 ")
            && said[0].contains(": proved")
            && said[1].starts_with("px-1 ")
            && said[1].ends_with("The person runs `praxis work px-1 -- me` in a terminal"),
        "the run of the named machine signs, and the run of me names the command: {said:?}"
    );
}
