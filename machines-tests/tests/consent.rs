use serde_json::{Value, json};
use std::process::Command;

#[test]
fn the_question_of_the_tool_view_trust_says_that_the_change_removes_a_limit_on_a_key() {
    let target = std::fs::canonicalize("../target").unwrap();
    let home = target.join("tmp").join("praxis-consent").join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::remove_dir_all(&home).unwrap();
    std::fs::create_dir_all(home.join(".praxis/views")).unwrap();
    let praxis = target.join("release").join("praxis");
    let made = Command::new(&praxis)
        .arg("init")
        .current_dir(&home)
        .output()
        .unwrap();
    let named = home.join(".praxis/views/default");
    let key: String = std::iter::repeat_n('a', 64).collect();
    let action: String = std::iter::repeat_n('f', 64).collect();
    let limited = Vec::from(format!("trust {key}\nto {key} {action}\n"));
    std::fs::write(&named, &limited).unwrap();
    let served = |capabilities: Value, answers: &[Value]| -> Vec<Value> {
        let sent: Vec<u8> = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": capabilities,
                "clientInfo": {"name": "praxis-machines-tests", "version": "0"}
            }}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
                "name": "trust",
                "arguments": {"key": [key]}
            }}),
        ]
        .iter()
        .chain(answers)
        .flat_map(|line| [serde_json::to_vec(line).unwrap(), vec![b'\n']].concat())
        .collect();
        let file = target.join("tmp").join("praxis-consent").join("sent");
        std::fs::write(&file, sent).unwrap();
        serde_json::Deserializer::from_slice(
            &Command::new(&praxis)
                .args(["view", "mcp", "--store", "."])
                .current_dir(&home)
                .stdin(std::fs::File::open(&file).unwrap())
                .output()
                .unwrap()
                .stdout,
        )
        .into_iter::<Value>()
        .map(|reply| reply.unwrap())
        .collect()
    };
    let answered = |action: &str| -> Value {
        json!({"jsonrpc": "2.0", "id": "praxis-trust-2", "result": {"action": action, "content": {}}})
    };
    let freed = format!(
        "Trusting the key {key} with no limit removes the limit that the named view `default` \
         has on the key, so each `sign` of the key outside the limit counts too."
    );
    let unasked = served(json!({}), &[]);
    let declined = served(json!({"elicitation": {}}), &[answered("decline")]);
    let kept = std::fs::read(&named).unwrap();
    let accepted = served(json!({"elicitation": {}}), &[answered("accept")]);
    let question = json!(format!(
        "This session asks to change what your named view `default` trusts and sets aside.\n\
         Trust {key}: trust {key}\n{freed}\nThe keys that a named view trusts and the claims \
         that it sets aside decide which claims read as accepted in it. Accept to change the \
         named view, or decline to leave it as it is."
    ));
    assert!(
        made.status.success()
            && unasked[1]["result"]["content"][0]["text"]
                == json!(format!(
                    "This client cannot put a question to the person, so the named view \
                     `default` is unchanged. The person changes it in a shell:\npraxis view \
                     trust --view default {key}\n{freed}"
                ))
            && declined[1]["params"]["message"] == question
            && accepted[1]["params"]["message"] == question
            && kept == limited
            && std::fs::read(&named).unwrap() == Vec::from(format!("trust {key}\n")),
        "the named view limits a key, and the tool trust of praxis view mcp without `to` trusts a key with \
         no limit, so the \
         question that the server sends for the person, and the reply that names the command \
         where the client cannot ask, each say that the change removes the limit; a decline \
         keeps the limit and an accept removes it: {made:?} {unasked:?} {declined:?} \
         {accepted:?}"
    );
}
