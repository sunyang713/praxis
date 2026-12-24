use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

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
        "arguments": {"key": [machine]}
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
    let viewed = |sent: &[Value]| -> Vec<Value> {
        let file = dir.join("sent");
        std::fs::write(
            &file,
            sent.iter()
                .flat_map(|line| [serde_json::to_vec(line).unwrap(), vec![b'\n']].concat())
                .collect::<Vec<u8>>(),
        )
        .unwrap();
        let ended = Command::new(&praxis)
            .args(["view", "mcp", "--store"])
            .arg(&home)
            .current_dir(&home)
            .stdin(std::fs::File::open(&file).unwrap())
            .output()
            .unwrap();
        assert!(ended.status.success(), "{ended:?}");
        serde_json::Deserializer::from_slice(&ended.stdout)
            .into_iter::<Value>()
            .map(|reply| reply.unwrap())
            .collect()
    };

    let asked = viewed(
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

    let unanswerable = viewed(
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
        did(&["view", "assign", &signer, "*"]),
    ];
    let call: Value = serde_json::from_str(
        r#"{"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "work", "arguments": {"query": ["px-1"]}}}"#,
    )
    .unwrap();
    let sent = dir.join("sent");
    std::fs::write(
        &sent,
        started(&json!({}))
            .into_iter()
            .chain([call])
            .flat_map(|line| [serde_json::to_vec(&line).unwrap(), vec![b'\n']].concat())
            .collect::<Vec<u8>>(),
    )
    .unwrap();
    let replies = Command::new(&praxis)
        .args(["mcp", "--store"])
        .arg(&home)
        .current_dir(&home)
        .stdin(std::fs::File::open(&sent).unwrap())
        .output()
        .unwrap();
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

#[test]
fn a_server_started_in_an_empty_folder_serves_the_store_and_the_key_once_they_are_made() {
    let praxis = std::fs::canonicalize("../target/release/praxis").unwrap();
    let made = std::env::temp_dir().join("praxis-mcp-late");
    let cleared = std::fs::remove_dir_all(&made);
    std::fs::create_dir_all(&made).unwrap();
    let dir = std::fs::canonicalize(&made).unwrap();
    let (asked, to) = std::io::pipe().unwrap();
    let (from, replied) = std::io::pipe().unwrap();
    let child = Command::new(&praxis)
        .args(["mcp", "--key", "me"])
        .current_dir(&dir)
        .stdin(asked)
        .stdout(replied)
        .spawn()
        .unwrap();
    let called = |id: u64, name: &str, arguments: Value| -> Value {
        writeln!(
            &to,
            "{}",
            json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
                "name": name,
                "arguments": arguments
            }})
        )
        .unwrap();
        serde_json::from_str(
            &BufReader::new(&from)
                .lines()
                .take(1)
                .map(|line| line.unwrap())
                .collect::<String>(),
        )
        .unwrap()
    };
    let did = |args: &[&str]| {
        Command::new(&praxis)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let refused = [
        called(1, "query", json!({"query": "*"})),
        called(2, "claim", json!({"statement": "2 + 2 = 4"})),
    ];
    let waiting = std::fs::read_dir(&dir).unwrap().count();
    let set = [did(&["init"]), did(&["key", "me"])];
    let served = [
        called(3, "query", json!({"query": "*"})),
        called(4, "claim", json!({"statement": "2 + 2 = 4"})),
    ];
    drop(to);
    let ended = child.wait_with_output().unwrap();
    let accepted = did(&["query", "accepted"]);
    let said = json!(format!(
        "no store in {} or above it. Make a store with `praxis init`",
        dir.display()
    ));
    assert!(
        waiting == 0
            && refused.iter().all(|reply| {
                reply["result"]["isError"] == true && reply["result"]["content"][0]["text"] == said
            })
            && set.iter().all(|ran| ran.status.success())
            && served
                .iter()
                .all(|reply| reply["result"]["isError"] == false)
            && ended.status.success()
            && accepted.stdout == b"px-1 [accepted] 2 + 2 = 4\n",
        "a server started where no store is found keeps running, makes nothing, and answers a \
         tool that reads and a tool that writes with the refusal that names praxis init; once \
         praxis init and praxis key me have run, the same tools work on the same process, and \
         the call that finds the store and the key makes the named view default with the key \
         trusted, so the claim that the session writes is accepted: {cleared:?} {refused:?} \
         {waiting:?} {set:?} {served:?} {ended:?} {accepted:?}"
    );
}

