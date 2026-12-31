use std::process::{Command, Stdio};

const PUMP: &str = " 16\nThe pump failed.";

const FLOW: &str = " 14\nThe flow fell.";

const FAN: &str = " 15\nThe fan slowed.";

const NO_PUMP: &str = " 40\nIt is not the case that the pump failed.";

const NO_FLOW: &str = " 38\nIt is not the case that the flow fell.";

const NO_FAN: &str = " 39\nIt is not the case that the fan slowed.";

const PUMP_FLOW: &str = " 39\nIf the pump failed, then the flow fell.";

const FLOW_FAN: &str = " 38\nIf the flow fell, then the fan slowed.";

const PUMP_FAN: &str = " 40\nIf the pump failed, then the fan slowed.";

const THREE: &str = " 60\nEither the pump failed, or the flow fell, or the fan slowed.";

const FLOW_OR_FAN: &str = " 40\nEither the flow fell, or the fan slowed.";

const AT_880: &str = " 27\nThe fuel flow was 880 kg/h.";

const AT_190: &str = " 27\nThe fuel flow was 190 kg/h.";

const NOT_UNDER_300: &str = " 61\nIt is not the case that the fuel flow was less than 300 kg/h.";

const NOT_600_OR_MORE: &str = " 60\nIt is not the case that the fuel flow was at least 600 kg/h.";

const AIR_11: &str = " 37\nThe air temperature was 11 degrees C.";

