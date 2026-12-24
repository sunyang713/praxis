use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

#[test]
fn the_loop_of_work_signs_exits_0_and_1_and_works_the_needed_claims_or_its_queries_answers() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let tmp = std::fs::canonicalize("../target").unwrap().join("tmp");
    let store = |name: &str| {
        let dir = tmp.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    };
    let praxis = |dir: &std::path::Path, args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let machine = |dir: &std::path::Path, name: &str, body: &str| -> String {
        let file = dir.join(name);
        std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        let line = praxis(dir, &["view", "machine", "--view", name, name]).stdout;
        let added = praxis(dir, &["view", "machine", name]);
        assert!(
            added.status.success(),
            "praxis view machine adds the program {name}: {added:?}"
        );
        String::from_utf8(line.iter().skip(8).take(64).copied().collect()).unwrap()
    };
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let newlines = |found: &[u8]| found.iter().filter(|byte| **byte == b'\n').count();

    let dir = store("praxis-boundary-signal");
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
    ]
    .map(|args| praxis(&dir, args));
    let yes = machine(&dir, "yes", "exit 0");
    let no = machine(&dir, "no", "exit 1");
    let killed = machine(&dir, "killed", "kill -9 $$");
    let chosen = [
        &["view", "trust", &yes, &no, &killed][..],
        &["view", "assign", &yes, "*"],
        &["view", "assign", &no, "*"],
        &["view", "assign", &killed, "*"],
        &["view", "goal", "px-1"],
    ]
    .map(|args| praxis(&dir, args));
    let worked = praxis(&dir, &["work"]);
    let accepts = praxis(&dir, &["query", "(image accept px-1)"]);
    let rejects = praxis(&dir, &["query", "(image reject px-1)"]);
    let left = praxis(&dir, &["query", "work-left"]);
    let again = praxis(&dir, &["work"]);
    let checked = praxis(&dir, &["verify"]);
    let lines = [
        format!("px-1 {yes:.8}: proved\n"),
        format!("px-1 {no:.8}: not proved\n"),
        format!("px-1 {killed:.8}: no sign, signal 9\n"),
    ]
    .map(Vec::from);
    assert!(
        made.iter().chain(&chosen).all(|ran| ran.status.success())
            && worked.status.success()
            && newlines(&worked.stdout) == 3
            && lines.iter().all(|line| within(&worked.stdout, line) == 1)
            && accepts.stdout == Vec::from(format!("key {yes}\n"))
            && rejects.stdout == Vec::from(format!("key {no}\n"))
            && left.stdout == b"px-1 [accepted, contested] 2 + 2 = 4\n"
            && again.status.success()
            && again.stdout == lines[2]
            && checked.stdout.starts_with(b"checked 1 claim and 3 actions: "),
        "praxis work signs exit 0 for a machine that exits 0 and exit 1 for one that exits 1, \
         each with the machine's key, and writes nothing for a run that a signal ended, so \
         the claim keeps that run in the work left and a later praxis work runs it again: \
         {made:?} {chosen:?} {worked:?} {accepts:?} {rejects:?} {left:?} {again:?} {checked:?}"
    );

    let dir = store("praxis-boundary-code");
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
    ]
    .map(|args| praxis(&dir, args));
    let broken = machine(&dir, "broken", "exit 2");
    let chosen = [
        &["view", "trust", &broken][..],
        &["view", "assign", &broken, "*"],
        &["view", "goal", "px-1"],
    ]
    .map(|args| praxis(&dir, args));
    let worked = praxis(&dir, &["work"]);
    let signed = praxis(&dir, &["query", "(image (union accept reject) px-1)"]);
    let left = praxis(&dir, &["query", "work-left"]);
    let checked = praxis(&dir, &["verify"]);
    assert!(
        made.iter().chain(&chosen).all(|ran| ran.status.success())
            && worked.status.success()
            && worked.stdout == Vec::from(format!("px-1 {broken:.8}: not proved\n"))
            && signed.status.success()
            && signed.stdout == Vec::from(format!("key {broken}\n"))
            && left.status.success()
            && left.stdout.is_empty()
            && checked.stdout.starts_with(b"checked 1 claim and 2 actions: "),
        "praxis work signs exit 1 for a machine that exits with the code 2, and the claim \
         has no work left: {made:?} {chosen:?} {worked:?} {signed:?} {left:?} {checked:?}"
    );

    let dir = store("praxis-boundary-claims");
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
        &["claim", "--key", "me", "3 + 3 = 6"],
        &["claim", "--key", "me", "4 is even"],
        &[
            "claim",
            "--key",
            "me",
            "--premise",
            "px-1",
            "--conclusion",
            "px-3",
        ],
        &["claim", "--key", "me", "5 = 5"],
    ]
    .map(|args| praxis(&dir, args));
    let unassigned = praxis(&dir, &["work"]);
    let yes = machine(&dir, "yes", "exit 0");
    let assigned = praxis(&dir, &["view", "assign", &yes, "*"]);
    let aimless = praxis(&dir, &["work"]);
    let aimed = praxis(&dir, &["view", "goal", "px-3"]);
    let needed = praxis(&dir, &["work"]);
    let done = praxis(&dir, &["work"]);
    let aside = praxis(&dir, &["view", "aside", "px-2"]);
    let skipped = praxis(&dir, &["work", "px-2"]);
    let asked = praxis(&dir, &["work", "px-2", "px-5", "px-1"]);
    let unrun = praxis(&dir, &["query", "--view", "yes", "(image accept px-2)"]);
    let uncounted = "proved, and the sign does not count in the named view default, which does \
                     not trust the machine's key";
    assert!(
        made.iter()
            .chain([&assigned, &aimed, &aside])
            .all(|ran| ran.status.success())
            && unassigned.status.success()
            && unassigned.stdout.is_empty()
            && aimless.stdout == b"nothing to work\n"
            && needed.stdout
                == Vec::from(
                    ["px-1", "px-3", "px-4"]
                        .map(|claim| format!("{claim} {yes:.8}: {uncounted}\n"))
                        .concat()
                )
            && done.stdout == b"nothing to work\n"
            && skipped.stdout == b"nothing to work\n"
            && asked.stdout == Vec::from(format!("px-5 {yes:.8}: {uncounted}\n"))
            && unrun.status.success()
            && unrun.stdout.is_empty(),
        "praxis work prints nothing in a named view with no assigned machine and has nothing \
         to work while the view has no goal; with a goal it runs the assigned machine once on \
         each claim that the goal needs, in the order of the claims, and says when the sign \
         does not count; with queries it works their answers together, runs no machine on a \
         claim set aside, and runs none again on a claim that the machine's key has signed: \
         {made:?} {unassigned:?} {assigned:?} {aimless:?} {aimed:?} {needed:?} {done:?} \
         {aside:?} {skipped:?} {asked:?} {unrun:?}"
    );

    let dir = store("praxis-boundary-query");
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
        &["claim", "--key", "me", "4 is even"],
        &[
            "claim",
            "--key",
            "me",
            "--premise",
            "px-1",
            "--conclusion",
            "px-2",
        ],
    ]
    .map(|args| praxis(&dir, args));
    let reader = machine(&dir, "reader", "exit 0");
    let premised = "(image (converse premise) *)";
    let chosen = [
        &["view", "assign", &reader, premised][..],
        &["view", "goal", "px-2"],
    ]
    .map(|args| praxis(&dir, args));
    let left = praxis(&dir, &["query", "work-left"]);
    let worked = praxis(&dir, &["work"]);
    let asked = praxis(&dir, &["work", "px-1", "px-2"]);
    let widened = praxis(&dir, &["view", "assign", &reader, "*"]);
    let rest = praxis(&dir, &["work"]);
    let removed = praxis(&dir, &["view", "assign", "--remove", &reader]);
    let unqueried = praxis(&dir, &["view", "assign", &reader]);
    assert!(
        made.iter()
            .chain(&chosen)
            .chain([&widened, &removed])
            .all(|ran| ran.status.success())
            && within(
                &chosen[0].stdout,
                &Vec::from(format!("assign {reader} {premised}\n"))
            ) == 1
            && left.stdout == Vec::from("px-3 [not accepted] {px-1} ⇒ px-2\n")
            && worked.stdout == Vec::from(format!("px-3 {reader:.8}: {uncounted}\n"))
            && asked.stdout == b"nothing to work\n"
            && within(&widened.stdout, &Vec::from(format!("assign {reader} *\n"))) == 1
            && within(&widened.stdout, b"assign ") == 1
            && rest.stdout
                == Vec::from(
                    ["px-1", "px-2"]
                        .map(|claim| format!("{claim} {reader:.8}: {uncounted}\n"))
                        .concat()
                )
            && within(&removed.stdout, b"assign ") == 0
            && unqueried.status.code().unwrap() == 1
            && unqueried.stdout.is_empty(),
        "praxis view assign writes the key's line with its query; the work left and praxis \
         work hold a machine to the needed claims that its query selects, so the machine is \
         not run on a needed statement outside its query, and praxis work given queries works \
         their answers within the machine's query; a second praxis view assign for the key \
         replaces its query, --remove takes the key and no query, and a key with no query is \
         refused: {made:?} {chosen:?} {left:?} {worked:?} {asked:?} {widened:?} {rest:?} \
         {removed:?} {unqueried:?}"
    );

    let dir = store("praxis-boundary-limit");
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
        &["claim", "--key", "me", "3 + 3 = 6"],
    ]
    .map(|args| praxis(&dir, args));
    let endless = machine(&dir, "endless", "while :; do sleep 1; done");
    let chosen = [
        &["view", "assign", &endless, "*"][..],
        &["view", "goal", "px-1"],
    ]
    .map(|args| praxis(&dir, args));
    let worked = praxis(&dir, &["work", "--limit", "1"]);
    let signed = praxis(&dir, &["query", "(image (union accept reject) px-1)"]);
    let left = praxis(&dir, &["query", "work-left"]);
    let checked = praxis(&dir, &["verify"]);
    let unread = praxis(&dir, &["work", "--limit", "soon"]);
    assert!(
        made.iter().chain(&chosen).all(|ran| ran.status.success())
            && worked.status.success()
            && worked.stdout
                == Vec::from(format!("px-1 {endless:.8}: no sign, the time limit\n"))
            && signed.status.success()
            && signed.stdout.is_empty()
            && left.stdout == b"px-1 [not accepted] 2 + 2 = 4\n"
            && checked.stdout.starts_with(b"checked 2 claims and 2 actions: ")
            && unread.status.code().unwrap() == 1
            && unread.stdout.is_empty()
            && unread
                .stderr
                .starts_with(b"praxis: --limit is no count of seconds: failed to parse 'soon': "),
        "praxis work --limit 1 ends a machine that never exits after one second and writes \
         nothing for the run, so the claim keeps that run in the work left; a limit that is \
         no count of seconds is refused: {made:?} {chosen:?} {worked:?} {signed:?} {left:?} \
         {checked:?} {unread:?}"
    );
}
