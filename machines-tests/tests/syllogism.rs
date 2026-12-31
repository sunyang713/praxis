use std::process::{Command, Stdio};

#[test]
fn each_machine_of_a_rule_proves_one_correct_use_of_its_rule_and_no_other_claim() {
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-syllogism");
    std::fs::create_dir_all(&dir).unwrap();
    let exit = |machine: &str, name: &str, context: &str| {
        let file = dir.join(name);
        std::fs::write(&file, context).unwrap();
        Command::new(std::fs::canonicalize(machine).unwrap())
            .stdin(Stdio::from(std::fs::File::open(&file).unwrap()))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .code()
            .unwrap()
    };
    assert_eq!(
        exit(
            "../examples/socrates/machines/syllogism",
            "step",
            "premise 18\nSocrates is a man.premise 19\nAll men are mortal.conclusion 19\nSocrates \
             is mortal."
        ),
        0,
        "the syllogism proves the step from Plato's two statements to Aristotle's"
    );
    assert_ne!(
        exit(
            "../examples/socrates/machines/syllogism",
            "another-kind",
            "premise 18\nSocrates is a man.premise 20\nAll dogs are mortal.conclusion \
             19\nSocrates is mortal."
        ),
        0,
        "the syllogism proves no step whose kind differs between the premises"
    );
    assert_ne!(
        exit(
            "../examples/socrates/machines/syllogism",
            "statement",
            "statement 19\nSocrates is mortal."
        ),
        0,
        "the syllogism proves no statement without premises"
    );
    assert_eq!(
        exit(
            "../examples/parcel/machines/terms-of-delivery",
            "parcel",
            "premise 35\nThe parcel was delivered on Monday.premise 29\nThe parcel was not \
             delivered."
        ),
        0,
        "the terms of delivery prove the NOT of the courier's statement and the customer's"
    );
    assert_ne!(
        exit(
            "../examples/parcel/machines/terms-of-delivery",
            "two-days",
            "premise 35\nThe parcel was delivered on Monday.premise 36\nThe parcel was delivered \
             on Tuesday."
        ),
        0,
        "the terms of delivery prove no NOT of two statements that the parcel was delivered"
    );
    assert_eq!(
        exit(
            "../examples/release/machines/release-policy",
            "release",
            "premise 30\nThe tests pass at commit 4f2a.conclusion 45\nRelease 12, built from \
             commit 4f2a, may ship."
        ),
        0,
        "the release policy proves the step from the tests at commit 4f2a to release 12"
    );
    assert_ne!(
        exit(
            "../examples/release/machines/release-policy",
            "another-commit",
            "premise 30\nThe tests pass at commit 4f2a.conclusion 45\nRelease 12, built from \
             commit 9c1e, may ship."
        ),
        0,
        "the release policy proves no step to a release built from another commit"
    );
    assert_eq!(
        exit(
            "../examples/duck-rabbit/machines/one-drawing-one-animal",
            "drawing",
            "premise 25\nThe drawing is of a duck.premise 27\nThe drawing is of a rabbit."
        ),
        0,
        "one drawing, one animal proves the NOT of the two viewers' statements"
    );
    assert_ne!(
        exit(
            "../examples/duck-rabbit/machines/one-drawing-one-animal",
            "no-animal",
            "premise 25\nThe drawing is of a duck.premise 26\nThe drawing is of a table."
        ),
        0,
        "one drawing, one animal proves no NOT of a statement that names no animal"
    );
    assert_eq!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "two-guests-in-one-seat",
            "premise 19\nAda sits in seat 3.premise 19\nBen sits in seat 3."
        ),
        0,
        "the rules of the table prove the NOT of two placings of different guests in one seat"
    );
    assert_eq!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "one-guest-in-two-seats",
            "premise 19\nAda sits in seat 3.premise 19\nAda sits in seat 4."
        ),
        0,
        "the rules of the table prove the NOT of two placings of one guest in different seats"
    );
    assert_eq!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "feud-seated-together",
            "premise 40\nDan and Eve are not to sit side by side.premise 19\nEve sits in seat \
             3.premise 19\nDan sits in seat 4.premise 24\nSeat 3 is beside seat 4."
        ),
        0,
        "the rules of the table prove the NOT of a feud, a placing of each of its guests, and \
         the fact of the two seats"
    );
    assert_eq!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "feud-and-denial",
            "premise 40\nDan and Eve are not to sit side by side.premise 28\nEve and Dan have no \
             quarrel."
        ),
        0,
        "the rules of the table prove the NOT of a feud and the denial for the same two guests"
    );
    assert_eq!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "wish-forces-a-seat",
            "premise 25\nAda is to sit beside Ben.premise 19\nAda sits in seat 3.premise \
             24\nSeat 2 is beside seat 3.premise 24\nSeat 3 is beside seat 4.premise 19\nGus \
             sits in seat 2.conclusion 19\nBen sits in seat 4."
        ),
        0,
        "the rules of the table prove that the other guest of a wish sits in the seat that is left"
    );
    assert_ne!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "two-guests-in-two-seats",
            "premise 19\nAda sits in seat 3.premise 19\nBen sits in seat 4."
        ),
        0,
        "the rules of the table prove no NOT of two guests in two seats"
    );
    assert_ne!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "feud-seated-apart",
            "premise 40\nDan and Eve are not to sit side by side.premise 19\nEve sits in seat \
             3.premise 19\nDan sits in seat 5.premise 24\nSeat 3 is beside seat 4."
        ),
        0,
        "the rules of the table prove no NOT of a feud whose guests sit in seats that the fact \
         does not name"
    );
    assert_ne!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "denial-of-another-feud",
            "premise 40\nDan and Eve are not to sit side by side.premise 28\nDan and Gus have no \
             quarrel."
        ),
        0,
        "the rules of the table prove no NOT of a feud and the denial for two other guests"
    );
    assert_ne!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "wish-and-the-taken-seat",
            "premise 25\nAda is to sit beside Ben.premise 19\nAda sits in seat 3.premise \
             24\nSeat 2 is beside seat 3.premise 24\nSeat 3 is beside seat 4.premise 19\nGus \
             sits in seat 2.conclusion 19\nBen sits in seat 2."
        ),
        0,
        "the rules of the table prove no placing of the other guest of a wish in the taken seat"
    );
    assert_ne!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "wish-and-no-third-guest",
            "premise 25\nAda is to sit beside Ben.premise 19\nAda sits in seat 3.premise \
             24\nSeat 2 is beside seat 3.premise 24\nSeat 3 is beside seat 4.premise 19\nBen \
             sits in seat 2.conclusion 19\nBen sits in seat 4."
        ),
        0,
        "the rules of the table prove no placing from a wish whose own guests fill both placings"
    );
    assert_ne!(
        exit(
            "../examples/wedding/machines/rules-of-the-table",
            "placing",
            "statement 19\nAda sits in seat 3."
        ),
        0,
        "the rules of the table prove no statement without premises"
    );
}
