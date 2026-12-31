use std::process::{Command, Stdio};

const PYTHAGORAS: &str = " 232\nOn the map of the Fenmore district, the square of the straight \
                          distance in km between two places is the sum of two squares: of the km \
                          that one place is east or west of the other, and of the km that it is \
                          north or south of the other.";

const REACH: &str = " 131\nA van can reach a place when the straight distance from where the van \
                     is to the place is less than the range that the van has left.";

const SPEED: &str = " 46\nA van drives 30 km an hour in a straight line.";

const SPACE: &str = " 138\nA van has room for a delivery exactly when the load aboard the van and \
                     the load of the delivery are together at most what the van carries.";

const WINDOW: &str = " 106\nA van arrives at a place in time when it arrives before the time until \
                      which the place takes its delivery.";

const UPKEEP: &str = " 152\nA van is free of maintenance for a delivery when its next maintenance \
                      falls due no earlier than the time until which the place of the delivery \
                      takes it.";

const COVER: &str = " 164\nA delivery is covered when the dispatcher sends a van with it, and the \
                     van can reach its place, has room for it, arrives in time, and is free of \
                     maintenance for it.";

const LIMIT: &str = " 87\nThe dispatcher sends a van with a delivery only when the van has room \
                     for the delivery.";

const SINGLE: &str = " 51\nThe dispatcher sends no two vans with one delivery.";

const PLAN: &str = " 149\nThe dispatch plan of 6 April 2027 in the Fenmore district is feasible \
                    when the deliveries to the clinic, the bakery, and the school are each \
                    covered.";

const FEASIBLE: &str =
    " 70\nThe dispatch plan of 6 April 2027 in the Fenmore district is feasible.";

const DEPOT_EAST: &str =
    " 85\nOn the map of the Fenmore district, the depot is 17 km east of the south-west corner.";

const CLINIC_EAST: &str =
    " 86\nOn the map of the Fenmore district, the clinic is 29 km east of the south-west corner.";

const ACROSS: &str = " 38\nThe clinic is 12 km east of the depot.";

const ALONG: &str = " 38\nThe clinic is 8 km north of the depot.";

const SQUARE: &str =
    " 78\nThe square of the straight distance in km from the depot to the clinic is 208.";

const WITHIN: &str = " 70\nThe straight distance from the depot to the clinic is less than 15 km.";

const AT: &str = " 42\nAt 06:00, the van Kestrel is at the depot.";

const AT_MILL: &str = " 41\nAt 06:00, the van Kestrel is at the mill.";

const RANGE: &str = " 50\nAt 06:00, the van Kestrel has 32 km of range left.";

const ABOARD: &str = " 42\nAt 06:00, the van Kestrel has 0 kg aboard.";

const WEIGHS: &str = " 41\nThe delivery to the clinic weighs 300 kg.";

const CARRIES: &str = " 39\nThe van Kestrel carries at most 800 kg.";

const LADEN: &str =
    " 83\nAt 06:00, the van Kestrel with the delivery to the clinic would have 300 kg aboard.";

const HEAVY: &str =
    " 85\nAt 06:00, the van Kestrel with the delivery to the clinic would have 1,220 kg aboard.";

const ROOM: &str = " 66\nAt 06:00, the van Kestrel has room for the delivery to the clinic.";

const FULL: &str = " 69\nAt 06:00, the van Kestrel has no room for the delivery to the clinic.";

const DRIVE: &str =
    " 84\nAt 30 km an hour, a van drives from the depot to the clinic in less than 30 minutes.";

const SENT: &str =
    " 79\nAt 06:00, the dispatcher sends the van Kestrel with the delivery to the clinic.";

const ARRIVES: &str = " 66\nSent at 06:00, the van Kestrel arrives at the clinic before 06:30.";

const UNTIL: &str = " 42\nThe clinic takes its delivery until 09:00.";

const TIMELY: &str = " 61\nSent at 06:00, the van Kestrel arrives at the clinic in time.";

const FREE: &str = " 70\nThe van Kestrel is free of maintenance for the delivery to the clinic.";

const REACHES: &str = " 47\nAt 06:00, the van Kestrel can reach the clinic.";

const COVERED: &str = " 38\nThe delivery to the clinic is covered.";

const BAKERY_COVERED: &str = " 38\nThe delivery to the bakery is covered.";

