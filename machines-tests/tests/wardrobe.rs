use std::path::Path;
use std::process::Command;

#[test]
fn the_rules_prove_one_use_of_one_rule_and_the_two_files_claims_dress_each_week() {
    let target = std::fs::canonicalize("../target").unwrap();
    let root = target.join("tmp").join("praxis-wardrobe");
    let copy = Command::new("sh")
        .args([
            "-c",
            "rm -rf \"$1\" && mkdir -p \"$1\" && cp -R ../examples/wardrobe \
             ../examples/wardrobe-2 \"$1\"",
            "sh",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(
        copy.status.code(),
        Some(0),
        "sh copies the folders of the two wardrobes: {}",
        String::from_utf8(copy.stderr).unwrap()
    );
    let exit = |name: &str, premises: &[&str], conclusion: &[&str]| {
        let record = |word: &str, text: &str| {
            std::fs::write(root.join("sentence"), text).unwrap();
            format!(
                "{word} {}\n{text}",
                std::fs::metadata(root.join("sentence")).unwrap().len()
            )
        };
        std::fs::write(
            root.join(name),
            premises
                .iter()
                .map(|text| record("premise", text))
                .chain(conclusion.iter().map(|text| record("conclusion", text)))
                .collect::<String>(),
        )
        .unwrap();
        Command::new("sh")
            .args(["-c", "exec \"$1\" < \"$2\"", "sh"])
            .arg(root.join("wardrobe/machines/rules-of-the-wardrobe"))
            .arg(root.join(name))
            .output()
            .unwrap()
            .status
            .code()
    };
    let none: &[&str] = &[];
    let cold = [
        "On Monday 15 March 2027 the warmth of the top and of the legwear, with the temperature \
         at 8:00 and at 20:00, comes to at least 12, and to at least 15 when the wind blows at \
         30 km/h or more.",
        "At 8:00 on Monday 15 March 2027 the temperature is 7 degrees Celsius.",
        "At 20:00 on Monday 15 March 2027 the temperature is 8 degrees Celsius.",
        "On Monday 15 March 2027 the wind blows at 10 km/h.",
    ];
    let wash = [
        "Until the laundry is done, the blue shirt is in the wash and cannot be worn.",
        "The wearer does the laundry on the evening of Wednesday 17 March 2027.",
    ];
    let board = [
        "On Tuesday 16 March 2027 the top, the legwear and the footwear each have formality 3 \
         at a formal appointment, and the top and the footwear each have formality 0 for sport.",
        "On Tuesday 16 March 2027 at 10:00 the wearer meets the board of the credit union, a \
         formal appointment.",
    ];
    let run = [
        "On Thursday 18 March 2027 the top, the legwear and the footwear each have formality 3 \
         at a formal appointment, and the top and the footwear each have formality 0 for sport.",
        "On Thursday 18 March 2027 at 7:00 the wearer runs 8 km along the canal, which is sport.",
    ];
    let least = "On Monday 15 March 2027 the top and the legwear have a warmth of at least 5 \
                 together.";
    let jeans = "On Monday 15 March 2027 the wearer's legwear is the blue jeans.";
    let denim = "The warmth of the blue jeans is 2.";
    let enough = "On Monday 15 March 2027 the wearer is warm enough.";
    let legs = "On Friday 19 March 2027 the wearer's legwear is one of the grey trousers, the \
                black jeans, the blue jeans or the khaki chinos.";
    let trousers = "On Friday 19 March 2027 the wearer's legwear is not the grey trousers.";
    let supposed = [
        "If on Friday 19 March 2027 the wearer's top is the white shirt, the wearer's legwear is \
         not the blue jeans.",
        "If on Friday 19 March 2027 the wearer's top is the white shirt, the wearer's legwear is \
         not the khaki chinos.",
    ];
    let shirt = "On Friday 19 March 2027 the wearer's top is not the white shirt.";
    let shoes = "On Monday 15 March 2027 the wearer's footwear is one of the brogues, the boots \
                 or the trainers.";
    let brogues = "On Monday 15 March 2027 the wearer's footwear is not the brogues.";
    let boots = "On Monday 15 March 2027 the wearer's footwear is the boots.";
    let morning = "At 8:00 on Wednesday 17 March 2027 the temperature is 7 degrees Celsius.";
    let green = "On Wednesday 17 March 2027 the wearer's top is the green jumper.";
    let cases: [(&str, &[&str], &[&str], Option<i32>); 31] = [
        ("least", &cold[..], &[least][..], Some(0)),
        (
            "least-of-another-sum",
            &cold[..],
            &["On Monday 15 March 2027 the top and the legwear have a warmth of at least 4 \
               together."][..],
            Some(1),
        ),
        (
            "most-in-the-sun",
            &[
                "On Thursday 18 March 2027 the warmth of the top and of the legwear, with the \
                 temperature at 12:00 and at 16:00, comes to at most 22, and to at most 19 when \
                 the sun shines for 6 hours or more.",
                "At 12:00 on Thursday 18 March 2027 the temperature is 14 degrees Celsius.",
                "At 16:00 on Thursday 18 March 2027 the temperature is 16 degrees Celsius.",
                "On Thursday 18 March 2027 the sun shines for 6 hours.",
            ][..],
            &["On Thursday 18 March 2027 the top and the legwear have a warmth of at most 3 \
               together."][..],
            Some(0),
        ),
        (
            "wish",
            &[
                "On Wednesday 17 March 2027 the wearer wants the green jumper as the top.",
                "On Wednesday 17 March 2027 the wearer wears what the wearer wants.",
            ][..],
            &[green][..],
            Some(0),
        ),
        (
            "wash",
            &wash[..],
            &["On Tuesday 16 March 2027 the wearer's top is not the blue shirt."][..],
            Some(0),
        ),
        (
            "wash-after-the-laundry",
            &wash[..],
            &["On Saturday 20 March 2027 the wearer's top is not the blue shirt."][..],
            Some(1),
        ),
        (
            "formal",
            &[board[0], board[1], "The formality of the navy jumper is 2."][..],
            &["On Tuesday 16 March 2027 the wearer's top is not the navy jumper."][..],
            Some(0),
        ),
        (
            "formal-enough",
            &[board[0], board[1], "The formality of the white shirt is 3."][..],
            &["On Tuesday 16 March 2027 the wearer's top is not the white shirt."][..],
            Some(1),
        ),
        (
            "sport",
            &[run[0], run[1], "The formality of the brogues is 3."][..],
            &["On Thursday 18 March 2027 the wearer's footwear is not the brogues."][..],
            Some(0),
        ),
        (
            "sport-and-legwear",
            &[run[0], run[1], "The formality of the black jeans is 1."][..],
            &["On Thursday 18 March 2027 the wearer's legwear is not the black jeans."][..],
            Some(1),
        ),
        (
            "rain",
            &[
                "On Monday 15 March 2027 the footwear keeps water out if 2 mm of rain or more \
                 falls or the wearer has an appointment outdoors.",
                "On Monday 15 March 2027, 2 mm of rain falls.",
                "Water gets into the brogues.",
            ][..],
            &[brogues][..],
            Some(0),
        ),
        (
            "outdoors",
            &[
                "On Sunday 21 March 2027 the footwear keeps water out if 2 mm of rain or more \
                 falls or the wearer has an appointment outdoors.",
                "On Sunday 21 March 2027 at 11:00 the wearer walks 15 km over the moor, an \
                 appointment outdoors.",
                "Water gets into the trainers.",
            ][..],
            &["On Sunday 21 March 2027 the wearer's footwear is not the trainers."][..],
            Some(0),
        ),
        (
            "worn-twice",
            &[
                "No top and no legwear is worn on both Monday 15 March 2027 and Tuesday 16 March \
                 2027 unless the laundry is done between them.",
                wash[1],
                "On Tuesday 16 March 2027 the wearer's top is the white shirt.",
            ][..],
            &["On Monday 15 March 2027 the wearer's top is not the white shirt."][..],
            Some(0),
        ),
        (
            "worn-twice-across-the-laundry",
            &[
                "No top and no legwear is worn on both Wednesday 17 March 2027 and Thursday 18 \
                 March 2027 unless the laundry is done between them.",
                wash[1],
                green,
            ][..],
            &["On Thursday 18 March 2027 the wearer's top is not the green jumper."][..],
            Some(1),
        ),
        (
            "rest",
            &[
                "No footwear is worn on both Tuesday 16 March 2027 and Wednesday 17 March 2027.",
                "On Tuesday 16 March 2027 the wearer's footwear is the brogues.",
            ][..],
            &["On Wednesday 17 March 2027 the wearer's footwear is not the brogues."][..],
            Some(0),
        ),
        (
            "colours",
            &[
                "The wearer does not wear brown with black on one day.",
                boots,
                "The colour of the boots is brown.",
                "The colour of the black jeans is black.",
            ][..],
            &["On Monday 15 March 2027 the wearer's legwear is not the black jeans."][..],
            Some(0),
        ),
        (
            "too-warm-alone",
            &[
                "On Wednesday 17 March 2027 the top and the legwear have a warmth of at most 2 \
                 together.",
                "The warmth of the navy jumper is 4.",
            ][..],
            &["On Wednesday 17 March 2027 the wearer's top is not the navy jumper."][..],
            Some(0),
        ),
        (
            "too-cold-with",
            &[least, jeans, denim, "The warmth of the grey tee is 1."][..],
            &["On Monday 15 March 2027 the wearer's top is not the grey tee."][..],
            Some(0),
        ),
        (
            "warm-enough-with",
            &[least, jeans, denim, "The warmth of the navy jumper is 4."][..],
            &["On Monday 15 March 2027 the wearer's top is not the navy jumper."][..],
            Some(1),
        ),
        (
            "supposed",
            &[
                "On Friday 19 March 2027 the top and the legwear have a warmth of at least 6 \
                 together.",
                "The warmth of the white shirt is 2.",
                denim,
            ][..],
            &[supposed[0]][..],
            Some(0),
        ),
        (
            "nothing-left",
            &[
                legs,
                trousers,
                "On Friday 19 March 2027 the wearer's legwear is not the black jeans.",
                supposed[0],
                supposed[1],
            ][..],
            &[shirt][..],
            Some(0),
        ),
        (
            "one-garment-not-denied",
            &[legs, trousers, supposed[0], supposed[1]][..],
            &[shirt][..],
            Some(1),
        ),
        (
            "the-one-left",
            &[
                shoes,
                brogues,
                "On Monday 15 March 2027 the wearer's footwear is not the trainers.",
            ][..],
            &[boots][..],
            Some(0),
        ),
        ("two-left", &[shoes, brogues][..], &[boots][..], Some(1)),
        (
            "warm-enough",
            &[
                least,
                "On Monday 15 March 2027 the wearer's top is the navy jumper.",
                jeans,
                "The warmth of the navy jumper is 4.",
                denim,
            ][..],
            &[enough][..],
            Some(0),
        ),
        (
            "too-cold",
            &[
                least,
                "On Monday 15 March 2027 the wearer's top is the grey tee.",
                jeans,
                "The warmth of the grey tee is 1.",
                denim,
            ][..],
            &[enough][..],
            Some(1),
        ),
        (
            "two-readings",
            &[
                morning,
                "At 8:00 on Wednesday 17 March 2027 the temperature is 10 degrees Celsius.",
            ][..],
            none,
            Some(0),
        ),
        (
            "two-hours",
            &[
                morning,
                "At 12:00 on Wednesday 17 March 2027 the temperature is 9 degrees Celsius.",
            ][..],
            none,
            Some(1),
        ),
        (
            "worn-and-not-worn",
            &[
                green,
                "On Wednesday 17 March 2027 the wearer's top is not the green jumper.",
            ][..],
            none,
            Some(0),
        ),
        (
            "statement-alone",
            none,
            &["Water gets into the brogues."][..],
            Some(1),
        ),
        (
            "another-sentence",
            &["The boots keep water out.", morning][..],
            none,
            Some(1),
        ),
    ];
    cases.iter().for_each(|(name, premises, conclusion, wanted)| {
        assert_eq!(
            exit(name, premises, conclusion),
            *wanted,
            "the exit of the rules of the wardrobe on the claim {name}"
        );
    });
    let ran = |home: &Path, program: &Path, args: &[&str]| {
        Command::new(program)
            .args(args)
            .current_dir(home)
            .env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(target.join("release"))
                        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
                )
                .unwrap(),
            )
            .output()
            .unwrap()
    };
    let answer = |home: &Path, view: &[&str], query: &str| {
        let read = ran(
            home,
            &target.join("release").join("praxis"),
            &[&["query"][..], view, &[query]].concat(),
        );
        assert_eq!(
            read.status.code(),
            Some(0),
            "praxis query {query}: {}",
            String::from_utf8(read.stderr).unwrap()
        );
        String::from_utf8(read.stdout).unwrap()
    };
    let built = |home: &Path| {
        let made = ran(home, Path::new("sh"), &["claims"]);
        let said = String::from_utf8(made.stderr).unwrap();
        assert_eq!(made.status.code(), Some(0), "sh claims: {said}");
        assert_eq!(
            [
                answer(
                    home,
                    &[],
                    "(minus (minus * (image (converse premise) *)) (union (image premise *) \
                     (image conclusion *)))"
                ),
                answer(home, &[], "(minus (image (converse premise) *) accepted)")
            ],
            [String::new(), String::new()],
            "each statement of the store is a premise or the conclusion of a claim, and the \
             named view default accepts each claim with premises: {said}"
        );
        said
    };
    let dressed = |home: &Path, view: &[&str], pieces: &[(&str, &str, &str)], said: &str| {
        let worn = pieces
            .iter()
            .fold("(minus * *)".to_owned(), |set, (day, place, garment)| {
                format!("(union {set} (match \"On {day} the wearer's {place} is {garment}.\"))")
            });
        assert_eq!(
            [
                answer(home, view, &format!("(minus {worn} accepted)")),
                answer(
                    home,
                    view,
                    &format!(
                        "(minus (minus (intersect accepted (match \"the wearer's\") (match \" is \
                         the \")) (match \"If on\")) {worn})"
                    )
                )
            ],
            [String::new(), String::new()],
            "the view {view:?} accepts these {} pieces of the outfits and no other: {said}",
            pieces.len()
        );
    };
    let home = root.join("wardrobe");
    let festival = root.join("wardrobe-2");
    let (said, summer) = std::thread::scope(|scope| {
        let second = scope.spawn(|| built(&festival));
        (built(&home), second.join().unwrap())
    });
    let week = [
        ("Monday 15 March 2027", "top", "the navy jumper"),
        ("Monday 15 March 2027", "legwear", "the blue jeans"),
        ("Monday 15 March 2027", "footwear", "the boots"),
        ("Tuesday 16 March 2027", "top", "the white shirt"),
        ("Tuesday 16 March 2027", "legwear", "the grey trousers"),
        ("Tuesday 16 March 2027", "footwear", "the brogues"),
        ("Wednesday 17 March 2027", "top", "the green jumper"),
        ("Wednesday 17 March 2027", "legwear", "the khaki chinos"),
        ("Wednesday 17 March 2027", "footwear", "the boots"),
        ("Thursday 18 March 2027", "top", "the grey tee"),
        ("Thursday 18 March 2027", "legwear", "the black jeans"),
        ("Thursday 18 March 2027", "footwear", "the trainers"),
        ("Friday 19 March 2027", "top", "the navy jumper"),
        ("Friday 19 March 2027", "legwear", "the blue jeans"),
        ("Friday 19 March 2027", "footwear", "the boots"),
        ("Saturday 20 March 2027", "top", "the blue shirt"),
        ("Saturday 20 March 2027", "legwear", "the grey trousers"),
        ("Saturday 20 March 2027", "footwear", "the brogues"),
        ("Sunday 21 March 2027", "top", "the green jumper"),
        ("Sunday 21 March 2027", "legwear", "the khaki chinos"),
        ("Sunday 21 March 2027", "footwear", "the boots"),
    ];
    dressed(&home, &["--view", "airport"], &week, &said);
    dressed(
        &home,
        &[],
        &[&week[..], &[("Wednesday 17 March 2027", "top", "the grey tee")]].concat(),
        &said,
    );
    let wish = "(union (match \"On Wednesday 17 March 2027 the wearer's top is the green \
                jumper.\") (match \"On Wednesday 17 March 2027 the wearer's top is not the green \
                jumper.\"))";
    assert_eq!(
        [
            answer(&home, &["--view", "airport"], "contradiction"),
            answer(
                &home,
                &["--view", "harbour"],
                &format!("(minus contradiction {wish})")
            ),
            answer(
                &home,
                &["--view", "harbour"],
                &format!("(minus {wish} contradiction)")
            ),
            answer(
                &home,
                &[],
                "(minus contradiction (match \"Wednesday 17 March 2027\"))"
            ),
        ],
        [String::new(), String::new(), String::new(), String::new()],
        "the view of the airport station reads no contradiction, the view of the harbour office \
         reads one, of the wished green jumper and its denial, and each contradiction of the \
         view default is about Wednesday: {said}"
    );
    [
        (
            none,
            "(minus (match \"On Sunday 21 March 2027 the wearer's top is the white shirt.\") \
             accepted)",
        ),
        (
            &["--view", "harbour"][..],
            "(intersect accepted (match \"On Wednesday 17 March 2027 the wearer's top is the grey \
             tee.\"))",
        ),
        (
            none,
            "(intersect accepted (match \"If on Friday 19 March 2027 the wearer's top is the \
             white shirt, the wearer's legwear is not the blue jeans.\"))",
        ),
    ]
    .iter()
    .for_each(|(view, query)| {
        assert_ne!(
            answer(&home, view, query),
            String::new(),
            "the store holds Sunday's first top, the white shirt, which the view default no \
             longer accepts; the view of the harbour office accepts the grey tee on Wednesday; \
             and the view default accepts a sentence of the form \"If ..., ...\" about Friday: \
             {said}"
        );
    });
    dressed(
        &festival,
        &[],
        &[
            ("Monday 12 July 2027", "top", "the polo shirt"),
            ("Monday 12 July 2027", "legwear", "the jeans"),
            ("Monday 12 July 2027", "footwear", "the espadrilles"),
            ("Tuesday 13 July 2027", "top", "the running vest"),
            ("Tuesday 13 July 2027", "legwear", "the running shorts"),
            ("Tuesday 13 July 2027", "footwear", "the trail shoes"),
            ("Wednesday 14 July 2027", "top", "the cotton jumper"),
            ("Wednesday 14 July 2027", "legwear", "the chinos"),
            ("Wednesday 14 July 2027", "footwear", "the espadrilles"),
            ("Thursday 15 July 2027", "top", "the linen shirt"),
            ("Thursday 15 July 2027", "legwear", "the linen trousers"),
            ("Thursday 15 July 2027", "footwear", "the loafers"),
            ("Friday 16 July 2027", "top", "the cotton jumper"),
            ("Friday 16 July 2027", "legwear", "the chinos"),
            ("Friday 16 July 2027", "footwear", "the trail shoes"),
            ("Saturday 17 July 2027", "top", "the silk shirt"),
            ("Saturday 17 July 2027", "legwear", "the linen trousers"),
            ("Saturday 17 July 2027", "footwear", "the loafers"),
            ("Sunday 18 July 2027", "top", "the running vest"),
            ("Sunday 18 July 2027", "legwear", "the running shorts"),
            ("Sunday 18 July 2027", "footwear", "the trail shoes"),
        ],
        &summer,
    );
    assert_eq!(
        answer(&festival, &[], "contradiction"),
        String::new(),
        "the named view default of the second wardrobe reads no contradiction: {summer}"
    );
}
