use std::process::Command;

const FRAME: &str = " 38\nThe drone's frame is the 5-inch frame.";
const SMALL: &str = " 44\nThe drone's battery is the 4S 1500 mAh pack.";
const PART: &str = " 30\nThe 5-inch frame weighs 110 g.";
const OWN: &str = " 31\nThe drone's frame weighs 110 g.";
const PAIR: &str = " 98\nThe 2004 1700 kV motor with the 5-inch tri-blade propeller gives 450 g \
                    of thrust at full throttle.";
const PUSH: &str = " 85\nEach of the drone's motors with its propeller gives 450 g of thrust at \
                    full throttle.";
const ARMS: &str = " 29\nThe drone's frame has 4 arms.";
const FULL: &str = " 34\nThe drone's full thrust is 1800 g.";
const MOTOR: &str = " 39\nEach of the drone's motors weighs 25 g.";
const BLADE: &str = " 42\nEach of the drone's propellers weighs 4 g.";
const CAMERA: &str = " 31\nThe drone's camera weighs 32 g.";
const FIRST: &str = " 63\nThe mass budget comes to 226 g after the motors and propellers.";
const UP: &str = " 33\nThe drone's all-up mass is 480 g.";
const LIFT: &str = " 81\nEach of the drone's motors with its propeller lifts 5 g for each watt \
                    in a hover.";
const HOVER: &str = " 25\nThe drone hovers on 96 W.";
const USABLE: &str = " 28\nThe drone flies on 17.76 Wh.";
const WORK: &str = " 39\nThe drone flies on 1065.6 watt-minutes.";
const SLOW: &str = " 33\nThe drone flies for 11.1 minutes.";
const FAST: &str = " 34\nThe drone flies for 13.32 minutes.";
const ASKED: &str = " 50\nThe client asks for at least 12 minutes of flight.";
const THRUST: &str = " 93\nThe drone's full thrust is the thrust of one motor with its \
                      propeller times the frame's arms.";
const EACH: &str = " 89\nOne motor with its propeller weighs the mass of the motor plus the \
                    mass of the propeller.";
const MASS: &str = " 236\nThe drone's all-up mass is the sum of its mass budget: the mass of \
                    its frame, then of its motors and propellers, of its flight controller, of \
                    its camera, of its payload, and of its battery, each added in that order to \
                    the sum before it.";
const TIME: &str = " 111\nThe drone's flight time in minutes is the watt-minutes that it flies \
                    on divided by the watts that it hovers on.";
const GOAL: &str = " 66\nThe drone flies for at least the minutes that the client asks for.";
const SHORT: &str = " 67\nThe drone flies for less than the minutes that the client asks for.";
const OVER: &str = " 83\nThe battery's full voltage is more than the voltage for which the \
                    motors are rated.";

