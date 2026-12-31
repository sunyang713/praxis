use std::path::Path;
use std::process::{Command, Output, Stdio};

fn union(numbers: &[usize]) -> String {
    numbers
        .iter()
        .skip(1)
        .fold(format!("px-{}", numbers[0]), |set, number| {
            format!("(union {set} px-{number})")
        })
}

#[test]
fn the_rules_of_inference_prove_one_use_of_one_rule_and_no_other_claim() {
    let machine =
        std::fs::canonicalize("../examples/schools/machines/rules-of-inference").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-rules-of-inference");
    std::fs::create_dir_all(&dir).unwrap();
    let exit = |name: &str, context: String| {
        std::fs::write(dir.join(name), context).unwrap();
        Command::new(&machine)
            .stdin(Stdio::from(std::fs::File::open(dir.join(name)).unwrap()))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .code()
            .unwrap()
    };
    let claimed = |premises: Vec<String>, conclusion: Vec<String>| -> String {
        premises
            .iter()
            .map(|text| ("premise", text))
            .chain(conclusion.iter().map(|text| ("conclusion", text)))
            .map(|(word, text)| format!("{word}{text}"))
            .collect()
    };
    let leeway = || " 28\nEvery free act is avoidable.".to_owned();
    let unavoidable = || " 31\nNo determined act is avoidable.".to_owned();
    let unfree = || " 26\nNo determined act is free.".to_owned();
    let control = || " 30\nEvery responsible act is free.".to_owned();
    let alternatives = || " 35\nEvery responsible act is avoidable.".to_owned();
    let stuck = || " 38\nSome responsible act is not avoidable.".to_owned();
    let narrow = || " 31\nSome free act is not avoidable.".to_owned();
    let shared = || {
        " 72\nIf every free act is avoidable, then every responsible act is avoidable."
            .to_owned()
    };
    let someone = || " 31\nSome actual act is responsible.".to_owned();
    let excused = || " 33\nNo determined act is responsible.".to_owned();
    let loose = || " 32\nSome free act is not determined.".to_owned();
    let alike = || {
        " 101\nIf the act of the ordinary case is responsible, then the act of the manipulation \
         case is responsible."
            .to_owned()
    };
    let ordinary = || " 44\nThe act of the ordinary case is responsible.".to_owned();
    let steered = || " 52\nThe act of the manipulation case is not responsible.".to_owned();
    let actual = || " 24\nSome actual act is free.".to_owned();
    let cased = || " 32\nNo determined case is avoidable.".to_owned();
    let uncased = || " 27\nNo determined case is free.".to_owned();
    assert_eq!(
        exit(
            "camestres",
            claimed(vec![leeway(), unavoidable()], vec![unfree()])
        ),
        0,
        "the rules prove a syllogism of two premises, Camestres"
    );
    assert_eq!(
        exit(
            "darii",
            claimed(vec![control(), someone()], vec![actual()])
        ),
        0,
        "the rules prove a syllogism of two premises, Darii"
    );
    assert_eq!(
        exit(
            "one-thing",
            claimed(
                vec![
                    " 39\nEvery self-governed act is responsible.".to_owned(),
                    " 46\nThe act of the ordinary case is self-governed.".to_owned()
                ],
                vec![ordinary()]
            )
        ),
        0,
        "the rules prove a syllogism whose minor term names one thing, Barbara"
    );
    assert_eq!(
        exit(
            "expository",
            claimed(
                vec![
                    " 45\nThe act of Frankfurt's case is not avoidable.".to_owned(),
                    " 43\nThe act of Frankfurt's case is responsible.".to_owned()
                ],
                vec![stuck()]
            )
        ),
        0,
        "the rules prove a syllogism whose middle term names one thing, Felapton"
    );
    assert_eq!(
        exit(
            "member",
            claimed(vec![excused(), control(), someone()], vec![loose()])
        ),
        0,
        "the rules prove Fesapo with a third premise that states a member of its middle term"
    );
    assert_eq!(
        exit(
            "another-kind",
            claimed(
                vec![" 29\nEvery free case is avoidable.".to_owned(), cased()],
                vec![uncased()]
            )
        ),
        0,
        "the rules prove a syllogism of a kind with another noun"
    );
    assert_eq!(
        exit(
            "conditional-proof",
            claimed(vec![control()], vec![shared()])
        ),
        0,
        "the rules prove a conditional sentence from the premise that gives its second part by \
         Barbara once its first part is added"
    );
    assert_eq!(
        exit(
            "hypothetical",
            claimed(
                vec![
                    " 62\nIf every actual act is determined, then no actual act is free."
                        .to_owned(),
                    " 60\nIf no actual act is free, then no actual act is responsible."
                        .to_owned()
                ],
                vec![
                    " 69\nIf every actual act is determined, then no actual act is responsible."
                        .to_owned()
                ]
            )
        ),
        0,
        "the rules prove a conditional sentence from two that share their middle sentence"
    );
    assert_eq!(
        exit(
            "ponens",
            claimed(vec![shared(), leeway()], vec![alternatives()])
        ),
        0,
        "the rules prove the second part of a conditional sentence from its first part"
    );
    assert_eq!(
        exit(
            "tollens",
            claimed(vec![shared(), stuck()], vec![narrow()])
        ),
        0,
        "the rules prove the denial of the first part of a conditional sentence from the denial \
         of its second part"
    );
    assert_eq!(
        exit(
            "tollens-of-one-thing",
            claimed(
                vec![alike(), steered()],
                vec![" 48\nThe act of the ordinary case is not responsible.".to_owned()]
            )
        ),
        0,
        "the rules prove modus tollens on sentences of one named thing"
    );
    assert_eq!(
        exit(
            "denial",
            claimed(
                vec![unfree(), " 28\nSome determined act is free.".to_owned()],
                Vec::new()
            )
        ),
        0,
        "the rules prove the NOT of a sentence with its denial"
    );
    assert_eq!(
        exit(
            "refused-conditional",
            claimed(vec![alike(), ordinary(), steered()], Vec::new())
        ),
        0,
        "the rules prove the NOT of a conditional sentence with its first part and the denial \
         of its second part"
    );
    assert_ne!(
        exit(
            "undistributed-middle",
            claimed(vec![leeway(), alternatives()], vec![control()])
        ),
        0,
        "the rules prove no syllogism of no mood"
    );
    assert_ne!(
        exit(
            "no-member",
            claimed(vec![excused(), control()], vec![loose()])
        ),
        0,
        "the rules prove no Fesapo without a premise that states a member of its middle term"
    );
    assert_ne!(
        exit(
            "idle-premise",
            claimed(vec![leeway(), unavoidable(), actual()], vec![unfree()])
        ),
        0,
        "the rules prove no syllogism with a premise that its mood does not use"
    );
    assert_ne!(
        exit(
            "idle-first-part",
            claimed(
                vec![leeway(), unavoidable()],
                vec![
                    " 59\nIf some actual act is free, then no determined act is free.".to_owned()
                ]
            )
        ),
        0,
        "the rules prove no conditional sentence whose first part its syllogism does not use"
    );
    assert_ne!(
        exit(
            "second-part-affirmed",
            claimed(vec![shared(), alternatives()], vec![leeway()])
        ),
        0,
        "the rules prove no first part of a conditional sentence from its second part"
    );
    assert_ne!(
        exit(
            "first-part-denied",
            claimed(vec![shared(), narrow()], vec![stuck()])
        ),
        0,
        "the rules prove no denial of the second part of a conditional sentence from the denial \
         of its first part"
    );
    assert_ne!(
        exit(
            "no-denial",
            claimed(vec![unfree(), actual()], Vec::new())
        ),
        0,
        "the rules prove no NOT of two sentences of which neither is the denial of the other"
    );
    assert_ne!(
        exit("one-sentence", claimed(vec![unfree()], Vec::new())),
        0,
        "the rules prove no NOT of one sentence"
    );
    assert_ne!(
        exit(
            "two-kinds",
            claimed(vec![leeway(), cased()], vec![uncased()])
        ),
        0,
        "the rules prove no claim whose sentences name two kinds"
    );
    assert_ne!(
        exit(
            "another-sentence",
            claimed(
                vec![leeway(), " 18\nSocrates is a man.".to_owned()],
                vec![unfree()]
            )
        ),
        0,
        "the rules prove no claim with a sentence of a form that they do not know"
    );
    assert_ne!(
        exit(
            "statement",
            "statement 26\nNo determined act is free.".to_owned()
        ),
        0,
        "the rules prove no statement without premises"
    );
    assert_eq!(
        std::fs::read(&machine).unwrap(),
        std::fs::read("../examples/schools-2/machines/rules-of-inference").unwrap(),
        "the second text has the same rules of inference, byte for byte"
    );
}

