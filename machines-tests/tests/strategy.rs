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