#[test]
fn the_rules_of_the_handbook_prove_one_use_of_one_rule_and_no_other_claim() {
    let machine =
        std::fs::canonicalize("../examples/drone/machines/rules-of-the-handbook").unwrap();
    let scratch = std::path::Path::new("../target/tmp/praxis-drone-rules");
    std::fs::create_dir_all(scratch).unwrap();
    let proves = |name: &str, context: String| {
        let file = scratch.join(name);
        std::fs::write(&file, context).unwrap();
        Command::new(&machine)
            .stdin(std::fs::File::open(&file).unwrap())
            .output()
            .unwrap()
            .status
            .success()
    };
    let claim = |premises: &[&str], conclusion: &[&str]| {
        premises
            .iter()
            .map(|text| format!("premise{text}"))
            .chain(conclusion.iter().map(|text| format!("conclusion{text}")))
            .collect::<String>()
    };
    let proved: [(&str, &[&str], &[&str], &str); 17] = [
        (
            "figure-of-a-slot",
            &[FRAME, PART],
            &[OWN],
            "a figure of a part and the choice of the part give the figure of the drone's slot",
        ),
        (
            "figure-of-each-motor-with-its-propeller",
            &[
                " 46\nThe drone's motors are the 2004 1700 kV motor.",
                " 58\nThe drone's propellers are the 5-inch tri-blade propeller.",
                PAIR,
            ],
            &[PUSH],
            "a figure of a motor with a propeller and the two choices give the figure of each \
             of the drone's motors with its propeller",
        ),
        (
            "product",
            &[THRUST, PUSH, ARMS],
            &[FULL],
            "the rule of the full thrust and its two figures give their product",
        ),
        (
            "sum",
            &[EACH, MOTOR, BLADE],
            &[" 58\nEach of the drone's motors with its propeller weighs 29 g."],
            "the rule of one motor with its propeller and the two masses give their sum",
        ),
        (
            "first-sum-of-the-budget",
            &[
                MASS,
                OWN,
                " 46\nThe drone's motors and propellers weigh 116 g.",
            ],
            &[FIRST],
            "the rule of the mass budget and its first two figures give the first sum",
        ),
        (
            "next-sum-of-the-budget",
            &[
                MASS,
                " 59\nThe mass budget comes to 244 g after the flight controller.",
                CAMERA,
            ],
            &[" 48\nThe mass budget comes to 276 g after the camera."],
            "the rule of the mass budget, a sum, and the next figure give the next sum",
        ),
        (
            "last-sum-of-the-budget",
            &[
                MASS,
                " 49\nThe mass budget comes to 305 g after the payload.",
                " 33\nThe drone's battery weighs 175 g.",
            ],
            &[UP],
            "the rule of the mass budget, its last sum, and the battery give the all-up mass",
        ),
        (
            "quotient",
            &[
                " 123\nThe drone's power in a hover is its all-up mass divided by the grams \
                 that one motor with its propeller lifts for each watt.",
                UP,
                LIFT,
            ],
            &[HOVER],
            "the rule of the power in a hover and its two figures give their quotient",
        ),
        (
            "percent",
            &[
                " 67\nThe drone flies on 80 percent of the energy that its battery holds.",
                " 34\nThe drone's battery holds 22.2 Wh.",
            ],
            &[USABLE],
            "the rule of the energy and the battery's energy give 80 percent of it",
        ),
        (
            "watt-minutes",
            &[" 31\nA watt-hour is 60 watt-minutes.", USABLE],
            &[WORK],
            "the rule of the watt-hour and the energy give the watt-minutes",
        ),
        (
            "flight-time",
            &[TIME, WORK, HOVER],
            &[SLOW],
            "the rule of the flight time and its two figures give their quotient",
        ),
        (
            "thrust-asked",
            &[
                " 78\nThe client asks for a full thrust of at least 2 times the drone's all-up \
                 mass.",
                UP,
            ],
            &[" 52\nThe client asks for a full thrust of at least 960 g."],
            "the client's multiple and the all-up mass give the thrust that the client asks for",
        ),
        (
            "goal",
            &[FAST, ASKED],
            &[GOAL],
            "a flight time of at least the minutes asked for gives the goal",
        ),
        (
            "denial",
            &[SLOW, ASKED],
            &[SHORT],
            "a flight time under the minutes asked for gives the denial of the goal",
        ),
        (
            "two-values",
            &[UP, " 33\nThe drone's all-up mass is 520 g."],
            &[],
            "two values of one figure cannot both be true",
        ),
        (
            "two-parts",
            &[SMALL, " 44\nThe drone's battery is the 6S 1300 mAh pack."],
            &[],
            "two choices of different parts for one slot cannot both be true",
        ),
        (
            "goal-and-denial",
            &[
                " 81\nThe battery's full voltage is at most the voltage for which the motors \
                 are rated.",
                OVER,
            ],
            &[],
            "a goal and its denial cannot both be true",
        ),
    ];
    proved.iter().for_each(|(name, premises, conclusion, said)| {
        assert!(
            proves(name, claim(premises, conclusion)),
            "the rules prove that {said}"
        );
    });
    let unproved: [(&str, &[&str], &[&str], &str); 12] = [
        (
            "figure-of-another-slot",
            &[SMALL, PART],
            &[OWN],
            "figure of a slot from a figure of a part that the choice does not name",
        ),
        (
            "wrong-sum",
            &[EACH, MOTOR, BLADE],
            &[" 58\nEach of the drone's motors with its propeller weighs 30 g."],
            "sum that the two figures do not have",
        ),
        (
            "sum-out-of-order",
            &[MASS, FIRST, CAMERA],
            &[" 48\nThe mass budget comes to 258 g after the camera."],
            "sum of the budget that leaves a figure of the list out",
        ),
        (
            "two-steps-at-once",
            &[THRUST, PAIR, ARMS],
            &[FULL],
            "product from a figure of a part, which is two uses of a rule",
        ),
        (
            "rule-of-another-figure",
            &[TIME, UP, LIFT],
            &[HOVER],
            "quotient under a rule that names other figures",
        ),
        (
            "goal-not-met",
            &[SLOW, ASKED],
            &[GOAL],
            "goal from a flight time under the minutes asked for",
        ),
        (
            "denial-of-a-goal-met",
            &[FAST, ASKED],
            &[SHORT],
            "denial from a flight time of at least the minutes asked for",
        ),
        (
            "one-value-twice",
            &[UP, " 35\nThe drone's all-up mass is 480.0 g."],
            &[],
            "NOT of two statements of one value",
        ),
        (
            "two-figures",
            &[UP, FULL],
            &[],
            "NOT of two different figures",
        ),
        (
            "two-slots",
            &[FRAME, SMALL],
            &[],
            "NOT of the choices of two slots",
        ),
        (
            "denial-of-another-goal",
            &[GOAL, OVER],
            &[],
            "NOT of a goal and the denial of another goal",
        ),
        (
            "another-sentence",
            &[FRAME, " 18\nSocrates is a man."],
            &[OWN],
            "claim with a sentence of a form that they do not know",
        ),
    ];
    unproved.iter().for_each(|(name, premises, conclusion, said)| {
        assert!(
            !proves(name, claim(premises, conclusion)),
            "the rules prove no {said}"
        );
    });
    assert!(
        !proves("statement", format!("statement{UP}")),
        "the rules prove no statement without premises"
    );
}

