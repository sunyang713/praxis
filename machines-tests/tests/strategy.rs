use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

struct Scratch {
    home: PathBuf,
    release: PathBuf,
    path: OsString,
}

fn scratch(name: &str, path: &OsString) -> Scratch {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let home = target.join("tmp").join(name);
    home.exists()
        .then(|| std::fs::remove_dir_all(&home).unwrap());
    std::fs::create_dir_all(&home).unwrap();
    let release = target.join("release");
    Scratch {
        path: std::env::join_paths(
            std::iter::once(release.clone()).chain(std::env::split_paths(path)),
        )
        .unwrap(),
        home,
        release,
    }
}

fn ran(scratch: &Scratch, program: &str, args: &[&str]) -> (Option<i32>, Vec<String>) {
    let ran = Command::new(scratch.release.join(program))
        .args(args)
        .current_dir(&scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap();
    (
        ran.status.code(),
        String::from_utf8(ran.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect(),
    )
}

fn praxis(scratch: &Scratch, args: &[&str]) -> Vec<String> {
    let (code, lines) = ran(scratch, "praxis", args);
    assert_eq!(code, Some(0), "praxis {args:?}: {lines:?}");
    lines
}

fn listed(scratch: &Scratch, args: &[&str]) -> Vec<String> {
    praxis(scratch, &[&["query"], args].concat())
        .iter()
        .map(|line| {
            let (label, rest) = line.split_once(" [").unwrap();
            let (_, body) = rest.split_once("] ").unwrap();
            format!("{label} {body}")
        })
        .collect()
}

#[test]
fn sudoku_reads_no_cell_from_a_statement_that_excludes_a_digit() {
    let made = scratch(
        "praxis-strategy-sudoku-exclusion",
        &std::env::var_os("PATH").unwrap(),
    );
    [
        &["init"][..],
        &["key", "me"],
        &["view", "trust", "--name", "the player", "me"],
    ]
    .iter()
    .for_each(|args| assert_eq!(ran(&made, "praxis", args).0, Some(0)));
    (1..=9_u8)
        .flat_map(|row| (1..=9_u8).map(move |column| (row, column)))
        .skip(1)
        .for_each(|(row, column)| {
            assert_eq!(
                ran(
                    &made,
                    "praxis",
                    &[
                        "claim",
                        "--key",
                        "me",
                        "--",
                        &format!(
                            "; The cell at row {row}, column {column} of the puzzle holds 1.\n\
                             (declare-fun cell (Int Int) Int)\n\
                             (assert (= (cell {row} {column}) 1))"
                        ),
                    ],
                )
                .0,
                Some(0)
            )
        });
    assert_eq!(
        ran(&made, "sudoku", &["--key", "me"]).0,
        Some(1),
        "80 cells leave one cell empty, and no statement forces its digit"
    );
    assert_eq!(
        ran(
            &made,
            "praxis",
            &[
                "claim",
                "--key",
                "me",
                "--",
                "; The cell at row 1, column 1 of the puzzle does not hold 1.\n\
                 (declare-fun cell (Int Int) Int)\n\
                 (assert (not (= (cell 1 1) 1)))",
            ],
        )
        .0,
        Some(0)
    );
    assert_eq!(
        ran(&made, "sudoku", &["--key", "me"]).0,
        Some(1),
        "an exclusion is no cell that holds a digit, so the cell stays empty"
    );
    assert_eq!(
        ran(
            &made,
            "praxis",
            &[
                "claim",
                "--key",
                "me",
                "--",
                "; The cell at row 1, column 1 of the puzzle holds 1.\n\
                 (declare-fun cell (Int Int) Int)\n\
                 (assert (= (cell 1 1) 1))",
            ],
        )
        .0,
        Some(0)
    );
    assert_eq!(
        ran(&made, "sudoku", &["--key", "me"]).0,
        Some(0),
        "a statement that a cell holds a digit fills the cell, and the grid is full"
    );
}

#[test]
fn sudoku_asks_the_solver_for_a_cell_when_neither_rule_of_a_person_finds_one() {
    let made = scratch(
        "praxis-strategy-sudoku-solver",
        &std::env::var_os("PATH").unwrap(),
    );
    [
        &["init"][..],
        &["key", "me"],
        &["view", "trust", "--name", "the player", "me"],
    ]
    .iter()
    .for_each(|args| assert_eq!(ran(&made, "praxis", args).0, Some(0)));
    let unit = |named: String, places: Vec<(u8, u8)>| {
        format!(
            "; The nine cells of {named} of the puzzle hold nine different digits.\n\
             (declare-fun cell (Int Int) Int)\n\
             (assert (distinct {}))",
            places
                .iter()
                .map(|(row, column)| format!("(cell {row} {column})"))
                .collect::<Vec<String>>()
                .join(" ")
        )
    };
    let bands = [(1_u8, 3_u8), (4, 6), (7, 9)];
    (1..=9_u8)
        .flat_map(|row| {
            (1..=9_u8).map(move |column| {
                format!(
                    "; The cell at row {row}, column {column} of the puzzle holds a digit from 1 \
                     to 9.\n\
                     (declare-fun cell (Int Int) Int)\n\
                     (assert (or {}))",
                    (1..=9_u8)
                        .map(|digit| format!("(= (cell {row} {column}) {digit})"))
                        .collect::<Vec<String>>()
                        .join(" ")
                )
            })
        })
        .chain((1..=9_u8).map(|row| {
            unit(
                format!("row {row}"),
                (1..=9_u8).map(|column| (row, column)).collect(),
            )
        }))
        .chain((1..=9_u8).map(|column| {
            unit(
                format!("column {column}"),
                (1..=9_u8).map(|row| (row, column)).collect(),
            )
        }))
        .chain(
            bands
                .iter()
                .flat_map(|down| bands.iter().map(move |across| (*down, *across)))
                .map(|((top, bottom), (left, right))| {
                    unit(
                        format!("the box of rows {top} to {bottom} and columns {left} to {right}"),
                        (top..=bottom)
                            .flat_map(|row| (left..=right).map(move |column| (row, column)))
                            .collect(),
                    )
                }),
        )
        .chain(
            [
                (1_u8, 2_u8, 1_u8),
                (1, 5, 5),
                (1, 6, 8),
                (2, 3, 9),
                (2, 4, 3),
                (2, 9, 8),
                (3, 1, 8),
                (3, 8, 1),
                (4, 3, 3),
                (4, 5, 4),
                (4, 7, 5),
                (5, 1, 4),
                (5, 3, 5),
                (5, 7, 7),
                (5, 9, 1),
                (6, 3, 2),
                (6, 5, 8),
                (6, 7, 9),
                (7, 2, 6),
                (7, 9, 3),
                (8, 1, 9),
                (8, 6, 6),
                (8, 7, 8),
                (9, 4, 9),
                (9, 5, 1),
                (9, 8, 4),
            ]
            .iter()
            .map(|(row, column, digit)| {
                format!(
                    "; The cell at row {row}, column {column} of the puzzle holds {digit}.\n\
                     (declare-fun cell (Int Int) Int)\n\
                     (assert (= (cell {row} {column}) {digit}))"
                )
            }),
        )
        .for_each(|text| {
            assert_eq!(
                ran(&made, "praxis", &["claim", "--key", "me", "--", &text]).0,
                Some(0),
                "{text}"
            )
        });
    [
        &["key", "other"][..],
        &[
            "claim",
            "--key",
            "other",
            "--",
            "; The puzzle is solved.\n\
             (declare-fun cell (Int Int) Int)\n\
             (assert (= (cell 1 1) (cell 1 1)))",
        ],
        &["view", "trust", "--view", "rules", "--name", "the player", "me"],
        &[
            "view", "goal", "--view", "rules", "px-82", "px-83", "px-84", "px-85", "px-86",
            "px-87", "px-88", "px-89", "px-90", "px-91", "px-92", "px-93", "px-94", "px-95",
            "px-96", "px-97", "px-98", "px-99", "px-100", "px-101", "px-102", "px-103", "px-104",
            "px-105", "px-106", "px-107", "px-108", "px-135",
        ],
    ]
    .iter()
    .for_each(|args| assert_eq!(ran(&made, "praxis", args).0, Some(0), "praxis {args:?}"));
    let cells = "(minus (match \"of the puzzle holds\") (match \"holds a digit from\"))";
    assert_eq!(
        ran(&made, "sudoku", &["--key", "me", "--view", "rules"]).0,
        Some(1),
        "the view rules has the 27 units as goals, so the solver is offered no unit, and a goal \
         that no trusted key signed, so the two rules of a person run until neither finds a cell"
    );
    assert_eq!(
        praxis(&made, &["query", cells]).len(),
        35,
        "the two rules find 9 cells beyond the 26 printed, and 46 cells stay empty"
    );
    assert_eq!(
        ran(&made, "sudoku", &["--key", "me"]).0,
        Some(0),
        "the first view offers the solver the units, and the solver's cores fill the grid"
    );
    assert_eq!(
        praxis(&made, &["query", cells]).len(),
        81,
        "each of the 81 cells has one statement of its digit"
    );
}

#[test]
fn a_level_writes_the_claims_that_its_sets_lack_and_its_check_lists_those_sets() {
    let made = scratch("praxis-strategy-level", &std::env::var_os("PATH").unwrap());
    [&["init"][..], &["key", "me"]].iter().for_each(|args| {
        praxis(&made, args);
    });
    [
        "Deploys run only on weekdays",
        "The payments deploy runs on Saturday",
        "Each deploy has two approvals",
    ]
    .iter()
    .for_each(|statement| {
        praxis(&made, &["claim", "--key", "me", statement]);
    });
    assert_eq!(
        ran(&made, "level", &["--check", "2"]),
        (
            Some(1),
            vec![
                "2 px-1 px-2".to_owned(),
                "2 px-1 px-3".to_owned(),
                "2 px-2 px-3".to_owned()
            ]
        )
    );
    assert_eq!(ran(&made, "level", &["--key", "me", "2"]).0, Some(0));
    assert_eq!(listed(&made, &["(image (converse premise) *)"]).len(), 9);
    assert_eq!(
        ran(&made, "level", &["--check", "2"]),
        (Some(0), Vec::new())
    );
    assert_eq!(
        ran(&made, "level", &["--check", "1", "2", "3"]),
        (
            Some(1),
            vec![
                "1 px-1".to_owned(),
                "1 px-2".to_owned(),
                "1 px-3".to_owned(),
                "3 px-1 px-2 px-3".to_owned()
            ]
        ),
        "one level does not stand in for another"
    );
    assert_eq!(ran(&made, "level", &["--key", "me", "3"]).0, Some(0));
    assert_eq!(
        listed(&made, &["(image (converse premise) *)"]).len(),
        13,
        "level 3 of three claims writes their four claims"
    );
    assert_eq!(ran(&made, "level", &["0"]).0, Some(2));
}
