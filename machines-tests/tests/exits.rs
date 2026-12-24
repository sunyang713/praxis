use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

#[test]
fn a_sign_records_exit_0_or_1_and_work_signs_exit_1_for_a_machine_that_exits_with_another_code() {
    let dir = std::path::Path::new("../target/tmp/praxis-exits");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::create_dir_all(dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(std::fs::canonicalize("../target/release/praxis").unwrap())
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let made = [
        &["init"][..],
        &["key", "me"],
        &["key", "other"],
        &["key", "third"],
        &["claim", "--key", "me", "2 + 2 = 4"],
    ]
    .map(praxis);
    let machine = |name: &str, code: &str| -> String {
        std::fs::write(dir.join(name), format!("#!/bin/sh\nexit {code}\n")).unwrap();
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o700)).unwrap();
        let line = praxis(&["view", "machine", "--view", name, name]).stdout;
        let added = praxis(&["view", "machine", name]);
        assert!(
            added.status.success(),
            "praxis view machine adds the program {name}: {added:?}"
        );
        String::from_utf8(line.iter().skip(8).take(64).copied().collect()).unwrap()
    };
    let (broken, odd) = (machine("broken", "2"), machine("odd", "77"));
    let chosen = [
        &["view", "trust", &broken, &odd][..],
        &["view", "assign", &broken, "*"],
        &["view", "assign", &odd, "*"],
        &["view", "goal", "px-1"],
    ]
    .map(praxis);
    let worked = praxis(&["work"]);
    let signed = praxis(&["sign", "--key", "other", "px-1", "1"]);
    let refused = ["77", "5"].map(|code| praxis(&["sign", "--key", "third", "px-1", code]));
    let rejects = praxis(&["query", "(image reject px-1)"]);
    let left = praxis(&["query", "work-left"]);
    let checked = praxis(&["verify"]);
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let ran = [&broken, &odd].map(|key| Vec::from(format!("px-1 {key:.8}: not proved\n")));
    let keys = [&broken, &odd].map(|key| Vec::from(format!("key {key}\n")));
    assert!(
        made.iter()
            .chain(&chosen)
            .chain([&signed])
            .all(|ran| ran.status.success())
            && worked.status.success()
            && within(&worked.stdout, b"\n") == 2
            && ran.iter().all(|line| within(&worked.stdout, line) == 1)
            && signed.stdout.len() == 65
            && refused
                .iter()
                .all(|ran| !ran.status.success() && ran.stdout.is_empty())
            && refused[0].stderr
                == b"praxis: \"77\" is no exit that a sign records: name 0 for proved, or 1 for \
                     not proved\n"
            && refused[1].stderr
                == b"praxis: \"5\" is no exit that a sign records: name 0 for proved, or 1 for \
                     not proved\n"
            && rejects.status.success()
            && within(&rejects.stdout, b"\n") == 2
            && keys.iter().all(|line| within(&rejects.stdout, line) == 1)
            && left.status.success()
            && left.stdout.is_empty()
            && checked.stdout.starts_with(b"checked 1 claim and 4 actions: "),
        "praxis work signs exit 1 for a machine that exits with the code 2 and for one that \
         exits with the code 77, says of each run that the machine did not prove the claim, \
         and leaves no run of either; praxis sign records exit 0 or 1 and refuses 77 and any \
         other code: {made:?} {chosen:?} {worked:?} {signed:?} {refused:?} {rejects:?} \
         {left:?} {checked:?}"
    );
}
