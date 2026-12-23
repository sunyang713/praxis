use std::process::{Command, Output, Stdio};

#[test]
fn a_limit_counts_a_trusted_key_within_the_actions_that_it_names_and_nowhere_else() {
    let target = std::fs::canonicalize("../target").unwrap();
    let dir = target.join("tmp").join("praxis-limit");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| -> Output {
        Command::new(target.join("release").join("praxis"))
            .args(args)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let digits = |ran: &Output, count: usize| -> String {
        String::from_utf8(ran.stdout.iter().take(count).copied().collect()).unwrap()
    };
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let made = [
        &["init"][..],
        &["key", "writer"],
        &["key", "old"],
        &["claim", "--key", "writer", "The fleet has 10 nodes"],
        &["claim", "--key", "writer", "Each node has 4 disks"],
        &["claim", "--key", "writer", "The fleet has 40 disks"],
    ]
    .map(praxis);
    let old = digits(&praxis(&["key", "--public", "old"]), 64);
    let signs = ["px-1", "px-2", "px-3"].map(|claim| praxis(&["sign", "--key", "old", claim, "0"]));
    let [first, second, third] = signs.each_ref().map(|sign| digits(sign, 64));
    let short = digits(&signs[1], 8);
    let absent: String = std::iter::repeat_n('f', 64).collect();
    let file = dir.join(".praxis/views/default");
    let accepted = || praxis(&["query", "accepted"]).stdout;
    let scene = || praxis(&["wui", "--scene", "q=accepted"]);
    let kept = || std::fs::read(&file).unwrap();
    let one = b"px-1 [accepted] The fleet has 10 nodes\n".to_vec();
    let two = b"px-2 [accepted] Each node has 4 disks\n".to_vec();
    let three = b"px-3 [accepted] The fleet has 40 disks\n".to_vec();
    let earlier = [one.clone(), two.clone()].concat();
    let every = [one.clone(), two, three].concat();

    let trusted = praxis(&["view", "trust", &old]);
    let whole = scene();
    assert!(
        made.iter()
            .chain(&signs)
            .chain([&trusted, &whole])
            .all(|ran| ran.status.success())
            && within(&whole.stdout, b"3 in the answer at this position") == 1
            && accepted() == every
            && kept() == Vec::from(format!("trust {old}\n")),
        "a key with no limit counts in every sign: {made:?} {signs:?} {trusted:?} {whole:?}"
    );

    let limited = praxis(&["view", "trust", "--to", &second, &old]);
    let narrowed = scene();
    assert!(
        limited.status.success()
            && limited.stdout == Vec::from(format!("trust {old}\nto {old} {second}\n"))
            && kept() == limited.stdout
            && accepted() == earlier
            && narrowed.status.success()
            && within(&narrowed.stdout, b"2 in the answer at this position") == 1,
        "a key limited to an action counts for that action and for the actions that it lists, \
         so the claim accepted through an earlier sign stays accepted and the claim accepted \
         only through a later sign does not, on the command line and in the scene that the \
         browser draws: {limited:?} {narrowed:?}"
    );

    let both = praxis(&["view", "trust", "--to", &first, "--to", &short, &old]);
    assert!(
        both.status.success()
            && accepted() == earlier
            && [
                Vec::from(format!("trust {old}\nto {old} {first}\nto {old} {second}\n")),
                Vec::from(format!("trust {old}\nto {old} {second}\nto {old} {first}\n")),
            ]
            .contains(&kept()),
        "--to given twice writes one line for each action, each named by its id or by the \
         first digits of its id: {both:?}"
    );

    let last = praxis(&["view", "trust", "--to", &third, &old]);
    let same = scene();
    assert!(
        last.status.success()
            && kept() == Vec::from(format!("trust {old}\nto {old} {third}\n"))
            && accepted() == every
            && same.status.success()
            && within(&same.stdout, b"3 in the answer at this position") == 1,
        "a limit to the key's last sign replaces the limit that the file had and counts every \
         sign beneath it: {last:?} {same:?}"
    );

    std::fs::write(
        &file,
        format!("trust {old}\nto {old} {first}\nto {old} {absent}\n"),
    )
    .unwrap();
    let beside = accepted();
    std::fs::write(&file, format!("trust {old}\nto {old} {absent}\n")).unwrap();
    let nothing = praxis(&["query", "accepted"]);
    assert!(
        beside == one && nothing.status.success() && nothing.stdout.is_empty(),
        "two limit lines for one key count what lies beneath either, and a named action that \
         the store lacks puts nothing within the limit, so a limit of that action alone counts \
         the key for nothing: {beside:?} {nothing:?}"
    );

    std::fs::write(&file, format!("to {old} {first}\n")).unwrap();
    let refused = praxis(&["query", "accepted"]);
    assert!(
        refused.status.code().unwrap() == 1
            && refused.stdout.is_empty()
            && within(&refused.stderr, b"no `trust` line") == 1,
        "a file with a limit line and no trust line for its key is refused: {refused:?}"
    );

    std::fs::write(&file, format!("trust {old}\nto {old} {first}\n")).unwrap();
    let removing = praxis(&["view", "trust", "--remove", "--to", &first, &old]);
    let unknown = praxis(&["view", "trust", "--to", &absent, &old]);
    assert!(
        [&removing, &unknown]
            .iter()
            .all(|ran| ran.status.code().unwrap() == 1 && ran.stdout.is_empty())
            && kept() == Vec::from(format!("trust {old}\nto {old} {first}\n"))
            && accepted() == one,
        "--to beside --remove, and --to with an action that the store lacks, change nothing: \
         {removing:?} {unknown:?}"
    );

    let again = praxis(&["view", "trust", &old]);
    assert!(
        again.status.success()
            && kept() == Vec::from(format!("trust {old}\n"))
            && accepted() == every,
        "trusting the key again without --to removes its limit and restores every sign: \
         {again:?}"
    );

    let relimited = praxis(&["view", "trust", "--to", &first, &old]);
    let removed = praxis(&["view", "trust", "--remove", &old]);
    assert!(
        relimited.status.success()
            && removed.status.success()
            && kept().is_empty()
            && accepted().is_empty(),
        "removing a key's trust removes its limit lines: {relimited:?} {removed:?}"
    );
}
