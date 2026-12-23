use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output, Stdio};

#[test]
fn each_command_has_a_tool_of_its_name_with_its_manual_text_and_its_answers() {
    let target = std::fs::canonicalize("../target").unwrap();
    let home = target.join("tmp").join("praxis-tools");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::remove_dir_all(&home).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let praxis = target.join("release").join("praxis");
    let did = |args: &[&str]| -> Output {
        Command::new(&praxis)
            .args(args)
            .current_dir(&home)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    std::fs::write(home.join("yes"), "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(home.join("yes"), std::fs::Permissions::from_mode(0o700)).unwrap();
    let made = did(&["init"]);
    let (asked, to) = std::io::pipe().unwrap();
    let (from, replied) = std::io::pipe().unwrap();
    let child = Command::new(&praxis)
        .args(["mcp", "--key", "me"])
        .current_dir(&home)
        .stdin(asked)
        .stdout(replied)
        .spawn()
        .unwrap();
    let sent = |message: Value| -> Value {
        writeln!(&to, "{message}").unwrap();
        serde_json::from_str(
            &BufReader::new(&from)
                .lines()
                .take(1)
                .map(|line| line.unwrap())
                .collect::<String>(),
        )
        .unwrap()
    };
    let called = |id: usize, name: &str, arguments: &Value| -> Value {
        let reply = sent(json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
            "name": name,
            "arguments": arguments
        }}));
        match reply["method"] == json!("elicitation/create") {
            true => sent(json!({"jsonrpc": "2.0", "id": reply["id"], "result": {
                "action": "accept",
                "content": {}
            }})),
            false => reply,
        }
    };
    let started = sent(json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18",
        "capabilities": {"elicitation": {}},
        "clientInfo": {"name": "praxis-machines-tests", "version": "0"}
    }}));
    let tools = sent(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let offered = tools["result"]["tools"].as_array().unwrap();
    let described = [
        ("init", "init"),
        ("key", "key"),
        ("claim", "claim"),
        ("sign", "sign"),
        ("query", "query"),
        ("context", "context"),
        ("diff", "diff"),
        ("work", "work"),
        ("verify", "verify"),
        ("view_trust", "view trust"),
        ("view_aside", "view aside"),
        ("view_goal", "view goal"),
        ("view_assign", "view assign"),
        ("view_machine", "view machine"),
    ]
    .iter()
    .zip(offered)
    .filter(|((tool, command), offer)| {
        offer["name"] == json!(tool)
            && within(
                &did(&["help", command]).stdout,
                &Vec::<u8>::from(offer["description"].as_str().unwrap()),
            ) == 1
    })
    .count();
    let agrees = |reply: &Value, ran: &Output| {
        match reply["result"]["isError"] == json!(true) {
            true => {
                ran.stdout.is_empty()
                    && reply["result"]["content"][0]["text"]
                        == json!(String::from_utf8(ran.stderr.clone()).unwrap())
            }
            false => {
                ran.stderr.is_empty()
                    && reply["result"]["content"][0]["text"]
                        == json!(String::from_utf8(ran.stdout.clone()).unwrap())
            }
        }
    };
    let differing = |first: usize, pairs: &[(&str, Value, Vec<&str>)]| {
        pairs
            .iter()
            .enumerate()
            .map(|(at, (tool, arguments, args))| {
                let reply = called(first + at, tool, arguments);
                let ran = did(args);
                (agrees(&reply, &ran), reply, ran)
            })
            .filter(|(same, ..)| !same)
            .collect::<Vec<_>>()
    };
    let first = differing(
        100,
        &[
            ("init", json!({}), vec!["init"]),
            (
                "view_machine",
                json!({"program": "yes"}),
                vec!["view", "machine", "yes"],
            ),
            (
                "view_machine",
                json!({"program": "absent"}),
                vec!["view", "machine", "absent"],
            ),
        ],
    );
    let machine: String = std::fs::read_dir(home.join(".praxis/keys"))
        .unwrap()
        .flat_map(|entry| std::fs::read(entry.unwrap().path()).unwrap())
        .skip(32)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let keyed = [did(&["key", "me"]), did(&["key", "other"])];
    let me = String::from_utf8(keyed[0].stdout.iter().take(64).copied().collect()).unwrap();
    let second = differing(
        200,
        &[
            (
                "key",
                json!({"public": true, "name": "me"}),
                vec!["key", "--public", "me"],
            ),
            ("key", json!({"name": "me"}), vec!["key", "me"]),
            ("key", json!({"name": "Me"}), vec!["key", "Me"]),
            (
                "view_trust",
                json!({"key": [me]}),
                vec!["view", "trust", &me],
            ),
            (
                "claim",
                json!({"statement": "2 + 2 = 4"}),
                vec!["claim", "--key", "me", "2 + 2 = 4"],
            ),
            (
                "claim",
                json!({"statement": "1 + 1 = 2"}),
                vec!["claim", "--key", "me", "1 + 1 = 2"],
            ),
            (
                "claim",
                json!({"statement": "3 = 3"}),
                vec!["claim", "--key", "me", "3 = 3"],
            ),
            (
                "claim",
                json!({"premise": ["px-1", "px-2"], "conclusion": "px-3"}),
                vec![
                    "claim",
                    "--key",
                    "me",
                    "--premise",
                    "px-1",
                    "--premise",
                    "px-2",
                    "--conclusion",
                    "px-3",
                ],
            ),
            (
                "sign",
                json!({"claim": "px-1", "exit": "0"}),
                vec!["sign", "--key", "me", "px-1", "0"],
            ),
            ("query", json!({"query": "*"}), vec!["query", "*"]),
            (
                "query",
                json!({"view": "default", "query": "accepted"}),
                vec!["query", "--view", "default", "accepted"],
            ),
            (
                "query",
                json!({"store": ".", "query": "(minus * accepted)"}),
                vec!["query", "--store", ".", "(minus * accepted)"],
            ),
            ("query", json!({"query": "(nope"}), vec!["query", "(nope"]),
            ("query", json!({}), vec!["query"]),
            (
                "context",
                json!({"claim": "px-4"}),
                vec!["context", "px-4"],
            ),
            (
                "context",
                json!({"claim": "px-99"}),
                vec!["context", "px-99"],
            ),
            ("verify", json!({}), vec!["verify"]),
            (
                "view_goal",
                json!({"claim": ["px-3"]}),
                vec!["view", "goal", "px-3"],
            ),
            (
                "view_aside",
                json!({"view": "other", "claim": ["px-2"]}),
                vec!["view", "aside", "--view", "other", "px-2"],
            ),
            (
                "view_aside",
                json!({"claim": ["px-99"]}),
                vec!["view", "aside", "px-99"],
            ),
            ("diff", json!({}), vec!["diff"]),
            (
                "diff",
                json!({"with": "other"}),
                vec!["diff", "--with", "other"],
            ),
            (
                "diff",
                json!({"with": "other", "narrow": "px-1"}),
                vec!["diff", "--with", "other", "--narrow", "px-1"],
            ),
            (
                "view_assign",
                json!({"key": [machine]}),
                vec!["view", "assign", &machine],
            ),
            (
                "view_trust",
                json!({"key": [machine]}),
                vec!["view", "trust", &machine],
            ),
            (
                "view_trust",
                json!({"name": "the machine", "key": [machine]}),
                vec!["view", "trust", "--name", "the machine", &machine],
            ),
            ("view_trust", json!({"key": ["me"]}), vec!["view", "trust", "me"]),
        ],
    );
    let written = did(&["claim", "--key", "other", "5 + 5 = 10"]);
    let judged = json!({"claim": "px-5", "exit": "1"});
    let signed = called(300, "sign", &judged);
    let resigned = differing(
        301,
        &[(
            "sign",
            judged.clone(),
            vec!["sign", "--key", "me", "px-5", "1"],
        )],
    );
    let queried = json!({"query": ["px-1"]});
    let worked = called(310, "work", &queried);
    let reworked = differing(311, &[("work", queried.clone(), vec!["work", "px-1"])]);
    let removed = [
        called(320, "mutate", &json!({"statement": "2 + 2 = 4"})),
        called(321, "trust", &json!({"trust": [machine]})),
        called(322, "query", &json!({"q": "*"})),
        called(323, "claim", &json!({"key": "me", "statement": "2 + 2 = 4"})),
        called(324, "claim", &json!({})),
    ];
    let listed = did(&["query", "*"]);
    drop(to);
    let ended = child.wait_with_output().unwrap();
    assert!(
        made.status.success()
            && started["result"]["protocolVersion"] == json!("2025-06-18")
            && offered.len() == 14
            && described == 14
            && first.is_empty()
            && keyed.iter().all(|ran| ran.status.success())
            && second.is_empty()
            && written.status.success()
            && signed["result"]["isError"] == json!(false)
            && resigned.is_empty()
            && worked["result"]["isError"] == json!(false)
            && worked["result"]["content"][0]["text"]
                == json!(format!("px-1 {machine:.8}: proved\n"))
            && reworked.is_empty()
            && removed
                .iter()
                .all(|reply| reply["result"]["isError"] == json!(true))
            && listed.stdout.iter().filter(|byte| **byte == b'\n').count() == 5
            && ended.status.success(),
        "praxis mcp offers one tool for each command and no other tool, under the command's \
         name with an underscore for a space; a tool's description is the text that praxis \
         help prints for the command; and a tool called with a command's arguments on the \
         same store answers with what the command prints, or with the command's refusal as \
         its error. A tool that changes trust or the claims set aside answers so once the \
         person accepts. The tool sign signs with the session's key, the tool work runs the \
         assigned machine, and the server has no tool mutate, no tool trust, no argument q, \
         no argument key of the tool claim, and no claim without a statement or a premise: \
         {made:?} {started:?} {tools:?} {described:?} first {first:?} {machine:?} {keyed:?} \
         second {second:?} {written:?} {signed:?} {resigned:?} {worked:?} {reworked:?} \
         {removed:?} {listed:?} {ended:?}"
    );
}
