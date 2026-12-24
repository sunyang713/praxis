use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output};

#[test]
fn work_names_a_sign_outside_a_keys_limit_gives_the_trace_and_refuses_a_changed_program() {
    let target = std::fs::canonicalize("../target").unwrap();
    let dir = target.join("tmp").join("praxis-runs");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| -> Output {
        Command::new(target.join("release").join("praxis"))
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let digits = |ran: &Output, from: usize| -> String {
        String::from_utf8(ran.stdout.iter().skip(from).take(64).copied().collect()).unwrap()
    };
    std::fs::write(
        dir.join("loud"),
        "#!/bin/sh\necho 'the run of loud' >&2\nexit 0\n",
    )
    .unwrap();
    std::fs::set_permissions(dir.join("loud"), std::fs::Permissions::from_mode(0o700)).unwrap();
    let made = [
        &["init"][..],
        &["key", "me"],
        &["key", "judge"],
        &["claim", "--key", "me", "2 + 2 = 4"],
        &["claim", "--key", "me", "3 + 3 = 6"],
        &["claim", "--key", "me", "4 + 4 = 8"],
    ]
    .map(praxis);
    let added = praxis(&["view", "machine", "loud"]);
    let (machine, hash) = (digits(&added, 8), digits(&added, 73));
    let signed = praxis(&["sign", "--key", "judge", "px-1", "0"]);
    let chosen = [
        praxis(&["view", "assign", &machine, "*"]),
        praxis(&["view", "trust", "--to", &digits(&signed, 0), &machine]),
    ];
    let said = |claim: &str| {
        format!(
            "{claim} {machine:.8}: proved, and the sign does not count in the named view \
             default, which limits the machine's key to actions that the log had before this \
             sign\n"
        )
    };
    let traced = |claim: &str| format!("trace of {claim} {machine:.8}:\nthe run of loud\n");
    let worked = praxis(&["work", "px-1"]);
    let sent = dir.join("sent");
    std::fs::write(
        &sent,
        "{\"jsonrpc\": \"2.0\", \"id\": 1, \"method\": \"tools/call\", \"params\": {\"name\": \
         \"work\", \"arguments\": {\"query\": [\"px-2\"]}}}\n",
    )
    .unwrap();
    let served = Command::new(target.join("release").join("praxis"))
        .arg("mcp")
        .current_dir(&dir)
        .stdin(std::fs::File::open(&sent).unwrap())
        .output()
        .unwrap();
    let reply: Value = serde_json::from_slice(&served.stdout).unwrap();
    let kept = dir.join(".praxis/machines").join(&hash);
    std::fs::set_permissions(&kept, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(&kept, "#!/bin/sh\nexit 1\n").unwrap();
    let changed = praxis(&["work", "px-3"]);
    assert!(
        made.iter()
            .chain([&added, &signed])
            .chain(&chosen)
            .all(|ran| ran.status.success())
            && worked.status.success()
            && worked.stdout == Vec::from(said("px-1"))
            && worked.stderr == Vec::from(traced("px-1"))
            && served.status.success()
            && reply["result"]["isError"] == json!(false)
            && reply["result"]["content"][0]["text"]
                == json!(format!("{}{}", said("px-2"), traced("px-2")))
            && changed.status.code().unwrap() == 1
            && changed.stdout.is_empty()
            && changed.stderr
                == Vec::from(format!(
                    "praxis: {}: the file's bytes are not the program {hash}, so praxis runs \
                     nothing. Remove the file, and add the program with `praxis view machine \
                     <program>`\n",
                    kept.display()
                )),
        "praxis work says that a sign of a key limited to earlier actions does not count, and \
         prints the run's trace on standard error; the tool work answers with the same line \
         and the trace after it; and work runs no file of the store's folder whose bytes are \
         not the machine's program: {made:?} {added:?} {signed:?} {chosen:?} {worked:?} \
         {served:?} {reply:?} {changed:?}"
    );
}
