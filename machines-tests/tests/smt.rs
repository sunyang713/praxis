use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

const TWO: &str =
    "; The deploy has 2 approvals.\n(declare-const approvals Int)\n(assert (= approvals 2))\n";

const ONE: &str =
    "; The deploy has 1 approval.\n(declare-const approvals Int)\n(assert (= approvals 1))\n";

const RULE: &str = "; A deploy with 2 approvals or more ships.\n(declare-const approvals Int)\n\
                    (declare-const ships Bool)\n(assert (=> (>= approvals 2) ships))\n";

const SHIPS: &str = "; The deploy ships.\n(declare-const ships Bool)\n(assert ships)\n";

fn record(head: &str, value: &str) -> String {
    format!("{head} {}\n{value}", value.len())
}

fn decided(name: &str, context: &str) -> (Option<i32>, String) {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join(format!("praxis-smt-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let z3 = dir.join("z3");
    std::fs::write(&z3, "#!/bin/sh\n/usr/bin/touch \"$0.ran\"\n").unwrap();
    std::fs::set_permissions(&z3, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut machine = Command::new(
        std::fs::canonicalize("../target/release/smt-decides").expect("the built machine"),
    )
    .env("PATH", &dir)
    .stdin(Stdio::piped())
    .stdout(Stdio::null())
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
    machine
        .stdin
        .take()
        .unwrap()
        .write_all(context.as_bytes())
        .unwrap();
    let ended = machine.wait_with_output().unwrap();
    assert!(
        !dir.join("z3.ran").exists(),
        "smt-decides ran the z3 that PATH names"
    );
    (
        ended.status.code(),
        String::from_utf8(ended.stderr).unwrap(),
    )
}

fn cell(row: usize, column: usize) -> String {
    format!("r{row}c{column}")
}

fn rules() -> String {
    let cells: Vec<(usize, usize)> = (1..=4)
        .flat_map(|row| (1..=4).map(move |column| (row, column)))
        .collect();
    let groups: Vec<Vec<(usize, usize)>> = (1..=4)
        .map(|row| {
            (1..=4)
                .map(|column| (row, column))
                .collect::<Vec<(usize, usize)>>()
        })
        .chain((1..=4).map(|column| {
            (1..=4)
                .map(|row| (row, column))
                .collect::<Vec<(usize, usize)>>()
        }))
        .chain([(0, 0), (0, 2), (2, 0), (2, 2)].map(|(top, left)| {
            [(1, 1), (1, 2), (2, 1), (2, 2)]
                .map(|(down, across)| (top + down, left + across))
                .to_vec()
        }))
        .collect();
    format!(
        "; Each cell of the 4 by 4 grid holds a digit from 1 to 4, and no row, column, or box \
         repeats a digit.\n{}{}{}",
        cells
            .iter()
            .map(|(row, column)| format!("(declare-const {} Int)\n", cell(*row, *column)))
            .collect::<String>(),
        cells
            .iter()
            .map(|(row, column)| format!("(assert (<= 1 {} 4))\n", cell(*row, *column)))
            .collect::<String>(),
        groups
            .iter()
            .map(|group| {
                format!(
                    "(assert (distinct {}))\n",
                    group
                        .iter()
                        .map(|(row, column)| cell(*row, *column))
                        .collect::<Vec<String>>()
                        .join(" ")
                )
            })
            .collect::<String>()
    )
}

fn holds(row: usize, column: usize, digit: usize) -> String {
    format!(
        "; Row {row}, column {column} holds {digit}.\n(declare-const {cell} Int)\n\
         (assert (= {cell} {digit}))\n",
        cell = cell(row, column)
    )
}

#[test]
fn smt_decides_proves_a_step_whose_premises_leave_no_case_that_denies_its_conclusion() {
    let (code, trace) = decided(
        "holds",
        &[
            record("premise", TWO),
            record("premise", RULE),
            record("conclusion", SHIPS),
        ]
        .concat(),
    );
    assert!(
        code == Some(0)
            && trace.starts_with(
                "proved\ncannot all be true together:\npremise 1: ; The deploy has 2 approvals.\n"
            )
            && trace.contains("\npremise 2: ; A deploy with 2 approvals or more ships.\n")
            && trace.contains("\nthe conclusion, denied: ; The deploy ships.\n")
            && trace.ends_with(", seed 0, limit 30 s\n"),
        "{code:?} {trace}"
    );
}

#[test]
fn smt_decides_does_not_prove_a_step_whose_premises_leave_a_case_that_denies_its_conclusion() {
    let (code, trace) = decided(
        "not-holds",
        &[
            record("premise", ONE),
            record("premise", RULE),
            record("conclusion", SHIPS),
        ]
        .concat(),
    );
    assert!(
        code == Some(1)
            && trace.starts_with(
                "not proved: z3 satisfies the premises and the denied conclusion together\n"
            )
            && trace.ends_with(", seed 0, limit 30 s\n"),
        "{code:?} {trace}"
    );
}

#[test]
fn smt_decides_proves_a_not_whose_premises_cannot_all_be_true_and_names_those_premises() {
    let above = "; x is above 3.\n(declare-const x Int)\n(assert (> x 3))\n";
    let below = "; x is below 2.\n(declare-const x Int)\n(assert (< x 2))\n";
    let other = "; y is 7.\n(declare-const y Int)\n(assert (= y 7))\n";
    let (code, trace) = decided(
        "not",
        &[
            record("premise", above),
            record("premise", other),
            record("premise", below),
        ]
        .concat(),
    );
    assert!(
        code == Some(0)
            && trace.starts_with(
                "proved\ncannot all be true together:\npremise 1: ; x is above 3.\n"
            )
            && trace.contains("\npremise 3: ; x is below 2.\n")
            && !trace.contains("premise 2"),
        "{code:?} {trace}"
    );
    let nine = "; x is below 9.\n(declare-const x Int)\n(assert (< x 9))\n";
    let (code, trace) = decided(
        "not-satisfied",
        &[record("premise", above), record("premise", nine)].concat(),
    );
    assert!(
        code == Some(1) && trace.starts_with("not proved: z3 satisfies the premises together\n"),
        "{code:?} {trace}"
    );
}

#[test]
fn smt_decides_does_not_prove_a_statement_outside_its_text_or_a_claim_without_premises()
{
    let positive = "(declare-const x Int)\n(assert (> x 0))\n";
    [
        (
            "english",
            [record("premise", "The fleet has 100 nodes"), record("conclusion", SHIPS)].concat(),
            "premise 1 is not SMT-LIB that smt-decides reads: line 1 column 1: The is no \
             command: a command is a list, and a statement holds declare-sort, declare-const, \
             declare-fun, and assert",
        ),
        (
            "check-sat",
            record("premise", &format!("{positive}(check-sat)\n")),
            "premise 1 is not SMT-LIB that smt-decides reads: line 3 column 1: check-sat is no \
             command that a statement holds",
        ),
        (
            "setting",
            record("premise", &format!("(set-option :random-seed 7)\n{positive}")),
            "premise 1 is not SMT-LIB that smt-decides reads: line 1 column 1: set-option is no \
             command that a statement holds",
        ),
        (
            "unclosed",
            record("premise", "(declare-const x Int)\n(assert (> x 0)\n"),
            "premise 1 is not SMT-LIB that smt-decides reads: line 2 column 1: ( has no closing )",
        ),
        (
            "unasserted",
            [record("premise", positive), record("conclusion", "; It rains.\n")].concat(),
            "the conclusion is not SMT-LIB that smt-decides reads: the text asserts nothing",
        ),
        (
            "twice",
            record("premise", &format!("(declare-const x Int)\n{positive}")),
            "premise 1 is not SMT-LIB that smt-decides reads: line 2 column 1: x is declared \
             twice in the statement",
        ),
        (
            "differently",
            [
                record("premise", positive),
                record("conclusion", "(declare-const x Bool)\n(assert x)\n"),
            ]
            .concat(),
            "premise 1 and the conclusion declare x differently: (declare-const x Int) and \
             (declare-const x Bool)",
        ),
        (
            "undeclared",
            record("premise", "(assert (> y 0))\n"),
            "premise 1 is not SMT-LIB that z3 reads: ",
        ),
        (
            "ill-sorted",
            record("premise", "(declare-const x Int)\n(assert x)\n"),
            "premise 1 is not SMT-LIB that z3 reads: ",
        ),
        (
            "stated",
            record("statement", positive),
            "smt-decides proves a claim with premises whose statements are SMT-LIB",
        ),
    ]
    .iter()
    .for_each(|(name, context, refusal)| {
        let (code, trace) = decided(name, context);
        assert!(
            code == Some(1)
                && Vec::from(trace.clone()).starts_with(&Vec::from((*refusal).to_owned())),
            "{name}: {code:?} {trace}"
        );
    });
}

#[test]
fn smt_decides_proves_a_sudoku_step_and_a_wrong_digit_by_the_grids_distinct_rules() {
    let premises: String = [rules(), holds(1, 1, 1), holds(1, 2, 2), holds(3, 3, 4)]
        .iter()
        .map(|statement| record("premise", statement))
        .collect();
    let (code, trace) = decided(
        "sudoku-step",
        &(premises.clone() + &record("conclusion", &holds(1, 3, 3))),
    );
    assert!(code == Some(0) && trace.starts_with("proved\n"), "{code:?} {trace}");
    let (code, trace) = decided(
        "sudoku-other",
        &(premises.clone() + &record("conclusion", &holds(1, 3, 4))),
    );
    assert!(code == Some(1) && trace.starts_with("not proved: "), "{code:?} {trace}");
    let wrong = premises + &record("premise", &holds(1, 3, 4));
    let (code, trace) = decided("sudoku-wrong", &wrong);
    assert!(
        code == Some(0)
            && trace.contains("; Row 3, column 3 holds 4.")
            && trace.contains("; Row 1, column 3 holds 4."),
        "{code:?} {trace}"
    );
    assert_eq!(
        decided("sudoku-again", &wrong),
        (code, trace),
        "the same claim gives the same exit and the same trace"
    );
}