#[test]
fn the_rules_of_inference_prove_one_use_of_each_rule_and_no_other_claim() {
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-hypotheses-rules");
    std::fs::create_dir_all(&dir).unwrap();
    let exit = |name: &str, context: &[&str]| {
        let file = dir.join(name);
        std::fs::write(&file, context.concat()).unwrap();
        Command::new(
            std::fs::canonicalize("../examples/hypotheses/machines/rules-of-inference").unwrap(),
        )
        .stdin(Stdio::from(std::fs::File::open(&file).unwrap()))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .code()
        .unwrap()
    };
    assert_eq!(
        exit("modus-tollens", &[
            "premise", PUMP_FLOW, "premise", NO_FLOW, "conclusion", NO_PUMP
        ]),
        0,
        "modus tollens: a conditional sentence and the denial of its second part give the \
         denial of its first part"
    );
    assert_eq!(
        exit("modus-tollens-of-a-denial", &[
            "premise",
            " 64\nIf the pump failed, then it is not the case that the fan slowed.",
            "premise",
            FAN,
            "conclusion",
            NO_PUMP
        ]),
        0,
        "modus tollens: where the second part is a denial, the sentence that it denies gives \
         the denial of the first part"
    );
    assert_eq!(
        exit("chain", &[
            "premise", PUMP_FLOW, "premise", FLOW_FAN, "conclusion", PUMP_FAN
        ]),
        0,
        "the chain rule: two conditional sentences with the same middle sentence give a third"
    );
    assert_eq!(
        exit("elimination", &[
            "premise", THREE, "premise", NO_PUMP, "conclusion", FLOW_OR_FAN
        ]),
        0,
        "elimination: three alternatives and the denial of one give the two that are left"
    );
    assert_eq!(
        exit("elimination-to-one", &[
            "premise", FLOW_OR_FAN, "premise", NO_FLOW, "conclusion", FAN
        ]),
        0,
        "elimination: two alternatives and the denial of one give the other sentence"
    );
    assert_eq!(
        exit("below-a-least", &["premise", AT_190, "conclusion", NOT_600_OR_MORE]),
        0,
        "comparison: a reading of 190 denies a bound of at least 600"
    );
    assert_eq!(
        exit("above-a-most", &[
            "premise",
            AT_190,
            "conclusion",
            " 59\nIt is not the case that the fuel flow was at most 100 kg/h."
        ]),
        0,
        "comparison: a reading of 190 denies a bound of at most 100"
    );
    assert_eq!(
        exit("not-less", &["premise", AT_880, "conclusion", NOT_UNDER_300]),
        0,
        "comparison: a reading of 880 denies a bound of less than 300"
    );
    assert_eq!(
        exit("equal-is-not-less", &[
            "premise",
            " 27\nThe fuel flow was 300 kg/h.",
            "conclusion",
            NOT_UNDER_300
        ]),
        0,
        "comparison: a reading of 300 denies a bound of less than 300"
    );
    assert_eq!(
        exit("denial", &["premise", FLOW, "premise", NO_FLOW]),
        0,
        "the rules prove the NOT of a sentence and its denial"
    );
    assert_eq!(
        exit("two-readings", &["premise", AT_880, "premise", AT_190]),
        0,
        "the rules prove the NOT of two readings of one quantity with different numbers"
    );
    assert_ne!(
        exit("affirming-the-second-part", &[
            "premise", PUMP_FLOW, "premise", FLOW, "conclusion", PUMP
        ]),
        0,
        "the rules prove no first part from a conditional sentence and its second part"
    );
    assert_ne!(
        exit("denying-the-first-part", &[
            "premise", PUMP_FLOW, "premise", NO_PUMP, "conclusion", NO_FLOW
        ]),
        0,
        "the rules prove no denial of the second part from the denial of the first part"
    );
    assert_ne!(
        exit("denial-of-another-sentence", &[
            "premise", PUMP_FLOW, "premise", NO_FAN, "conclusion", NO_PUMP
        ]),
        0,
        "modus tollens proves nothing from the denial of a sentence that is not the second part"
    );
    assert_ne!(
        exit("no-middle", &[
            "premise", PUMP_FLOW, "premise", PUMP_FAN, "conclusion", FLOW_FAN
        ]),
        0,
        "the chain rule proves nothing from two conditional sentences with no middle sentence"
    );
    assert_ne!(
        exit("another-remainder", &[
            "premise",
            THREE,
            "premise",
            NO_PUMP,
            "conclusion",
            " 42\nEither the pump failed, or the fan slowed."
        ]),
        0,
        "elimination proves no alternatives that keep the denied one"
    );
    assert_ne!(
        exit("denial-of-no-alternative", &[
            "premise", FLOW_OR_FAN, "premise", NO_PUMP, "conclusion", FAN
        ]),
        0,
        "elimination proves nothing from the denial of a sentence that is no alternative"
    );
    assert_ne!(
        exit("bound-met", &["premise", AT_880, "conclusion", NOT_600_OR_MORE]),
        0,
        "comparison proves no denial of a bound that the reading meets"
    );
    assert_ne!(
        exit("another-unit", &[
            "premise",
            AT_190,
            "conclusion",
            " 59\nIt is not the case that the fuel flow was at least 600 ppm."
        ]),
        0,
        "comparison proves no denial of a bound in another unit"
    );
    assert_ne!(
        exit("another-quantity", &["premise", AIR_11, "conclusion", NOT_600_OR_MORE]),
        0,
        "comparison proves no denial of a bound on another quantity"
    );
    assert_ne!(
        exit("no-denial", &["premise", FLOW, "premise", NO_FAN]),
        0,
        "the rules prove no NOT of two sentences that do not deny each other"
    );
    assert_ne!(
        exit("reading-and-bound", &[
            "premise",
            AT_190,
            "premise",
            " 36\nThe fuel flow was at least 600 kg/h."
        ]),
        0,
        "the rules prove no NOT of a reading and a bound: comparison concludes a denial, and \
         the NOT is of that denial and the bound's sentence"
    );
    assert_ne!(
        exit("two-quantities", &["premise", AT_190, "premise", AIR_11]),
        0,
        "the rules prove no NOT of readings of two quantities"
    );
    assert_ne!(
        exit("statement", &["statement", PUMP]),
        0,
        "the rules prove no statement without premises"
    );
}