#[test]
fn a_server_in_a_store_with_no_key_of_the_given_name_reads_and_refuses_to_write_a_claim() {
    let target = std::fs::canonicalize("../target").unwrap();
    let home = target.join("tmp").join("praxis-mcp-keyless");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::remove_dir_all(&home).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let sent = target.join("tmp").join("praxis-mcp-keyless-sent");
    std::fs::write(
        &sent,
        [
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
                "name": "query",
                "arguments": {"query": "*"}
            }}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
                "name": "claim",
                "arguments": {"statement": "2 + 2 = 4"}
            }}),
        ]
        .iter()
        .flat_map(|line| [serde_json::to_vec(line).unwrap(), vec![b'\n']].concat())
        .collect::<Vec<u8>>(),
    )
    .unwrap();
    let praxis = |args: &[&str]| {
        Command::new(target.join("release").join("praxis"))
            .args(args)
            .current_dir(&home)
            .stdin(std::fs::File::open(&sent).unwrap())
            .output()
            .unwrap()
    };
    let made = praxis(&["init"]);
    let ran = praxis(&["mcp", "--key", "me"]);
    let replies: Vec<Value> = serde_json::Deserializer::from_slice(&ran.stdout)
        .into_iter::<Value>()
        .map(|reply| reply.unwrap())
        .collect();
    let file = home.join(".praxis/keys/me");
    assert!(
        made.status.success()
            && ran.status.success()
            && replies.len() == 2
            && replies[0]["result"]["isError"] == false
            && replies[1]["result"]["isError"] == true
            && replies[1]["result"]["content"][0]["text"]
                == json!(format!(
                    "praxis: {}: No such file or directory (os error 2). Make the key with \
                     `praxis key me`\n",
                    file.display()
                ))
            && !home.join(".praxis/views").exists()
            && !file.exists(),
        "in a store with no private key of the name that --key gives, a tool that reads \
         works, the tool claim answers with the refusal of praxis claim, which names the \
         key's file and the command that makes the key, and the server makes no key and no \
         named view: \
         {made:?} {ran:?} {replies:?}"
    );
}

#[test]
fn the_view_interface_started_in_an_empty_folder_changes_a_named_view_once_the_store_is_made() {
    let praxis = std::fs::canonicalize("../target/release/praxis").unwrap();
    let made = std::env::temp_dir().join("praxis-view-mcp-late");
    let cleared = std::fs::remove_dir_all(&made);
    std::fs::create_dir_all(&made).unwrap();
    let dir = std::fs::canonicalize(&made).unwrap();
    let did = |args: &[&str]| {
        Command::new(&praxis)
            .args(args)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let keyed = did(&["view", "mcp", "--key", "me"]);
    let (asked, to) = std::io::pipe().unwrap();
    let (from, replied) = std::io::pipe().unwrap();
    let child = Command::new(&praxis)
        .args(["view", "mcp"])
        .current_dir(&dir)
        .stdin(asked)
        .stdout(replied)
        .spawn()
        .unwrap();
    let goal = |id: u64| -> Value {
        writeln!(
            &to,
            "{}",
            json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
                "name": "goal",
                "arguments": {"claim": ["px-1"]}
            }})
        )
        .unwrap();
        serde_json::from_str(
            &BufReader::new(&from)
                .lines()
                .take(1)
                .map(|line| line.unwrap())
                .collect::<String>(),
        )
        .unwrap()
    };
    let refused = goal(1);
    let waiting = std::fs::read_dir(&dir).unwrap().count();
    let set = [
        did(&["init"]),
        did(&["key", "me"]),
        did(&["claim", "--key", "me", "2 + 2 = 4"]),
    ];
    let changed = goal(2);
    drop(to);
    let ended = child.wait_with_output().unwrap();
    let lines =
        String::from_utf8(std::fs::read(dir.join(".praxis/views/default")).unwrap()).unwrap();
    let goals = did(&["query", "goals"]);
    assert!(
        keyed.status.code().unwrap() == 1
            && keyed.stdout.is_empty()
            && keyed.stderr
                == Vec::from(
                    "praxis: praxis view signs no action and takes no --key. Run praxis view \
                     without --key: praxis claim and praxis sign take --key NAME\n"
                )
            && waiting == 0
            && refused["result"]["isError"] == true
            && refused["result"]["content"][0]["text"]
                == json!(format!(
                    "no store in {} or above it. Make a store with `praxis init`",
                    dir.display()
                ))
            && set.iter().all(|ran| ran.status.success())
            && changed["result"]["isError"] == false
            && changed["result"]["content"][0]["text"] == json!(lines)
            && ended.status.success()
            && goals.stdout.iter().filter(|byte| **byte == b'\n').count() == 1,
        "praxis view mcp refuses --key; started where no store is found, it keeps running, \
         makes nothing, and answers the tool goal with the refusal that names praxis init; \
         once praxis init has run and a claim is written, the same tool on the same process \
         makes the claim a goal of the named view default and answers with the named view's \
         lines: {cleared:?} {keyed:?} {refused:?} {waiting:?} {set:?} {changed:?} {ended:?} \
         {lines:?} {goals:?}"
    );
}
