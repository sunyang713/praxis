use std::process::Command;

#[test]
fn the_file_claims_seats_the_ten_guests_and_the_rules_prove_each_link() {
    let target = std::fs::canonicalize("../target").unwrap();
    let home = target.join("tmp").join("praxis-wedding-store");
    match home.exists() {
        true => std::fs::remove_dir_all(&home).unwrap(),
        false => (),
    };
    std::fs::create_dir_all(target.join("tmp")).unwrap();
    assert_eq!(
        Command::new("cp")
            .arg("-R")
            .arg("../examples/wedding")
            .arg(&home)
            .status()
            .unwrap()
            .code(),
        Some(0),
        "cp -R copies the example's folder"
    );
    let release = target.join("release");
    let path = std::env::join_paths(
        std::iter::once(release.clone())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let ran = |program: &std::path::Path, args: &[&str]| {
        Command::new(program)
            .args(args)
            .current_dir(&home)
            .env("PATH", &path)
            .output()
            .unwrap()
    };
    let built = ran(std::path::Path::new("sh"), &["claims"]);
    assert_eq!(
        built.status.code(),
        Some(0),
        "sh claims: {}",
        String::from_utf8(built.stderr).unwrap()
    );
    let praxis = release.join("praxis");
    let answer = |query: &str| String::from_utf8(ran(&praxis, &["query", query]).stdout).unwrap();
    let listed = |claims: &[(usize, &str)]| {
        claims
            .iter()
            .map(|(number, text)| format!("px-{number} [not accepted] {text}\n"))
            .collect::<String>()
    };
    let text = [
        (1, "Seat 1 is beside seat 2."),
        (2, "Seat 2 is beside seat 3."),
        (3, "Seat 3 is beside seat 4."),
        (4, "Seat 4 is beside seat 5."),
        (5, "Seat 5 is beside seat 6."),
        (6, "Seat 6 is beside seat 7."),
        (7, "Seat 7 is beside seat 8."),
        (8, "Seat 8 is beside seat 9."),
        (9, "Seat 9 is beside seat 10."),
        (10, "Seat 10 is beside seat 1."),
        (11, "Ada is a guest."),
        (12, "Ben is a guest."),
        (13, "Carl is a guest."),
        (14, "Dan is a guest."),
        (15, "Eve is a guest."),
        (16, "Fay is a guest."),
        (17, "Gus is a guest."),
        (18, "Hal is a guest."),
        (19, "Ivy is a guest."),
        (20, "Jo is a guest."),
        (21, "Ada is to sit beside Ben."),
        (22, "Ada is to sit beside Eve."),
        (23, "Fay is to sit beside Gus."),
        (24, "Dan is to sit beside Hal."),
        (25, "Ben and Carl are not to sit side by side."),
        (26, "Carl and Dan are not to sit side by side."),
        (27, "Carl and Ivy are not to sit side by side."),
        (28, "Carl and Dan have no quarrel."),
        (30, "Ada sits in seat 1."),
        (31, "Ben sits in seat 2."),
        (32, "Eve sits in seat 10."),
        (34, "Carl sits in seat 3."),
        (36, "Carl sits in seat 4."),
        (37, "Dan sits in seat 3."),
        (39, "Dan sits in seat 5."),
        (41, "Dan sits in seat 6."),
        (42, "Fay sits in seat 3."),
        (43, "Gus sits in seat 4."),
        (46, "Fay sits in seat 5."),
        (47, "Gus sits in seat 6."),
        (50, "Fay sits in seat 7."),
        (51, "Hal sits in seat 5."),
        (53, "Gus sits in seat 8."),
        (55, "Ivy sits in seat 3."),
        (57, "Ivy sits in seat 9."),
        (58, "Jo sits in seat 3."),
    ];
    assert_eq!(
        answer("(minus * (image (converse premise) *))"),
        listed(&text),
        "the store has 46 statements among its 58 claims, 18 of them placings, and the named \
         view default accepts none of them"
    );
    assert_eq!(
        answer("(minus (image (converse premise) *) accepted)"),
        String::new(),
        "the named view default accepts each claim with premises"
    );
    let set = |view: &str, lines: &[&[&str]]| {
        lines.iter().for_each(|args| {
            let done = ran(
                &praxis,
                &[&["view"][..], &args[..1], &["--view", view], &args[1..]].concat(),
            );
            assert_eq!(
                done.status.code(),
                Some(0),
                "praxis view {args:?}: {}",
                String::from_utf8(done.stderr).unwrap()
            );
        })
    };
    let reader = |query: &str| {
        let read = ran(&praxis, &["query", "--view", "reader", query]);
        assert_eq!(
            read.status.code(),
            Some(0),
            "praxis query --view reader {query}: {}",
            String::from_utf8(read.stderr).unwrap()
        );
        String::from_utf8(read.stdout).unwrap()
    };
    let table = [31, 32, 36, 41, 50, 51, 53, 57, 58]
        .iter()
        .fold(String::from("px-30"), |set, number| {
            format!("(union {set} px-{number})")
        });
    set("reader", &[
        &["machine", "machines/rules-of-the-table"][..],
        &["trust", "machines/rules-of-the-table"],
        &["trust", "bride", "groom", "mother"],
    ]);
    assert_eq!(
        reader(&format!("(minus {table} accepted)")),
        String::new(),
        "a view that trusts the bride, the groom, the mother and the rules of the table accepts \
         the ten placings of the finished table: the seven that the bride's key signed and the \
         three that a wish forces"
    );
    assert_eq!(
        reader(&format!(
            "(minus (intersect (match \"sits in seat\") accepted (minus * (image (converse \
             premise) *))) {table})"
        )),
        String::new(),
        "that view accepts no other placing, so no refuted placing is accepted"
    );
    assert_eq!(
        reader("contradiction"),
        String::new(),
        "that view reads no contradiction"
    );
    set("reader", &[&["trust", "uncle"]]);
    assert_eq!(
        [
            reader("(minus (union px-26 px-28) contradiction)"),
            reader("(minus contradiction (union px-26 px-28))")
        ],
        [String::new(), String::new()],
        "with the uncle trusted as well, the view reads one contradiction, of the feud px-26 \
         and its denial px-28"
    );
    set("uncle", &[
        &["machine", "machines/rules-of-the-table"][..],
        &["trust", "machines/rules-of-the-table"],
        &[
            "assign",
            "machines/rules-of-the-table",
            "(image (converse premise) *)",
        ],
        &["aside", "px-26"],
    ]);
    let again = ran(
        &home.join("strategy.py"),
        &["--key", "planner", "--view", "uncle"],
    );
    assert_eq!(
        again.status.code(),
        Some(0),
        "strategy.py --view uncle: {}",
        String::from_utf8(again.stderr).unwrap()
    );
    assert_eq!(
        answer("(minus * (image (converse premise) *))"),
        listed(
            &[
                &text[..],
                &[(59, "Hal sits in seat 4."), (62, "Hal sits in seat 6.")]
            ]
            .concat()
        ),
        "in a named view that sets the feud px-26 aside, the strategy seats Dan in seat 5 and \
         writes two placings more, Hal in seat 4, which it refutes, and Hal in seat 6"
    );
}