#[test]
fn each_file_claims_concludes_one_hypothesis_by_steps_that_the_rules_prove() {
    let target = std::fs::canonicalize("../target").unwrap();
    let home = target.join("tmp").join("praxis-hypotheses-stores");
    match home.exists() {
        true => std::fs::remove_dir_all(&home).unwrap(),
        false => (),
    };
    std::fs::create_dir_all(&home).unwrap();
    assert_eq!(
        Command::new("cp")
            .arg("-R")
            .arg("../examples/hypotheses")
            .arg("../examples/hypotheses-2")
            .arg(&home)
            .status()
            .unwrap()
            .code(),
        Some(0),
        "cp -R copies the folders of the two investigations"
    );
    let release = target.join("release");
    let path = std::env::join_paths(
        std::iter::once(release.clone())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let ran = |store: &str, program: &std::path::Path, args: &[&str]| {
        Command::new(program)
            .args(args)
            .current_dir(home.join(store))
            .env("PATH", &path)
            .output()
            .unwrap()
    };
    let praxis = release.join("praxis");
    let done = |store: &str, args: &[&str]| {
        let ended = ran(store, &praxis, args);
        assert_eq!(
            ended.status.code(),
            Some(0),
            "praxis {args:?} in {store}: {}",
            String::from_utf8(ended.stderr).unwrap()
        );
        String::from_utf8(ended.stdout).unwrap()
    };
    let answer =
        |store: &str, view: &str, query: &str| done(store, &["query", "--view", view, query]);
    [
        (
            "hypotheses",
            "px-3",
            "(union (union px-1 px-2) (union px-4 px-5))",
        ),
        ("hypotheses-2", "px-2", "(union px-1 (union px-3 px-4))"),
    ]
    .iter()
    .for_each(|(store, concluded, refuted)| {
        let built = ran(store, std::path::Path::new("sh"), &["claims"]);
        assert_eq!(
            built.status.code(),
            Some(0),
            "sh claims in {store}: {}",
            String::from_utf8(built.stderr).unwrap()
        );
        assert_eq!(
            answer(store, "default", &format!("(minus {concluded} accepted)")),
            String::new(),
            "the named view default of {store} accepts the hypothesis {concluded}, which the \
             last step of elimination concludes"
        );
        assert_eq!(
            answer(store, "default", &format!("(intersect accepted {refuted})")),
            String::new(),
            "the named view default of {store} accepts no other hypothesis"
        );
        assert_eq!(
            answer(store, "default", "contradiction"),
            String::new(),
            "the named view default of {store} reads no contradiction"
        );
        assert_eq!(
            answer(
                store,
                "default",
                "(minus (image (converse premise) *) accepted)"
            ),
            String::new(),
            "the rules of inference proved each claim with premises of {store}, and they prove \
             no claim of more than two premises"
        );
        assert_eq!(
            answer(
                store,
                "default",
                "(minus (minus * (image (converse premise) *)) (union (image premise *) (image \
                 conclusion *)))"
            ),
            String::new(),
            "each statement of {store} is a premise or the conclusion of a claim"
        );
    });
    assert_ne!(
        answer(
            "hypotheses",
            "default",
            "(intersect px-24 (match \"If a fault of its control shut the left engine down, then \
             the left engine's fuel flow at the loss was less than 300 kg/h.\"))"
        ),
        String::new(),
        "px-24, which the render file names, is the conditional sentence that the chain rule \
         concludes"
    );
    assert_eq!(
        answer(
            "hypotheses",
            "default",
            "(minus px-3 (accepted (minus * (match \"A flame came from the left engine at the \
             loss.\"))))"
        ),
        String::new(),
        "without the witness's observation, the view still concludes the failed fuel pump"
    );
    assert_eq!(
        answer(
            "hypotheses",
            "default",
            "(intersect px-3 (accepted (minus * (union (match \"memory holds a fault code\") \
             (union (match \"bench test reproduced a fault\") (match \"valve at the loss was 96 \
             percent\"))))))"
        ),
        String::new(),
        "without the engine maker's three observations against a fault of the control, the \
         view does not conclude the failed fuel pump"
    );
    [
        &["view", "machine", "--view", "restored", "machines/rules-of-inference"][..],
        &["view", "trust", "--view", "restored", "machines/rules-of-inference"],
        &[
            "view",
            "trust",
            "--view",
            "restored",
            "board",
            "captain",
            "maintenance",
            "quick-recorder",
            "ground-witness",
            "tower-camera",
            "weather-office",
            "flight-recorder",
            "fuel-lab",
            "engine-maker",
        ],
    ]
    .iter()
    .for_each(|args| {
        assert_eq!(
            ran("hypotheses", &praxis, args).status.code(),
            Some(0),
            "praxis {args:?} makes the named view restored"
        );
    });
    assert_eq!(
        answer(
            "hypotheses",
            "restored",
            "(minus (image premise (image (converse conclusion) *)) accepted)"
        ),
        String::new(),
        "in a view that sets no reading aside, each premise of each step is accepted, so the \
         strategy wrote no step on a sentence that its view did not accept"
    );
    assert_eq!(
        answer(
            "hypotheses",
            "restored",
            "(minus (union px-3 px-5) contradiction)"
        ),
        String::new(),
        "in that view the first reading of the fuel flow denies the failed fuel pump and leaves \
         ice as the last alternative, and later observations deny ice and conclude the pump, so \
         both hypotheses are in a contradiction with their denials"
    );
}