#[test]
fn the_rules_of_dispatch_prove_one_use_of_each_form_and_no_other_claim() {
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-fleet-rules");
    std::fs::create_dir_all(&dir).unwrap();
    let exit = |name: &str, context: &str| {
        let file = dir.join(name);
        std::fs::write(&file, context).unwrap();
        Command::new(std::fs::canonicalize("../examples/fleet/machines/rules-of-dispatch").unwrap())
            .stdin(Stdio::from(std::fs::File::open(&file).unwrap()))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .code()
            .unwrap()
    };
    let exits = |claims: &[(&'static str, &[&str], &[&str])]| -> Vec<(&'static str, i32)> {
        claims
            .iter()
            .map(|(name, premises, conclusion)| {
                (
                    *name,
                    exit(
                        name,
                        &premises
                            .iter()
                            .map(|text| format!("premise{text}"))
                            .chain(conclusion.iter().map(|text| format!("conclusion{text}")))
                            .collect::<String>(),
                    ),
                )
            })
            .collect()
    };
    let proved: [(&str, &[&str], &[&str]); 18] = [
        ("east-of", &[DEPOT_EAST, CLINIC_EAST], &[ACROSS]),
        (
            "west-of",
            &[
                DEPOT_EAST,
                " 85\nOn the map of the Fenmore district, the bakery is 6 km east of the \
                 south-west corner.",
            ],
            &[" 38\nThe bakery is 11 km west of the depot."],
        ),
        (
            "south-of",
            &[
                " 86\nOn the map of the Fenmore district, the depot is 11 km north of the \
                 south-west corner.",
                " 84\nOn the map of the Fenmore district, the mill is 5 km north of the \
                 south-west corner.",
            ],
            &[" 36\nThe mill is 6 km south of the depot."],
        ),
        ("square", &[PYTHAGORAS, ACROSS, ALONG], &[SQUARE]),
        ("within", &[SQUARE], &[WITHIN]),
        ("reaches", &[REACH, AT, WITHIN, RANGE], &[REACHES]),
        ("laden", &[ABOARD, WEIGHS], &[LADEN]),
        ("room", &[SPACE, LADEN, CARRIES], &[ROOM]),
        ("no-room", &[SPACE, HEAVY, CARRIES], &[FULL]),
        ("drive", &[SPEED, WITHIN], &[DRIVE]),
        ("arrives", &[SENT, AT, DRIVE], &[ARRIVES]),
        ("in-time", &[WINDOW, ARRIVES, UNTIL], &[TIMELY]),
        (
            "free",
            &[
                UPKEEP,
                " 59\nThe next maintenance of the van Kestrel falls due at 17:00.",
                UNTIL,
            ],
            &[FREE],
        ),
        ("covered", &[COVER, SENT, REACHES, ROOM, TIMELY, FREE], &[COVERED]),
        (
            "feasible",
            &[
                PLAN,
                COVERED,
                BAKERY_COVERED,
                " 38\nThe delivery to the school is covered.",
            ],
            &[FEASIBLE],
        ),
        ("two-places", &[AT, AT_MILL], &[]),
        ("sent-with-no-room", &[LIMIT, SENT, FULL], &[]),
        (
            "two-vans",
            &[
                SINGLE,
                SENT,
                " 76\nAt 07:30, the dispatcher sends the van Wren with the delivery to the clinic.",
            ],
            &[],
        ),
    ];
    assert_eq!(
        exits(&proved),
        proved
            .iter()
            .map(|(name, _, _)| (*name, 0))
            .collect::<Vec<(&str, i32)>>(),
        "the rules of dispatch prove one use of each of their sixteen forms"
    );
    let refused: [(&str, &[&str], &[&str]); 20] = [
        (
            "east-of-by-another-figure",
            &[DEPOT_EAST, CLINIC_EAST],
            &[" 38\nThe clinic is 13 km east of the depot."],
        ),
        (
            "east-of-on-the-other-side",
            &[DEPOT_EAST, CLINIC_EAST],
            &[" 38\nThe clinic is 12 km west of the depot."],
        ),
        ("square-without-its-rule", &[ACROSS, ALONG], &[SQUARE]),
        (
            "square-of-another-sum",
            &[PYTHAGORAS, ACROSS, ALONG],
            &[" 77\nThe square of the straight distance in km from the depot to the clinic is 20."],
        ),
        (
            "within-too-few-km",
            &[SQUARE],
            &[" 70\nThe straight distance from the depot to the clinic is less than 14 km."],
        ),
        (
            "reaches-past-the-range",
            &[
                REACH,
                AT,
                WITHIN,
                " 50\nAt 06:00, the van Kestrel has 14 km of range left.",
            ],
            &[REACHES],
        ),
        (
            "reaches-from-another-place",
            &[REACH, AT_MILL, WITHIN, RANGE],
            &[REACHES],
        ),
        (
            "laden-by-another-sum",
            &[ABOARD, WEIGHS],
            &[" 83\nAt 06:00, the van Kestrel with the delivery to the clinic would have 800 kg \
               aboard."],
        ),
        ("room-for-too-much", &[SPACE, HEAVY, CARRIES], &[ROOM]),
        ("no-room-for-little", &[SPACE, LADEN, CARRIES], &[FULL]),
        ("room-without-its-rule", &[LADEN, CARRIES], &[ROOM]),
        (
            "drive-in-other-minutes",
            &[SPEED, WITHIN],
            &[" 84\nAt 30 km an hour, a van drives from the depot to the clinic in less than 15 \
               minutes."],
        ),
        (
            "arrives-at-another-time",
            &[SENT, AT, DRIVE],
            &[" 66\nSent at 06:00, the van Kestrel arrives at the clinic before 06:15."],
        ),
        (
            "in-time-after-the-window",
            &[
                WINDOW,
                " 66\nSent at 06:00, the van Kestrel arrives at the clinic before 09:30.",
                UNTIL,
            ],
            &[TIMELY],
        ),
        (
            "free-with-maintenance-first",
            &[
                UPKEEP,
                " 59\nThe next maintenance of the van Kestrel falls due at 08:00.",
                UNTIL,
            ],
            &[FREE],
        ),
        (
            "covered-by-another-van",
            &[
                COVER,
                SENT,
                REACHES,
                ROOM,
                TIMELY,
                " 68\nThe van Heron is free of maintenance for the delivery to the clinic.",
            ],
            &[COVERED],
        ),
        (
            "feasible-with-a-delivery-left",
            &[PLAN, COVERED, BAKERY_COVERED],
            &[FEASIBLE],
        ),
        (
            "two-vans-at-two-places",
            &[AT, " 39\nAt 06:00, the van Heron is at the mill."],
            &[],
        ),
        (
            "two-vans-with-two-deliveries",
            &[
                SINGLE,
                SENT,
                " 77\nAt 06:00, the dispatcher sends the van Heron with the delivery to the bakery.",
            ],
            &[],
        ),
        ("sent-with-room", &[LIMIT, SENT, ROOM], &[]),
    ];
    assert_eq!(
        exits(&refused),
        refused
            .iter()
            .map(|(name, _, _)| (*name, 1))
            .collect::<Vec<(&str, i32)>>(),
        "the rules of dispatch prove no claim that uses one of their forms wrongly"
    );
    assert_eq!(
        exit("statement", &format!("statement{AT}")),
        1,
        "the rules of dispatch prove no statement without premises"
    );
}

#[test]
fn the_file_claims_covers_five_deliveries_by_small_steps_and_keeps_three_contradictions() {
    let target = std::fs::canonicalize("../target").unwrap();
    let home = target.join("tmp").join("praxis-fleet-store");
    let built = Command::new("sh")
        .arg("-c")
        .arg(
            "rm -rf \"$0\" && mkdir -p \"$1\" && cp -R ../examples/fleet \"$0\" && cd \"$0\" && \
             PATH=\"$2:$PATH\" sh claims",
        )
        .arg(&home)
        .arg(target.join("tmp"))
        .arg(target.join("release"))
        .output()
        .unwrap();
    assert_eq!(
        built.status.code(),
        Some(0),
        "sh claims: {}",
        String::from_utf8(built.stderr).unwrap()
    );
    let answer = |args: &[&str]| {
        let read = Command::new(target.join("release").join("praxis"))
            .arg("query")
            .args(args)
            .current_dir(&home)
            .output()
            .unwrap();
        assert_eq!(
            read.status.code(),
            Some(0),
            "praxis query {args:?}: {}",
            String::from_utf8(read.stderr).unwrap()
        );
        String::from_utf8(read.stdout).unwrap()
    };
    let stated = "(minus * (image (converse premise) *))";
    let reports = "(union (match \"the van Wren is at the mill\") (match \"the van Wren is at the \
                   bakery\"))";
    let sent = "(union (union (match \"only when the van has room\") (match \"Kestrel has no \
                room\")) (union (match \"no two vans\") (union (match \"sends the van Kestrel \
                with the delivery to the quarry\") (match \"sends the van Wren with the delivery \
                to the quarry\"))))";
    assert_eq!(
        answer(&["(minus (image (converse premise) *) accepted)"]),
        String::new(),
        "the named view default accepts each claim with premises, on the sign of the rules of \
         dispatch"
    );
    assert_eq!(
        answer(&[format!(
            "(minus (intersect {stated} (match \"Fenmore district is feasible.\")) (intersect \
             goals accepted))"
        )
        .as_str()]),
        String::new(),
        "the plan is the goal of the named view default, which accepts it by derivation"
    );
    assert_eq!(
        answer(&[format!("(minus {stated} (union (image premise *) goals))").as_str()]),
        String::new(),
        "each statement of the store is a premise of a claim, or is the goal"
    );
    assert_eq!(
        [
            answer(&[format!(
                "(minus (intersect {stated} (union {reports} {sent})) contradiction)"
            )
            .as_str()]),
            answer(&[format!("(minus contradiction (union {reports} {sent}))").as_str()]),
        ],
        [String::new(), String::new()],
        "the named view default reads three contradictions: the two reports of Wren at 07:30, \
         Kestrel sent with no room, and two vans sent with the quarry's delivery"
    );
    assert_eq!(
        [
            answer(&["--view", "telemetry", "(minus goals accepted)"]),
            answer(&[
                "--view",
                "telemetry",
                format!("(intersect accepted {stated} (match \"the van Wren is at the bakery\"))")
                    .as_str(),
            ]),
            answer(&[
                "--view",
                "telemetry",
                format!("(minus (intersect {stated} {sent}) contradiction)").as_str(),
            ]),
            answer(&[
                "--view",
                "telemetry",
                format!("(minus contradiction {sent})").as_str(),
            ]),
        ],
        [String::new(), String::new(), String::new(), String::new()],
        "the named view telemetry, which does not trust the drivers' radio log, accepts the plan, \
         does not accept the report of Wren at the bakery, and reads the other two contradictions"
    );
}
