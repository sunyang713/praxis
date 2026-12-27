use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn writing_a_claim_signs_exit_0_on_it_and_a_write_without_a_key_is_refused() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-sign-judgement");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let key = |name: &str| -> String {
        std::fs::read(dir.join(".praxis/keys").join(name))
            .unwrap()
            .into_iter()
            .skip(32)
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let made = [&["init"][..], &["key", "me"], &["key", "judge"]].map(praxis);
    let keyless = [
        praxis(&["claim", "2 + 2 = 4"]),
        praxis(&["claim", "--key", "nobody", "2 + 2 = 4"]),
    ];
    let wrote = [
        praxis(&["claim", "--key", "me", "2 + 2 = 4"]),
        praxis(&["claim", "--key", "me", "5 + 5 = 11"]),
        praxis(&["claim", "--key", "me", "2 + 2 = 4"]),
    ];
    let unsigned = praxis(&["sign", "px-1", "0"]);
    let unread = praxis(&["query", "accepted"]);
    let trusted = [
        praxis(&["view", "trust", "--view", "writer", &key("me")]),
        praxis(&["view", "trust", &key("judge")]),
    ];
    let written = praxis(&["query", "--view", "writer", "accepted"]);
    let judged = [
        praxis(&["sign", "--key", "judge", "px-1", "0"]),
        praxis(&["sign", "--key", "judge", "px-2", "1"]),
    ];
    let accepted = praxis(&["query", "accepted"]);
    let rejected = praxis(&["query", "(image reject px-2)"]);
    let again = praxis(&["sign", "--key", "judge", "px-1", "1"]);
    let actions = rusqlite::Connection::open(dir.join(".praxis/praxis.db"))
        .unwrap()
        .query_row("SELECT count(*) FROM action", [], |row| {
            Ok(row.get_unwrap::<usize, i64>(0))
        })
        .unwrap();
    assert!(
        keyless.iter().chain([&unsigned]).all(|refused| {
            refused.status.code().unwrap() == 1
                && refused.stdout.is_empty()
                && !refused.stderr.is_empty()
        }) && keyless[0]
            .stderr
            .starts_with(b"praxis: no private key signs this write")
            && wrote.iter().all(|claimed| claimed.status.success())
            && wrote[0].stdout == wrote[2].stdout
            && unread.status.success()
            && unread.stdout.is_empty()
            && written.stdout == b"px-1 [accepted] 2 + 2 = 4\npx-2 [accepted] 5 + 5 = 11\n"
            && judged
                .iter()
                .all(|signed| signed.status.success() && signed.stdout.len() == 65)
            && accepted.stdout == b"px-1 [accepted] 2 + 2 = 4\n"
            && rejected.stdout == Vec::from(format!("key {}\n", key("judge")))
            && again.status.code().unwrap() == 1
            && again.stdout.is_empty()
            && actions == 4,
        "a claim and a sign with no key, or with a key that the store's folder lacks, are \
         refused; writing a claim signs exit 0 on it, so a view that trusts the writer's key \
         accepts it, and writing it again under that key adds no action; a judgement of exit \
         0 accepts in a view that trusts the judge's key, one of exit 1 rejects, and the \
         store refuses a second sign of one key on one claim: {made:?} {keyless:?} {wrote:?} \
         {unsigned:?} {trusted:?} {written:?} {judged:?} {accepted:?} {rejected:?} {again:?}"
    );
}

