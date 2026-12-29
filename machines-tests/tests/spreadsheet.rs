use std::process::{Command, Stdio};

#[test]
fn the_workbooks_arithmetic_proves_each_kind_of_link_and_no_incorrect_link() {
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-spreadsheet");
    std::fs::create_dir_all(&dir).unwrap();
    let exit = |name: &str, premises: &[&str], conclusion: &[&str]| {
        let file = dir.join(name);
        std::fs::write(
            &file,
            [
                premises
                    .iter()
                    .map(|text| format!("premise{text}"))
                    .collect::<String>(),
                conclusion
                    .iter()
                    .map(|text| format!("conclusion{text}"))
                    .collect::<String>(),
            ]
            .concat(),
        )
        .unwrap();
        Command::new("../examples/spreadsheet/machines/workbook-arithmetic")
            .stdin(Stdio::from(std::fs::File::open(&file).unwrap()))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .code()
            .unwrap()
    };
    let sold = " 45\nIn March, the budget earns 10,000 from sales.";
    let share = " 101\nIn each month, the budget spends on ingredients 30 percent of what it earns \
                 from sales, rounded down.";
    let flour = " 49\nIn March, the budget spends 3,000 on ingredients.";
    let rate = " 62\nIn March, the budget sets tax aside at 8 percent of its sales.";
    let levy = " 145\nIn each month, the budget spends on tax the rate at which it sets tax aside \
                in that month, in percent, of what it earns from sales, rounded down.";
    let tax = " 39\nIn March, the budget spends 800 on tax.";
    let before = " 55\nAt the end of February, the budget holds 1,050 in cash.";
    let after = " 50\nAt the end of March, the budget holds 850 in cash.";
    let floor = " 86\nAt the end of every month from February to March, the budget holds at least \
                 0 in cash.";
    let short = " 53\nAt the end of March, the budget is 390 short of cash.";
    assert_eq!(
        exit("share", &[share, sold], &[flour]),
        0,
        "the arithmetic proves a share of a line from its formula and what the line earns"
    );
    assert_eq!(
        exit("tax", &[levy, rate, sold], &[tax]),
        0,
        "the arithmetic proves the tax of a month from its formula, the rate, and the sales"
    );
    assert_eq!(
        exit(
            "cash",
            &[
                " 175\nAt the end of each month, the budget holds the cash that it held when the \
                 month began, plus what it earns from sales, less what it spends on rent, wages, \
                 ingredients, and tax.",
                before,
                sold,
                " 42\nIn March, the budget spends 2,400 on rent.",
                " 43\nIn March, the budget spends 4,000 on wages.",
                flour,
                tax
            ],
            &[after]
        ),
        0,
        "the arithmetic proves the cash at the end of a month from its formula, the cash before \
         it, and what the month earns and spends"
    );
    assert_eq!(
        exit(
            "total",
            &[
                " 182\nFrom February to March, the total of a line is the sum of what the budget \
                 earns from it in each month, for sales, and the sum of what the budget spends on \
                 it in each month, for rent.",
                " 47\nIn February, the budget earns 8,500 from sales.",
                sold
            ],
            &[" 53\nFrom February to March, the total of sales is 18,500."]
        ),
        0,
        "the arithmetic proves the total of a line from its formula and the line's months"
    );
    assert_eq!(
        exit("floor", &[before, after], &[floor]),
        0,
        "the arithmetic proves the check on the cash from the cash of each of its months"
    );
    assert_eq!(
        exit(
            "rate",
            &[
                " 65\nIn February, the budget sets tax aside at 8 percent of its sales.",
                rate
            ],
            &[" 76\nThe budget sets tax aside at one rate in every month from February to March."]
        ),
        0,
        "the arithmetic proves the check on the rate from the rate of each of its months"
    );
    assert_eq!(
        exit(
            "balance",
            &[
                before,
                " 50\nFrom March to March, the total of sales is 10,000.",
                " 48\nFrom March to March, the total of rent is 2,400.",
                " 52\nAt the end of March, the budget holds 8,650 in cash."
            ],
            &[
                " 155\nFrom March to March, the budget balances: the cash at the start of March \
                 and the total of sales come to the total of rent and the cash at the end of \
                 March."
            ]
        ),
        0,
        "the arithmetic proves the balance from the cash at both ends and the totals"
    );
    assert_eq!(
        exit("short", &[short, floor], &[]),
        0,
        "the arithmetic proves the NOT of a month's cash below 0 and the check on the cash"
    );
    assert_ne!(
        exit("short-floor", &[short], &[floor]),
        0,
        "the arithmetic proves no check on the cash from a month's cash below 0, a link that \
         the strategy writes"
    );
    assert_ne!(
        exit("another-cell", &[share, sold], &[tax]),
        0,
        "the arithmetic proves no tax from the formula of another line"
    );
    assert_ne!(
        exit("no-rate", &[levy, sold], &[tax]),
        0,
        "the arithmetic proves no tax from its formula and the sales without the month's rate"
    );
    assert_ne!(
        exit(
            "another-sentence",
            &[share, sold, " 18\nSocrates is a man."],
            &[flour]
        ),
        0,
        "the arithmetic proves no claim with a sentence of a form that it does not know"
    );
}
