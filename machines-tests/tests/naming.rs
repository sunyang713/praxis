use serde_json::{Value, json};
use std::process::{Command, Output};

#[test]
fn view_trust_and_view_assign_take_a_keys_digits_its_name_or_a_machines_program() {
    let target = std::fs::canonicalize("../target").unwrap();
    let dir = target.join("tmp").join("praxis-key-forms");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let program = target.join("release").join("praxis");
    let praxis = |args: &[&str]| -> Output {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    std::fs::write(dir.join("sum"), b"#!/bin/sh\nexit 0\n").unwrap();
    std::fs::write(dir.join("both"), b"#!/bin/sh\nexit 1\n").unwrap();
    let made = [
        &["init"][..],
        &["key", "host"],
        &["key", "both"],
        &["view", "machine", "sum"],
    ]
    .map(praxis);
    let digits = |ran: &Output, skipped: usize| -> String {
        String::from_utf8(ran.stdout.iter().skip(skipped).take(64).copied().collect()).unwrap()
    };
    let (host, machine) = (digits(&made[1], 0), digits(&made[3], 8));
    let view = |name: &str| -> Vec<u8> {
        std::fs::read(dir.join(".praxis/views").join(name)).unwrap()
    };
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let whole = dir.join("sum");
    let trusted = [
        &["view", "trust", "--view", "digits", &host][..],
        &["view", "trust", "--view", "name", "host"],
        &["view", "trust", "--view", "path", "sum"],
        &["view", "trust", "--view", "dotted", "./sum"],
        &["view", "trust", "--view", "whole", whole.to_str().unwrap()],
        &["view", "trust", "--view", "two", "host", "sum"],
    ]
    .map(praxis);
    let files = ["digits", "name", "path", "dotted", "whole", "two"].map(view);
    let (person, solver) = (
        Vec::from(format!("trust {host}\n")),
        Vec::from(format!("trust {machine}\n")),
    );
    assert!(
        made.iter().all(|ran| ran.status.success())
            && trusted.iter().zip(&files).all(|(ran, file)| {
                ran.status.success() && ran.stderr.is_empty() && ran.stdout == *file
            })
            && files[0] == person
            && files[1] == person
            && files[2] == solver
            && files[3] == solver
            && files[4] == solver
            && (files[5] == [person.clone(), solver.clone()].concat()
                || files[5] == [solver.clone(), person.clone()].concat()),
        "view trust takes a key as its 64 digits, as the name of a key of the store, and as \
         the path of a machine's program, and writes the digits to the view's file: {made:?} \
         {trusted:?} {files:?}"
    );
    let assigned = praxis(&["view", "assign", "sum", "*"]);
    let during = view("default");
    let unmachined = praxis(&["view", "assign", "host", "*"]);
    let unassigned = praxis(&["view", "assign", "--remove", "./sum"]);
    let after = view("default");
    let removed = [
        &["view", "trust", "--view", "two", "--remove", "host"][..],
        &["view", "trust", "--view", "two", "--remove", "sum"],
    ]
    .map(praxis);
    assert!(
        assigned.status.success()
            && assigned.stdout == during
            && within(&during, &Vec::from(format!("assign {machine} *\n"))) == 1
            && unmachined.status.code().unwrap() == 1
            && unmachined.stdout.is_empty()
            && within(&unmachined.stderr, &Vec::from(host.clone())) == 1
            && unassigned.status.success()
            && within(&after, b"assign ") == 0
            && within(&after, &Vec::from(format!("machine {machine} "))) == 1
            && removed[0].status.success()
            && removed[0].stdout == solver
            && removed[1].status.success()
            && view("two").is_empty(),
        "view assign takes a machine's program in the place of its key and refuses the name \
         of a key with no machine line by the key's digits, and --remove of each command \
         takes a name and a path: {assigned:?} {during:?} {unmachined:?} {unassigned:?} \
         {after:?} {removed:?}"
    );
    let keys = dir.join(".praxis/keys");
    let none = format!(
        "praxis: \"nobody\" is no key: it is not 64 lowercase hexadecimal digits, the store has \
         no key of that name in {}, and {} is no file. Name a key by its 64 hexadecimal digits, \
         by the name that `praxis key NAME` gave it, or by the path of a machine's program, as \
         in ./sum\n",
        keys.join("nobody").display(),
        dir.join("nobody").display()
    );
    let twice = format!(
        "praxis: \"both\" is both the name of a key of the store, in {}, and the path of a \
         file, {}. Name the key by its 64 hexadecimal digits, which `praxis key --public both` \
         prints, or name the machine's program by a path with a slash, as in ./both\n",
        keys.join("both").display(),
        dir.join("both").display()
    );
    let refused = [
        (&none, &["view", "trust", "--view", "refused", "nobody"][..]),
        (&none, &["view", "trust", "--view", "refused", "host", "nobody"]),
        (&none, &["view", "trust", "--view", "refused", "--remove", "nobody"]),
        (&none, &["view", "assign", "--view", "refused", "nobody", "*"]),
        (&none, &["view", "assign", "--view", "refused", "--remove", "nobody"]),
        (&twice, &["view", "trust", "--view", "refused", "both"]),
        (&twice, &["view", "trust", "--view", "refused", "--remove", "both"]),
        (&twice, &["view", "assign", "--view", "refused", "both", "*"]),
        (&twice, &["view", "assign", "--view", "refused", "--remove", "both"]),
    ]
    .map(|(line, args)| (line, praxis(args)));
    assert!(
        refused.iter().all(|(line, ran)| {
            ran.status.code().unwrap() == 1
                && ran.stdout.is_empty()
                && ran.stderr == Vec::from((*line).clone())
        }) && !dir.join(".praxis/views/refused").exists()
            && std::fs::read_dir(&keys).unwrap().count() == 3,
        "a word that is neither 64 digits, nor the name of a key of the store, nor the path of \
         a file is refused with a line that names the three forms, a word that is both a \
         key's name and a file's path is refused with a line that says so, and a refusal \
         writes no view and makes no pair: {refused:?}"
    );
    let sent = dir.join("sent");
    let call = |id: u64, name: &str, arguments: Value| -> Value {
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
            "name": name,
            "arguments": arguments
        }})
    };
    let accept = |question: &str| -> Value {
        json!({"jsonrpc": "2.0", "id": question, "result": {"action": "accept", "content": {}}})
    };
    std::fs::write(
        &sent,
        [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {"elicitation": {}},
                "clientInfo": {"name": "praxis-machines-tests", "version": "0"}
            }}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            call(2, "trust", json!({"view": "tooled", "key": ["host", "sum"]})),
            accept("praxis-trust-2"),
            call(3, "assign", json!({"key": ["sum"], "query": "*"})),
            call(4, "trust", json!({"view": "tooled", "remove": true, "key": ["host"]})),
            accept("praxis-trust-4"),
            call(5, "assign", json!({"remove": true, "key": ["./sum"]})),
            call(6, "trust", json!({"view": "tooled", "key": ["nobody"]})),
            call(7, "assign", json!({"key": ["both"], "query": "*"})),
        ]
        .iter()
        .flat_map(|line| [serde_json::to_vec(line).unwrap(), vec![b'\n']].concat())
        .collect::<Vec<u8>>(),
    )
    .unwrap();
    let served = Command::new(&program)
        .args(["view", "mcp"])
        .current_dir(&dir)
        .stdin(std::fs::File::open(&sent).unwrap())
        .output()
        .unwrap();
    let replies: Vec<Value> = serde_json::Deserializer::from_slice(&served.stdout)
        .into_iter::<Value>()
        .map(|reply| reply.unwrap())
        .collect();
    let shown = |bytes: &[u8]| -> Value { json!(String::from_utf8(bytes.to_vec()).unwrap()) };
    let answer = |at: usize, failed: bool, text: Value| -> bool {
        replies[at]["result"]["isError"] == json!(failed)
            && replies[at]["result"]["content"][0]["text"] == text
    };
    assert!(
        served.status.success()
            && replies.len() == 9
            && replies[1]["method"] == json!("elicitation/create")
            && replies[1]["params"]["message"]
                == json!(format!(
                    "This session asks to change what your named view `tooled` trusts and sets \
                     aside.\nTrust host: trust {host}\nTrust sum: trust {machine}\nThe keys that \
                     a named view trusts and the claims that it sets aside decide which claims \
                     read as accepted in it. Accept to change the named view, or decline to \
                     leave it as it is."
                ))
            && answer(2, false, shown(&files[5]))
            && answer(3, false, shown(&during))
            && replies[4]["method"] == json!("elicitation/create")
            && answer(5, false, shown(&solver))
            && view("tooled") == solver
            && answer(6, false, shown(&after))
            && view("default") == after
            && answer(7, true, json!(&none))
            && answer(8, true, json!(&twice)),
        "the tools trust and assign of praxis view mcp take a key's name and a machine's \
         program as the commands do, the question to the person gives each key's digits, and \
         each refusal is the command's line: {served:?} {replies:?}"
    );
}