#[test]
fn work_signs_each_run_with_its_machines_key_and_refuses_what_the_stores_folder_lacks() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-work");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
        &["claim", "--key", "me", "3 + 3 = 6"],
    ]
    .map(praxis);
    let machine = |name: &str, exit: u8| -> (String, String) {
        let file = dir.join(name);
        std::fs::write(
            &file,
            format!("#!/bin/sh\necho 'the run of {name}' >&2\nexit {exit}\n"),
        )
        .unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        let line = praxis(&["view", "machine", "--view", name, name]).stdout;
        (
            String::from_utf8(line.iter().skip(8).take(64).copied().collect()).unwrap(),
            String::from_utf8(line.iter().skip(73).take(64).copied().collect()).unwrap(),
        )
    };
    let ((yes, yes_hash), (no, _), (other, _)) =
        (machine("yes", 0), machine("no", 1), machine("other", 77));
    let unassignable = praxis(&["view", "assign", &yes, "*"]);
    let chosen = [
        &["view", "machine", "yes"][..],
        &["view", "machine", "no"],
        &["view", "machine", "other"],
        &["view", "trust", &yes, &no, &other],
        &["view", "assign", &yes, "*"],
        &["view", "assign", &no, "*"],
        &["view", "goal", "px-1"],
    ]
    .map(praxis);
    let keyed = praxis(&["work", "--key", "me"]);
    let worked = praxis(&["work"]);
    let contested = praxis(&["query", "contested"]);
    let accepts = praxis(&["query", "(image accept px-1)"]);
    let rejects = praxis(&["query", "(image reject px-1)"]);
    let done = praxis(&["work"]);
    let assigned = praxis(&["view", "assign", &other, "*"]);
    let coded = praxis(&["work"]);
    let both = praxis(&["query", "(image reject px-1)"]);
    let needed = praxis(&["view", "goal", "px-2"]);
    let private = dir.join(".praxis/keys").join(&yes_hash);
    let kept = dir.join(".praxis/machines").join(&yes_hash);
    let (pair, bytes) = (
        std::fs::read(&private).unwrap(),
        std::fs::read(&kept).unwrap(),
    );
    std::fs::remove_file(&private).unwrap();
    let keyless = praxis(&["work"]);
    std::fs::write(&private, &pair).unwrap();
    std::fs::remove_file(&kept).unwrap();
    let programless = praxis(&["work"]);
    let unsigned = praxis(&["query", "(image (union accept reject) px-2)"]);
    std::fs::write(&kept, &bytes).unwrap();
    std::fs::set_permissions(&kept, std::fs::Permissions::from_mode(0o555)).unwrap();
    let restored = praxis(&["work"]);
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    assert!(
        unassignable.status.code().unwrap() == 1
            && unassignable.stdout.is_empty()
            && keyed.status.code().unwrap() == 1
            && keyed.stdout.is_empty()
            && worked.status.success()
            && within(&worked.stdout, b": proved\n") == 1
            && within(&worked.stdout, b": not proved\n") == 1
            && within(&worked.stderr, b"the run of yes\n") == 1
            && within(&worked.stderr, b"the run of no\n") == 1
            && contested.stdout == b"px-1 [accepted, contested] 2 + 2 = 4\n"
            && accepts.stdout == Vec::from(format!("key {yes}\n"))
            && rejects.stdout == Vec::from(format!("key {no}\n"))
            && done.stdout == b"nothing to work\n"
            && assigned.status.success()
            && coded.stdout.ends_with(b": not proved\n")
            && within(&coded.stdout, b"\n") == 1
            && both.stdout == Vec::from(format!("key {no}\nkey {other}\n"))
            && needed.status.success()
            && keyless.status.code().unwrap() == 1
            && keyless.stdout.is_empty()
            && within(&keyless.stderr, b"lacks the private key of the machine whose key is") == 1
            && within(&keyless.stderr, &Vec::from(yes.clone())) == 1
            && programless.status.code().unwrap() == 1
            && programless.stdout.is_empty()
            && within(&programless.stderr, b"lacks the program of the machine whose key is") == 1
            && within(&programless.stderr, &Vec::from(yes.clone())) == 1
            && unsigned.stdout.is_empty()
            && restored.status.success()
            && within(&restored.stdout, b"\n") == 3,
        "view assign refuses a key with no machine line, and work takes no --key; work runs \
         each assigned machine and signs its exit with that machine's key, so exits 0 and 1 \
         of two trusted keys contest the claim and the exit code 77 is signed as exit 1; work \
         refuses to run \
         when the store's folder lacks a machine's private key or program, names it, and \
         signs nothing: {made:?} {chosen:?} {unassignable:?} {keyed:?} {worked:?} \
         {contested:?} {accepts:?} {rejects:?} {done:?} {coded:?} {both:?} \
         {keyless:?} {programless:?} {unsigned:?} {restored:?}"
    );
}