#[test]
fn the_second_drone_has_the_rules_of_the_first() {
    assert_eq!(
        std::fs::read("../examples/drone/machines/rules-of-the-handbook").unwrap(),
        std::fs::read("../examples/drone-2/machines/rules-of-the-handbook").unwrap(),
        "the two folders have one text of the rules of the handbook"
    );
}

#[test]
fn the_files_claims_build_the_two_drones_and_the_rules_prove_each_step() {
    let tmp = std::fs::canonicalize("..")
        .unwrap()
        .join("target")
        .join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let bin = tmp.with_file_name("release");
    let praxis = bin.join("praxis");
    let ran = |example: &str, program: &std::path::Path, args: &[&str]| {
        Command::new(program)
            .args(args)
            .current_dir(tmp.join(format!("praxis-{example}-store")))
            .env(
                "PATH",
                std::env::join_paths(
                    [bin.clone()]
                        .into_iter()
                        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
                )
                .unwrap(),
            )
            .output()
            .unwrap()
    };
    let answer = |example: &str, view: &str, query: &str| {
        let read = ran(example, &praxis, &["query", "--view", view, query]);
        match read.status.success() {
            true => String::from_utf8(read.stdout).unwrap(),
            false => panic!(
                "praxis query --view {view} {query} in {example}: {}",
                String::from_utf8_lossy(&read.stderr)
            ),
        }
    };
    [
        ("drone", "(match \"full thrust is 1640 g\")", [
            "text=\"Step 306 of 306\"",
            "text=\"11.1 min\"",
        ], [
            "px-206 [not accepted] The drone's full thrust is 1640 g.\n",
            "px-46 [not accepted] The drone flies for at least the minutes that the client asks \
             for.\n",
            "px-48 [not accepted] The battery's full voltage is at most the voltage for which \
             the motors are rated.\n",
        ]),
        ("drone-2", "(match \"flies for 32.8 minutes\")", [
            "text=\"Step 382 of 382\"",
            "text=\"29.6 min\"",
        ], [
            "px-252 [not accepted] The drone flies for 32.8 minutes.\n",
            "px-47 [not accepted] The drone flies for at least the minutes that the client asks \
             for.\n",
            "px-51 [not accepted] The propellers are at most as wide as the largest propeller \
             that the frame takes.\n",
        ]),
    ]
    .iter()
    .for_each(|(example, last, [step, time], lines)| {
        let home = tmp.join(format!("praxis-{example}-store"));
        let cleared = Command::new("rm").arg("-rf").arg(&home).status().unwrap();
        let copied = Command::new("cp")
            .arg("-R")
            .arg(format!("../examples/{example}"))
            .arg(&home)
            .status()
            .unwrap();
        let built = ran(example, std::path::Path::new("sh"), &["claims"]);
        assert!(
            cleared.success() && copied.success() && built.status.success(),
            "rm -rf, cp -R, and sh claims in {example}: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        assert_eq!(
            [
                answer(
                    example,
                    "default",
                    "(minus (minus * (image (converse premise) *)) (union (image premise *) \
                     (image conclusion *)))"
                ),
                answer(example, "default", "(minus (image (converse premise) *) accepted)"),
                answer(example, "default", "contradiction"),
                answer(example, "second", "contradiction"),
                answer(example, "default", "(minus (match \"flies for less than\") accepted)")
            ],
            [
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new()
            ],
            "in {example}, each statement is a premise or a conclusion of some claim, the named \
             view default accepts each claim with premises, neither named view reads a \
             contradiction, and the named view default accepts that the drone flies for less \
             than the minutes asked for"
        );
        assert_eq!(
            [
                answer(example, "default", last),
                answer(example, "default", "(minus goals accepted)"),
                answer(example, "second", "(minus goals accepted)")
            ],
            *lines,
            "in {example}, the last statement has its number, and each named view accepts each \
             of its six goals but one"
        );
        let drawn = ran(
            example,
            &bin.with_file_name("pages").join("examples-wui"),
            &["--scene", "view=airframe"],
        );
        assert_eq!(
            drawn.status.code(),
            Some(0),
            "examples-wui --scene view=airframe in {example}: {}",
            String::from_utf8_lossy(&drawn.stderr)
        );
        assert_eq!(
            [
                "· airframe",
                *step,
                *time,
                "text=\"§ thrust\"",
                "text=\"§ propeller\""
            ]
            .map(|part| {
                let sought = Vec::from(part);
                drawn
                    .stdout
                    .windows(sought.len())
                    .any(|window| window == sought.as_slice())
            }),
            [true, true, true, true, true],
            "in {example}, the built program draws the airframe at the end of the log: the \
             page's name, the position, a flight time, a rule of the handbook, and the goal of \
             the propellers"
        );
    });
    let set = |args: &[&str]| {
        assert!(
            ran(
                "drone",
                &praxis,
                &[&["view"][..], &args[..1], &["--view", "both"], &args[1..]].concat(),
            )
            .status
            .success(),
            "praxis view {args:?} in the view both"
        );
    };
    [
        &["machine", "machines/rules-of-the-handbook"][..],
        &["trust", "machines/rules-of-the-handbook"],
        &["trust", "suppliers", "client", "engineer", "lead", "second"],
    ]
    .iter()
    .for_each(|args| set(args));
    assert_eq!(
        [
            answer(
                "drone",
                "both",
                "(minus (match \"The drone's battery is the\") contradiction)"
            ),
            answer(
                "drone",
                "both",
                "(minus (union (match \"all-up mass is 480 g\") (match \"all-up mass is 520 \
                 g\")) contradiction)"
            ),
            answer(
                "drone",
                "both",
                "(intersect (match \"of thrust at full throttle\") contradiction)"
            )
        ],
        [String::new(), String::new(), String::new()],
        "a view that trusts both designers reads the two choices of the battery and the two \
         all-up masses in a contradiction, and no figure of the thrust"
    );
    set(&["trust", "bench"]);
    assert_eq!(
        answer(
            "drone",
            "both",
            "(minus (match \"of thrust at full throttle\") contradiction)"
        ),
        String::new(),
        "with the bench test trusted as well, the four figures of the thrust of a motor with \
         its propeller are in a contradiction"
    );
}
