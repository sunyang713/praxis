use std::process::{Command, Stdio};

#[test]
fn the_rules_of_sudoku_prove_each_kind_of_link_and_no_incorrect_link() {
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-sudoku");
    std::fs::create_dir_all(&dir).unwrap();
    let exit = |name: &str, premises: Vec<String>, conclusion: Vec<String>| {
        let file = dir.join(name);
        std::fs::write(
            &file,
            premises
                .iter()
                .map(|text| ("premise", text))
                .chain(conclusion.iter().map(|text| ("conclusion", text)))
                .map(|(word, text)| format!("{word}{text}"))
                .collect::<String>(),
        )
        .unwrap();
        Command::new(std::fs::canonicalize("../examples/sudoku/machines/rules-of-sudoku").unwrap())
            .stdin(Stdio::from(std::fs::File::open(&file).unwrap()))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .code()
            .unwrap()
    };
    let holds = |row: usize, column: usize, digit: usize| {
        format!(" 50\nThe cell at row {row}, column {column} of the puzzle holds {digit}.")
    };
    let lacks = |row: usize, column: usize, digit: usize| {
        format!(" 58\nThe cell at row {row}, column {column} of the puzzle does not hold {digit}.")
    };
    let ranged = |row: usize, column: usize| {
        format!(
            " 68\nThe cell at row {row}, column {column} of the puzzle holds a digit from 1 to 9."
        )
    };
    let across = |row: usize| {
        format!(" 65\nThe nine cells of row {row} of the puzzle hold nine different digits.")
    };
    let given = |[row, column, digit]: [usize; 3],
                 [down, over, other]: [usize; 3],
                 length: usize,
                 verb: &str| {
        format!(
            " {length}\nIf the cell at row {row}, column {column} of the puzzle holds {digit}, \
             then the cell at row {down}, column {over} of the puzzle {verb} {other}."
        )
    };
    let then_holds = |first: [usize; 3], then: [usize; 3]| given(first, then, 109, "holds");
    let then_lacks =
        |first: [usize; 3], then: [usize; 3]| given(first, then, 117, "does not hold");
    let goal = || {
        " 264\nThe 81 cells of the puzzle hold a solution of it: each cell holds one digit from 1 \
         to 9, the nine cells of each row, each column, and each box of three rows and three \
         columns hold nine different digits, and each cell that the puzzle prints holds its \
         printed digit."
            .to_owned()
    };
    let cells = || -> Vec<String> {
        [
            [8, 1, 4, 7, 9, 5, 6, 2, 3],
            [2, 6, 3, 4, 1, 8, 9, 5, 7],
            [5, 9, 7, 3, 6, 2, 1, 8, 4],
            [7, 8, 9, 6, 5, 3, 2, 4, 1],
            [3, 5, 6, 1, 2, 4, 8, 7, 9],
            [4, 2, 1, 9, 8, 7, 5, 3, 6],
            [1, 3, 2, 8, 4, 9, 7, 6, 5],
            [6, 7, 5, 2, 3, 1, 4, 9, 8],
            [9, 4, 8, 5, 7, 6, 3, 1, 2],
        ]
        .iter()
        .zip(1..)
        .flat_map(|(line, row)| {
            line.iter()
                .zip(1..)
                .map(move |(digit, column)| holds(row, column, *digit))
        })
        .collect()
    };
    assert_eq!(
        exit(
            "exclusion",
            vec![across(1), holds(1, 1, 8)],
            vec![lacks(1, 5, 8)]
        ),
        0,
        "the rules prove an exclusion from a row and a cell of the row that holds the digit"
    );
    assert_eq!(
        exit(
            "one-digit-left",
            std::iter::once(ranged(2, 1))
                .chain([1, 3, 4, 5, 6, 7, 8, 9].map(|digit| lacks(2, 1, digit)))
                .collect(),
            vec![holds(2, 1, 2)]
        ),
        0,
        "the rules prove a cell from its nine digits and its eight exclusions"
    );
    assert_eq!(
        exit(
            "one-place-left",
            [
                across(1),
                holds(1, 1, 8),
                holds(1, 2, 1),
                holds(1, 7, 6),
                holds(1, 9, 3)
            ]
            .into_iter()
            .chain([3, 4, 5, 6, 8].map(|column| ranged(1, column)))
            .chain([4, 5, 6, 8].map(|column| lacks(1, column, 4)))
            .collect(),
            vec![holds(1, 3, 4)]
        ),
        0,
        "the rules prove a cell as the one place that its row leaves a digit"
    );
    assert_eq!(
        exit(
            "clash",
            vec![across(1), holds(1, 3, 4), holds(1, 4, 4)],
            Vec::new()
        ),
        0,
        "the rules prove the NOT of a row and two cells of the row that hold one digit"
    );
    assert_eq!(
        exit(
            "conditional",
            vec![across(3)],
            vec![then_lacks([3, 9, 7], [3, 5, 7])]
        ),
        0,
        "the rules prove from a row that if one of its cells holds a digit, then another of \
         its cells does not hold that digit"
    );
    assert_eq!(
        exit(
            "syllogism",
            vec![
                then_holds([7, 1, 2], [7, 5, 7]),
                then_lacks([7, 5, 7], [7, 3, 7])
            ],
            vec![then_lacks([7, 1, 2], [7, 3, 7])]
        ),
        0,
        "the rules prove a conditional from two conditionals that share their middle sentence"
    );
    assert_eq!(
        exit(
            "digit-under-an-antecedent",
            std::iter::once(ranged(7, 5))
                .chain([1, 3, 4, 5, 6, 8, 9].map(|digit| lacks(7, 5, digit)))
                .chain([then_lacks([7, 1, 2], [7, 5, 2])])
                .collect(),
            vec![then_holds([7, 1, 2], [7, 5, 7])]
        ),
        0,
        "the rules prove that under an antecedent a cell holds its ninth digit, from its nine \
         digits, seven exclusions, and an eighth exclusion under that antecedent"
    );
    assert_eq!(
        exit(
            "modus-tollens",
            vec![then_holds([7, 1, 2], [2, 8, 1]), lacks(2, 8, 1)],
            vec![lacks(7, 1, 2)]
        ),
        0,
        "the rules prove the denial of an antecedent from a conditional and the denial of its \
         consequent"
    );
    assert_eq!(
        exit("goal", cells(), vec![goal()]),
        0,
        "the rules prove the goal from the 81 cells of the solution"
    );
    assert_ne!(
        exit(
            "another-row",
            vec![across(2), holds(1, 1, 8)],
            vec![lacks(1, 5, 8)]
        ),
        0,
        "the rules prove no exclusion from a row that the two cells do not share"
    );
    assert_ne!(
        exit(
            "clash-of-two-digits",
            vec![across(1), holds(1, 3, 4), holds(1, 4, 5)],
            Vec::new()
        ),
        0,
        "the rules prove no NOT of a row and two cells of the row that hold two digits"
    );
    assert_ne!(
        exit(
            "clash-in-another-row",
            vec![across(2), holds(1, 3, 4), holds(1, 4, 4)],
            Vec::new()
        ),
        0,
        "the rules prove no NOT of two cells and a row that the two cells do not share"
    );
    assert_ne!(
        exit(
            "goal-of-80-cells",
            cells().into_iter().skip(1).collect(),
            vec![goal()]
        ),
        0,
        "the rules prove no goal from 80 cells, since the cell left out may hold anything"
    );
    assert_ne!(
        exit(
            "conditional-of-another-row",
            vec![across(2)],
            vec![then_lacks([3, 9, 7], [3, 5, 7])]
        ),
        0,
        "the rules prove no conditional from a row that its two cells do not share"
    );
    assert_ne!(
        exit(
            "syllogism-of-two-middles",
            vec![
                then_holds([7, 1, 2], [7, 5, 7]),
                then_lacks([7, 5, 8], [7, 3, 8])
            ],
            vec![then_lacks([7, 1, 2], [7, 3, 8])]
        ),
        0,
        "the rules prove no conditional from two conditionals whose middle sentences differ"
    );
    assert_ne!(
        exit(
            "consequent-affirmed",
            vec![then_holds([7, 1, 2], [2, 8, 1]), holds(2, 8, 1)],
            vec![holds(7, 1, 2)]
        ),
        0,
        "the rules prove no antecedent from a conditional and its consequent"
    );
    assert_ne!(
        exit(
            "guess",
            [1, 2]
                .into_iter()
                .flat_map(|column| {
                    std::iter::once(ranged(1, column))
                        .chain([3, 4, 5, 6, 7, 8, 9].map(|digit| lacks(1, column, digit)))
                })
                .chain([1, 2].into_iter().flat_map(|first| {
                    [1, 2].map(|then| then_holds([1, 1, first], [1, 2, then]))
                }))
                .collect(),
            Vec::new()
        ),
        0,
        "the rules prove no NOT that only a guess of a digit decides, since they search no \
         filling"
    );
    assert_ne!(
        exit(
            "another-sentence",
            vec![
                across(1),
                holds(1, 1, 8),
                " 18\nSocrates is a man.".to_owned()
            ],
            vec![lacks(1, 5, 8)]
        ),
        0,
        "the rules prove no claim with a sentence of a form that they do not know"
    );
}