#[test]
fn the_goals_need_a_not_of_needed_premises_that_an_untrusted_key_wrote() {
    let target = std::fs::canonicalize("../target").unwrap();
    let dir = target.join("tmp/praxis-needed-not");
    let praxis = |args: &[&str]| {
        Command::new(target.join("release/praxis"))
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let made = [
        &["init"][..],
        &["key", "me"],
        &["key", "stranger"],
        &["claim", "--key", "me", "It rains"],
        &["claim", "--key", "me", "The street is wet"],
        &[
            "claim",
            "--key",
            "me",
            "--premise",
            "px-1",
            "--conclusion",
            "px-2",
        ],
        &[
            "claim",
            "--key",
            "stranger",
            "--premise",
            "px-1",
            "--premise",
            "px-2",
        ],
        &["claim", "--key", "me", "The sun shines"],
        &[
            "claim",
            "--key",
            "stranger",
            "--premise",
            "px-1",
            "--premise",
            "px-5",
        ],
    ]
    .map(praxis);
    std::fs::write(dir.join("yes"), "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(dir.join("yes"), std::fs::Permissions::from_mode(0o700)).unwrap();
    let [me, yes] = [
        (0, &["key", "--public", "me"][..]),
        (8, &["view", "machine", "yes"]),
    ]
    .map(|(before, args)| {
        String::from_utf8(
            praxis(args)
                .stdout
                .iter()
                .skip(before)
                .take(64)
                .copied()
                .collect(),
        )
        .unwrap()
    });
    let chosen = [
        &["view", "trust", &me][..],
        &["view", "assign", &yes, "*"],
        &["view", "goal", "px-2"],
    ]
    .map(praxis);
    let within = |found: &[u8], sought: &[u8]| -> usize {
        found
            .windows(sought.len())
            .filter(|window| *window == sought)
            .count()
    };
    let needed = praxis(&["query", "needed"]);
    let left = praxis(&["query", "work-left"]);
    let worked = praxis(&["work"]);
    let apart = praxis(&["query", "contradiction"]);
    let trusted = praxis(&["view", "trust", &yes]);
    let together = praxis(&["query", "contradiction"]);
    let proved = praxis(&["query", "(image accept px-4)"]);
    let unworked = praxis(&["query", "(image accept px-6)"]);
    let done = praxis(&["work"]);
    assert!(
        made.iter()
            .chain(&chosen)
            .chain([&trusted])
            .all(|ran| ran.status.success())
            && [&needed, &left].iter().all(|listed| {
                listed.status.success()
                    && within(&listed.stdout, b"\n") == 4
                    && within(&listed.stdout, b"\npx-4 ") == 1
                    && within(&listed.stdout, b"px-5") == 0
                    && within(&listed.stdout, b"px-6") == 0
            })
            && worked.status.success()
            && within(&worked.stdout, b": proved, and the sign does not count") == 4
            && within(&worked.stdout, b"\n") == 4
            && apart.status.success()
            && apart.stdout.is_empty()
            && within(&together.stdout, b"\n") == 2
            && together.stdout.starts_with(b"px-1 ")
            && within(&together.stdout, b"\npx-2 ") == 1
            && proved.stdout == Vec::from(format!("key {yes}\n"))
            && unworked.stdout.is_empty()
            && done.stdout == b"nothing to work\n",
        "the goals need a NOT whose premises they all need, though a key that the view does \
         not trust wrote it, and not a NOT with a premise that they do not need; the NOT is \
         work left, the assigned machine runs on it, and its proof makes a contradiction only \
         once the view trusts the machine's key: {made:?} {chosen:?} {needed:?} {left:?} \
         {worked:?} {apart:?} {trusted:?} {together:?} {proved:?} {unworked:?} {done:?}"
    );
}

#[test]
fn context_prints_the_bytes_that_a_machine_reads_on_standard_input_under_work() {
    let program = std::fs::canonicalize("../target/release/praxis").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-context");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let praxis = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let read = dir.join("read");
    let copies = dir.join("copies");
    std::fs::write(
        &copies,
        format!("#!/bin/sh\ncat >'{}'\nexit 0\n", read.display()),
    )
    .unwrap();
    std::fs::set_permissions(&copies, std::fs::Permissions::from_mode(0o700)).unwrap();
    let made = [
        &["init"][..],
        &["key", "me"],
        &["claim", "--key", "me", "2 + 2 = 4"],
        &["claim", "--key", "me", "4 is even,\nand 4 is a square"],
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
    .map(praxis);
    let added = praxis(&["view", "machine", "copies"]).stdout;
    let assigned = praxis(&[
        "view",
        "assign",
        &String::from_utf8(added.iter().skip(8).take(64).copied().collect()).unwrap(),
        "*",
    ]);
    let read_under_work = ["px-1", "px-3"].map(|claim| {
        let worked = praxis(&["work", claim]);
        (
            worked.status.success(),
            std::fs::read(&read).unwrap(),
            praxis(&["context", claim]),
        )
    });
    assert!(
        assigned.status.success()
            && read_under_work.iter().all(|(worked, bytes, context)| {
                *worked && context.status.success() && context.stdout == *bytes
            })
            && read_under_work[0].1 == b"statement 9\n2 + 2 = 4"
            && read_under_work[1].1
                == b"premise 9\n2 + 2 = 4conclusion 28\n4 is even,\nand 4 is a square",
        "praxis context prints the bytes that the machine read: {made:?} {assigned:?} \
         {read_under_work:?}"
    );
}
