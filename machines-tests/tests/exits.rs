use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

#[test]
fn a_sign_records_exit_0_1_or_77_and_work_signs_exit_77_for_a_machine_that_exits_77() {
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
    std::fs::write(dir.join("unsure"), "#!/bin/sh\nexit 77\n").unwrap();
    std::fs::set_permissions(dir.join("unsure"), std::fs::Permissions::from_mode(0o700)).unwrap();
    let line = praxis(&["view", "machine", "--view", "unsure", "unsure"]).stdout;
    let added = praxis(&["view", "machine", "unsure"]);
    let unsure = String::from_utf8(line.iter().skip(8).take(64).copied().collect()).unwrap();
    let chosen = [
        &["view", "trust", &unsure][..],
        &["view", "assign", &unsure],
        &["view", "goal", "px-1"],
    ]
    .map(praxis);
    let worked = praxis(&["work"]);
    let signed = [
        &["sign", "--key", "other", "px-1", "1"][..],
        &["sign", "--key", "third", "px-1", "77"],
    ]
    .map(praxis);
    let refused = praxis(&["sign", "--key", "third", "px-1", "5"]);
    let rejects = praxis(&["query", "(image reject px-1)"]);
    let checked = praxis(&["verify"]);
    assert!(
        made.iter()
            .chain([&added])
            .chain(&chosen)
            .chain(&signed)
            .all(|ran| ran.status.success())
            && worked.status.success()
            && worked.stdout
                == Vec::from(format!(
                    "px-1 {unsure:.8}: declined, exit 77: the machine does not check a claim of \
                     this form\n"
                ))
            && signed.iter().all(|ran| ran.stdout.len() == 65)
            && !refused.status.success()
            && refused.stdout.is_empty()
            && refused.stderr
                == b"praxis: \"5\" is no exit that a sign records: name 0 for proved, 1 for not \
                     proved, or 77 for a claim of a form that is not checked\n"
            && rejects.status.success()
            && rejects.stdout.is_empty()
            && checked.stdout.starts_with(b"checked 1 claim and 4 actions: "),
        "praxis work signs exit 77 for a machine that exits 77 and says that the machine \
         declined; praxis sign records exit 0, 1, or 77 and refuses any other code: {made:?} \
         {added:?} {chosen:?} {worked:?} {signed:?} {refused:?} {rejects:?} {checked:?}"
    );
}