#[test]
fn each_file_claims_maps_a_debate_and_the_rules_of_inference_prove_each_step() {
    let target = std::fs::canonicalize("../target").unwrap();
    std::fs::create_dir_all(target.join("tmp")).unwrap();
    let release = target.join("release");
    let path = std::env::join_paths(
        std::iter::once(release.clone())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let praxis = release.join("praxis");
    let ran = |home: &Path, program: &Path, args: &[&str]| -> Output {
        Command::new(program)
            .args(args)
            .current_dir(home)
            .env("PATH", &path)
            .output()
            .unwrap()
    };
    let answer = |home: &Path, view: &str, query: &str| -> String {
        let read = ran(home, &praxis, &["query", "--view", view, query]);
        assert_eq!(
            read.status.code(),
            Some(0),
            "praxis query --view {view} {query}: {}",
            String::from_utf8(read.stderr).unwrap()
        );
        String::from_utf8(read.stdout).unwrap()
    };
    let apart = |home: &Path, view: &str, one: String, other: String| -> [String; 2] {
        [
            answer(home, view, &format!("(minus {one} {other})")),
            answer(home, view, &format!("(minus {other} {one})")),
        ]
    };
    let set = |home: &Path, view: &str, lines: &[&[&str]]| {
        lines.iter().for_each(|args| {
            let done = ran(
                home,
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
    let mapped = |folder: &str,
                  sentences: Vec<&str>,
                  contradicted: Vec<usize>,
                  schools: Vec<(&str, Vec<usize>, Vec<(usize, Vec<usize>)>)>| {
        let home = target.join("tmp").join(format!("praxis-{folder}-store"));
        match home.exists() {
            true => std::fs::remove_dir_all(&home).unwrap(),
            false => (),
        };
        assert_eq!(
            Command::new("cp")
                .arg("-R")
                .arg(format!("../examples/{folder}"))
                .arg(&home)
                .status()
                .unwrap()
                .code(),
            Some(0),
            "cp -R copies the example's folder"
        );
        let built = ran(&home, Path::new("sh"), &["claims"]);
        assert_eq!(
            built.status.code(),
            Some(0),
            "{folder}: sh claims: {}",
            String::from_utf8(built.stderr).unwrap()
        );
        let verified = ran(&home, &praxis, &["verify", "--store", "."]);
        assert_eq!(
            verified.status.code(),
            Some(0),
            "{folder}: praxis verify: {}",
            String::from_utf8(verified.stderr).unwrap()
        );
        set(&home, "nobody", &[&["name", "student", "the student"]]);
        assert_eq!(
            answer(&home, "nobody", "(minus * (image (converse premise) *))"),
            sentences
                .iter()
                .zip(1..)
                .map(|(text, number)| format!("px-{number} [not accepted] {text}\n"))
                .collect::<String>(),
            "{folder}: the store has these statements in this order, and a named view that \
             trusts no key accepts none of them"
        );
        assert_eq!(
            answer(&home, "default", "(minus * accepted)"),
            String::new(),
            "{folder}: the named view default, which trusts every school and the rules of \
             inference, accepts every statement, every step, and every NOT"
        );
        assert_eq!(
            apart(
                &home,
                "default",
                union(&contradicted),
                "contradiction".to_owned()
            ),
            [String::new(), String::new()],
            "{folder}: the named view default reads each NOT as a contradiction, and no other \
             statement is in one"
        );
        schools.iter().for_each(|(school, held, denied)| {
            set(&home, school, &[
                &["machine", "machines/rules-of-inference"][..],
                &["trust", "machines/rules-of-inference"],
                &["trust", school],
            ]);
            assert_eq!(
                apart(
                    &home,
                    school,
                    union(held),
                    "(intersect accepted (minus * (image (converse premise) *)))".to_owned()
                ),
                [String::new(), String::new()],
                "{folder}, {school}: a view that trusts the school and the rules of inference \
                 accepts the school's theses and what the proved steps conclude from them, and \
                 no other statement"
            );
            assert_eq!(
                answer(&home, school, "contradiction"),
                String::new(),
                "{folder}, {school}: that view reads no contradiction"
            );
            assert_eq!(
                apart(
                    &home,
                    school,
                    union(
                        &denied
                            .iter()
                            .map(|(thesis, _)| *thesis)
                            .collect::<Vec<usize>>()
                    ),
                    "(image (converse reject) (image reject *))".to_owned()
                ),
                [String::new(), String::new()],
                "{folder}, {school}: the school's key signed exit 1 on these theses and on no \
                 other claim, and the rules of inference signed exit 1 on no claim"
            );
            denied.iter().for_each(|(thesis, with)| {
                assert_eq!(
                    [
                        answer(&home, school, &format!("(minus {} accepted)", union(with))),
                        answer(&home, school, &format!("(intersect px-{thesis} accepted)"))
                    ],
                    [String::new(), String::new()],
                    "{folder}, {school}: that view accepts each other sentence of a NOT over \
                     px-{thesis}, which the school denies, and does not accept px-{thesis}"
                );
            });
        });
    };
    mapped(
        "schools",
        vec![
            "Every responsible act is free.",
            "Every determined act is pre-settled.",
            "No pre-settled act is avoidable.",
            "Some determined act is avoidable.",
            "Every free act is avoidable.",
            "The act of Frankfurt's case is not avoidable.",
            "The act of Frankfurt's case is responsible.",
            "No pre-settled act is self-sourced.",
            "Every free act is self-sourced.",
            "Every free act is folk-free.",
            "Every folk-free act is self-sourced.",
            "Every self-sourced act is agent-caused.",
            "No actual act is agent-caused.",
            "Every self-governed act is responsible.",
            "The act of the ordinary case is self-governed.",
            "The act of the ordinary case is determined.",
            "Some actual act is self-governed.",
            "The act of the manipulation case is not responsible.",
            "If the act of the ordinary case is responsible, then the act of the manipulation \
             case is responsible.",
            "Every actual act is determined.",
            "Some actual act is responsible.",
            "Every free act is agent-settled.",
            "Every agent-settled act is determined.",
            "If no pre-settled act is avoidable, then no determined act is avoidable.",
            "No determined act is avoidable.",
            "Some pre-settled act is avoidable.",
            "No determined act is free.",
            "No determined act is responsible.",
            "If every free act is avoidable, then every responsible act is avoidable.",
            "Every responsible act is avoidable.",
            "Some responsible act is not avoidable.",
            "Some free act is not avoidable.",
            "The act of Frankfurt's case is not responsible.",
            "No determined act is self-sourced.",
            "If every free act is self-sourced, then no determined act is free.",
            "Some free act is not self-sourced.",
            "If every folk-free act is self-sourced, then every free act is self-sourced.",
            "Some folk-free act is not self-sourced.",
            "The act of the ordinary case is responsible.",
            "Some determined act is responsible.",
            "Some determined act is free.",
            "Some actual act is free.",
            "The act of the ordinary case is not responsible.",
            "Some self-governed act is not responsible.",
            "If every actual act is determined, then no actual act is free.",
            "If no actual act is free, then no actual act is responsible.",
            "If every actual act is determined, then no actual act is responsible.",
            "No actual act is free.",
            "No actual act is responsible.",
            "Some actual act is not determined.",
            "Every free act is agent-caused.",
            "If no actual act is agent-caused, then no actual act is free.",
            "Some actual act is agent-caused.",
            "No actual act is self-sourced.",
            "No actual act is folk-free.",
            "Some free act is not folk-free.",
            "Some free act is not determined.",
            "If every agent-settled act is determined, then every free act is determined.",
            "Every free act is determined.",
            "Some agent-settled act is not determined.",
        ],
        vec![
            3, 4, 5, 7, 9, 10, 11, 13, 14, 18, 19, 20, 21, 23, 25, 26, 27, 28, 30, 31, 32, 33,
            36, 38, 39, 40, 41, 42, 43, 44, 48, 49, 50, 53, 56, 57, 59, 60,
        ],
        vec![
            (
                "hard-determinist",
                vec![
                    1, 2, 3, 5, 6, 15, 18, 19, 20, 24, 25, 27, 28, 29, 30, 33, 43, 44, 45, 46,
                    47, 48, 49,
                ],
                vec![
                    (4, vec![25]),
                    (7, vec![33]),
                    (14, vec![44]),
                    (21, vec![49]),
                ],
            ),
            (
                "libertarian",
                vec![
                    1, 2, 3, 5, 6, 8, 9, 10, 11, 12, 15, 18, 19, 21, 22, 24, 25, 27, 28, 29, 30,
                    33, 34, 35, 37, 42, 43, 44, 45, 46, 47, 50, 51, 52, 53, 57, 58, 60,
                ],
                vec![
                    (4, vec![25]),
                    (7, vec![33]),
                    (13, vec![53]),
                    (14, vec![44]),
                    (20, vec![50]),
                    (23, vec![60]),
                ],
            ),
            (
                "compatibilist",
                vec![
                    1, 2, 4, 6, 7, 8, 10, 14, 15, 16, 17, 18, 21, 22, 23, 24, 26, 29, 31, 32, 34,
                    35, 36, 37, 38, 39, 40, 41, 42, 46, 58, 59,
                ],
                vec![
                    (3, vec![26]),
                    (5, vec![32]),
                    (9, vec![36]),
                    (11, vec![38]),
                    (19, vec![39, 18]),
                ],
            ),
            (
                "hard-incompatibilist",
                vec![
                    1, 2, 6, 7, 8, 9, 12, 13, 15, 18, 19, 24, 27, 28, 29, 31, 32, 34, 35, 43, 44,
                    45, 46, 47, 48, 49, 51, 52, 54,
                ],
                vec![(5, vec![32]), (14, vec![44]), (21, vec![49])],
            ),
            (
                "revisionist",
                vec![
                    1, 6, 7, 11, 12, 13, 14, 15, 16, 17, 18, 21, 29, 31, 32, 36, 39, 40, 41, 42,
                    46, 54, 55, 56,
                ],
                vec![
                    (5, vec![32]),
                    (9, vec![36]),
                    (10, vec![56]),
                    (19, vec![39, 18]),
                ],
            ),
        ],
    );
    mapped(
        "schools-2",
        vec![
            "The case of the transplant is not organism-preserving.",
            "The case of the transplant is identity-preserving.",
            "Every identity-preserving case is organism-preserving.",
            "The case of the fetus is organism-preserving.",
            "The case of the fetus is not mind-preserving.",
            "Every organism-preserving case is identity-preserving.",
            "Every identity-preserving case is mind-preserving.",
            "The case of Lefty is mind-preserving.",
            "The case of Lefty is branching.",
            "No branching case is identity-preserving.",
            "Every mind-preserving case is value-preserving.",
            "Every value-preserving case is identity-preserving.",
            "Some identity-preserving case is not organism-preserving.",
            "The case of the transplant is not identity-preserving.",
            "The case of the fetus is identity-preserving.",
            "Some identity-preserving case is not mind-preserving.",
            "The case of the fetus is not identity-preserving.",
            "Some organism-preserving case is not identity-preserving.",
            "The case of Lefty is not identity-preserving.",
            "If every mind-preserving case is value-preserving, then the case of Lefty is \
             value-preserving.",
            "The case of Lefty is value-preserving.",
            "Some value-preserving case is not identity-preserving.",
            "The case of Lefty is not value-preserving.",
            "Some mind-preserving case is not value-preserving.",
        ],
        vec![2, 3, 6, 7, 11, 12, 13, 14, 15, 16, 17, 18, 21, 22, 23, 24],
        vec![
            (
                "psychological",
                vec![1, 2, 4, 5, 7, 8, 9, 10, 12, 13, 17, 18, 19, 20, 23, 24],
                vec![(3, vec![13]), (6, vec![18]), (11, vec![24])],
            ),
            (
                "animalist",
                vec![1, 3, 4, 5, 6, 14, 15, 16],
                vec![(2, vec![14]), (7, vec![16])],
            ),
            (
                "reductionist",
                vec![1, 2, 4, 5, 7, 8, 9, 10, 11, 13, 17, 18, 19, 20, 21, 22],
                vec![(3, vec![13]), (6, vec![18]), (12, vec![22])],
            ),
        ],
    );
}
