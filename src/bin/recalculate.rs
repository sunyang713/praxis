use praxis::strategy::{self, Options};
use praxis_core::{Claim, View, discover, last, open};
use praxis_kit::smt::{Declaration, Expr, Statement};
use praxis_z3::{Answer, Formula, Z3};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "usage: recalculate [--store DIR] [--key NAME] [--view NAME]";

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const BOUND: i64 = 10_000_000;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Cell {
    function: String,
    arguments: Vec<String>,
}

impl Cell {
    fn term(&self) -> String {
        format!("({} {})", self.function, self.arguments.join(" "))
    }

    fn month(&self) -> i64 {
        self.arguments
            .last()
            .and_then(|last| last.parse::<i64>().ok())
            .unwrap_or(i64::MAX)
    }
}

enum Role {
    Cell(Cell, i64),
    Rule(Vec<(Cell, BTreeSet<Cell>)>),
    Check(BTreeSet<Cell>),
    Other,
}

enum Task<'a> {
    Compute {
        rule: &'a String,
        cell: &'a Cell,
        choice: Vec<&'a String>,
    },
    Decide {
        check: &'a String,
        choice: Vec<&'a String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Written {
    Already,
    Not,
}

enum Ended {
    Wrote { claims: Vec<String>, said: String },
    Done(String),
}

type Definition<'a> = (&'a String, &'a Cell, &'a BTreeSet<Cell>);

fn given<'a>(options: &'a Options, flag: &str) -> Option<&'a str> {
    options.given.chunks(2).find_map(|pair| match pair {
        [named, value] if named == flag => Some(value.as_str()),
        _ => None,
    })
}

fn literal(value: i64) -> String {
    if value < 0 {
        format!("(- {})", value.unsigned_abs())
    } else {
        value.to_string()
    }
}

fn grouped(value: i64) -> String {
    let digits: Vec<char> = value.unsigned_abs().to_string().chars().collect();
    let body = digits
        .rchunks(3)
        .rev()
        .map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<String>>()
        .join(",");
    if value < 0 { format!("-{body}") } else { body }
}

fn monthly(argument: &str) -> String {
    argument
        .parse::<usize>()
        .ok()
        .and_then(|number| number.checked_sub(1))
        .and_then(|index| MONTHS.get(index))
        .map_or_else(|| format!("month {argument}"), |name| (*name).to_owned())
}

fn english(cell: &Cell, value: i64) -> String {
    match (cell.function.as_str(), cell.arguments.as_slice()) {
        ("earned", [line, at]) => format!(
            "In {}, the budget earns {} from {line}.",
            monthly(at),
            grouped(value)
        ),
        ("spent", [line, at]) => format!(
            "In {}, the budget spends {} on {line}.",
            monthly(at),
            grouped(value)
        ),
        ("cash", [at]) if at.as_str() == "0" => format!(
            "At the start of January, the budget holds {} in cash.",
            grouped(value)
        ),
        ("cash", [at]) if value < 0 => format!(
            "At the end of {}, the budget is {} short of cash.",
            monthly(at),
            grouped(-value)
        ),
        ("cash", [at]) => format!(
            "At the end of {}, the budget holds {} in cash.",
            monthly(at),
            grouped(value)
        ),
        ("rate", [at]) => format!("In {}, the rate is {} percent.", monthly(at), grouped(value)),
        ("total", [line]) => format!(
            "The total of {line} over all the months of the budget is {}.",
            grouped(value)
        ),
        _ => format!("{} is {}.", cell.term(), grouped(value)),
    }
}

fn stated(cell: &Cell, value: i64, declarations: &[Declaration]) -> String {
    let named: BTreeSet<&str> = std::iter::once(cell.function.as_str())
        .chain(cell.arguments.iter().map(String::as_str))
        .collect();
    let sorts: BTreeSet<&str> = declarations
        .iter()
        .flat_map(|declaration| match declaration {
            Declaration::Function {
                name,
                domain,
                range,
            } if named.contains(name.as_str()) => domain
                .iter()
                .chain([range])
                .filter_map(|sort| match sort {
                    Expr::Symbol(sort) => Some(sort.as_str()),
                    Expr::Keyword(_) | Expr::Literal(_) | Expr::List(_) => None,
                })
                .collect::<Vec<&str>>(),
            Declaration::Function { .. } | Declaration::Sort { .. } => Vec::new(),
        })
        .collect();
    let kept: Vec<String> = declarations
        .iter()
        .filter(|declaration| match declaration {
            Declaration::Sort { name, .. } => sorts.contains(name.as_str()),
            Declaration::Function { name, .. } => named.contains(name.as_str()),
        })
        .map(ToString::to_string)
        .collect();
    format!(
        "; {}\n{}\n(assert (= {} {}))",
        english(cell, value),
        kept.join("\n"),
        cell.term(),
        literal(value)
    )
}

fn functions(statement: &Statement) -> BTreeMap<&str, usize> {
    statement
        .declarations
        .iter()
        .filter_map(|declaration| match declaration {
            Declaration::Function { name, domain, .. } if !domain.is_empty() => {
                Some((name.as_str(), domain.len()))
            }
            Declaration::Function { .. } | Declaration::Sort { .. } => None,
        })
        .collect()
}

fn atom(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Symbol(text) | Expr::Literal(text) => Some(text.clone()),
        Expr::Keyword(_) | Expr::List(_) => None,
    }
}

fn termed(expr: &Expr, declared: &BTreeMap<&str, usize>) -> Option<Cell> {
    match expr {
        Expr::List(items) => match items.as_slice() {
            [Expr::Symbol(function), arguments @ ..]
                if declared.get(function.as_str()) == Some(&arguments.len()) =>
            {
                arguments
                    .iter()
                    .map(atom)
                    .collect::<Option<Vec<String>>>()
                    .map(|arguments| Cell {
                        function: function.clone(),
                        arguments,
                    })
            }
            _ => None,
        },
        Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) => None,
    }
}

fn amount(expr: &Expr) -> Option<i64> {
    match expr {
        Expr::Literal(text) => text.parse::<i64>().ok(),
        Expr::List(items) => match items.as_slice() {
            [Expr::Symbol(minus), Expr::Literal(text)] if minus.as_str() == "-" => {
                text.parse::<i64>().ok().map(|value| -value)
            }
            _ => None,
        },
        Expr::Symbol(_) | Expr::Keyword(_) => None,
    }
}

fn mentioned(expr: &Expr, declared: &BTreeMap<&str, usize>) -> BTreeSet<Cell> {
    termed(expr, declared).map_or_else(
        || match expr {
            Expr::List(items) => items
                .iter()
                .flat_map(|item| mentioned(item, declared))
                .collect(),
            Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) => BTreeSet::new(),
        },
        |found| BTreeSet::from([found]),
    )
}

fn defined(part: &Expr, declared: &BTreeMap<&str, usize>) -> Option<(Cell, BTreeSet<Cell>)> {
    match part {
        Expr::List(items) => match items.as_slice() {
            [Expr::Symbol(equals), left, right]
                if equals.as_str() == "=" && amount(right).is_none() =>
            {
                termed(left, declared).map(|cell| (cell, mentioned(right, declared)))
            }
            _ => None,
        },
        Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) => None,
    }
}

fn role(statement: &Statement) -> Role {
    let declared = functions(statement);
    let checked = || {
        let read: BTreeSet<Cell> = statement
            .assertions
            .iter()
            .flat_map(|assertion| mentioned(assertion, &declared))
            .collect();
        if read.is_empty() {
            Role::Other
        } else {
            Role::Check(read)
        }
    };
    match statement.assertions.as_slice() {
        [Expr::List(items)] => match items.as_slice() {
            [Expr::Symbol(equals), left, right] if equals.as_str() == "=" => {
                match (termed(left, &declared), amount(right)) {
                    (Some(cell), Some(value)) => Role::Cell(cell, value),
                    _ => checked(),
                }
            }
            [Expr::Symbol(and), parts @ ..] if and.as_str() == "and" && !parts.is_empty() => parts
                .iter()
                .map(|part| defined(part, &declared))
                .collect::<Option<Vec<(Cell, BTreeSet<Cell>)>>>()
                .map_or_else(checked, Role::Rule),
            _ => checked(),
        },
        _ => checked(),
    }
}

fn formulas<'z>(z3: &'z Z3, read: &View, ids: &[&String]) -> Result<Vec<Formula<'z>>, String> {
    ids.iter()
        .map(|id| {
            let label = praxis::label(read, id.as_str());
            read.claims
                .get(*id)
                .ok_or_else(|| format!("no claim {label}"))
                .and_then(|entry| {
                    std::str::from_utf8(&entry.statement).map_err(|e| format!("{label}: {e}"))
                })
                .and_then(|text| {
                    z3.read(text)
                        .map_err(|e| format!("{label} is not SMT-LIB that z3 reads: {e}"))
                })
        })
        .collect()
}

fn scripted(statements: &[&Statement], cell: &Cell) -> String {
    let declarations: Vec<String> = statements
        .iter()
        .flat_map(|statement| statement.declarations.iter().map(ToString::to_string))
        .fold(Vec::new(), |seen: Vec<String>, line| {
            if seen.contains(&line) {
                seen
            } else {
                seen.into_iter().chain([line]).collect()
            }
        });
    let assertions: Vec<String> = statements
        .iter()
        .flat_map(|statement| {
            statement
                .assertions
                .iter()
                .map(|assertion| format!("(assert {assertion})"))
        })
        .collect();
    format!(
        "(set-option :produce-models true)\n{}\n{}\n(check-sat)\n(get-value ({}))\n",
        declarations.join("\n"),
        assertions.join("\n"),
        cell.term()
    )
}

fn evaluated(said: &str, term: &str) -> Option<i64> {
    let digits = |text: &str| -> Option<i64> {
        text.split(|c: char| !c.is_ascii_digit())
            .next()
            .and_then(|number| number.parse::<i64>().ok())
    };
    said.split_once(term).and_then(|(_, rest)| {
        let rest = rest.trim_start();
        rest.strip_prefix("(- ").map_or_else(
            || digits(rest),
            |negative| digits(negative).map(|value| -value),
        )
    })
}

fn valued(
    z3: &Z3,
    premises: &[Formula<'_>],
    statements: &[&Statement],
    declared: &str,
    cell: &Cell,
) -> Result<(i64, Vec<usize>, usize), String> {
    let asked = |relation: &str, value: i64| {
        z3.read(&format!(
            "{declared}\n(assert ({relation} {} {}))",
            cell.term(),
            literal(value)
        ))
        .and_then(|conclusion| z3.decide(premises, Some(conclusion)))
    };
    let below = |value: i64| -> Result<bool, String> {
        match asked("<=", value)? {
            Answer::Unsatisfiable(_) => Ok(true),
            Answer::Satisfiable => Ok(false),
            Answer::Unknown(reason) => Err(format!(
                "z3 answered unknown ({reason}) on whether {} is at most {value}",
                cell.term()
            )),
        }
    };
    let searched = || -> Result<(i64, usize), String> {
        let bounded = below(BOUND)? && !below(-BOUND)?;
        bounded
            .then_some(((-BOUND, BOUND), 2_usize))
            .ok_or_else(|| {
                format!(
                    "the premises keep {} within no bound of {BOUND}",
                    cell.term()
                )
            })
            .and_then(|start| {
                (0..64).try_fold(start, |((low, high), checks), _| {
                    if high - low <= 1 {
                        Ok(((low, high), checks))
                    } else {
                        let middle = low + (high - low) / 2;
                        below(middle).map(|held| {
                            (
                                if held { (low, middle) } else { (middle, high) },
                                checks + 1,
                            )
                        })
                    }
                })
            })
            .map(|((_, high), checks)| (high, checks))
    };
    let (value, checks) = z3
        .eval(&scripted(statements, cell))
        .ok()
        .and_then(|said| evaluated(&said, &cell.term()))
        .map_or_else(searched, |value| Ok((value, 1)))?;
    match asked("=", value)? {
        Answer::Unsatisfiable(core) => Ok((value, core, checks + 1)),
        Answer::Satisfiable => Err(format!(
            "the premises do not force {}: it can differ from {value}",
            cell.term()
        )),
        Answer::Unknown(reason) => Err(format!(
            "z3 answered unknown ({reason}) on whether {} is {value}",
            cell.term()
        )),
    }
}

fn choices<'a>(
    reads: &BTreeSet<Cell>,
    held: &BTreeMap<&'a Cell, Vec<&'a String>>,
    bases: &BTreeMap<&'a String, BTreeSet<&'a String>>,
    key_of: &BTreeMap<&'a String, &'a Cell>,
) -> Vec<Vec<&'a String>> {
    reads
        .iter()
        .fold(
            vec![(Vec::new(), BTreeMap::new())],
            |partials: Vec<(Vec<&'a String>, BTreeMap<&'a Cell, &'a String>)>, key| {
                partials
                    .iter()
                    .flat_map(|(chosen, inputs)| {
                        held.get(key)
                            .into_iter()
                            .flatten()
                            .filter_map(|candidate| {
                                let basis = bases.get(*candidate)?;
                                basis
                                    .iter()
                                    .all(|input| {
                                        key_of.get(*input).is_none_or(|of| {
                                            inputs.get(*of).is_none_or(|was| was == input)
                                        })
                                    })
                                    .then(|| {
                                        (
                                            chosen
                                                .iter()
                                                .copied()
                                                .chain([*candidate])
                                                .collect::<Vec<&'a String>>(),
                                            inputs
                                                .iter()
                                                .map(|(of, input)| (*of, *input))
                                                .chain(basis.iter().filter_map(|input| {
                                                    key_of.get(*input).map(|of| (*of, *input))
                                                }))
                                                .collect::<BTreeMap<&'a Cell, &'a String>>(),
                                        )
                                    })
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect()
            },
        )
        .into_iter()
        .map(|(chosen, _)| chosen)
        .collect()
}

fn written(
    read: &View,
    offered: &BTreeSet<&String>,
    concludes: &dyn Fn(&String) -> bool,
    refuting: Option<&String>,
) -> Written {
    let concluded = read.claims.values().any(|entry| {
        !entry.premises.is_empty()
            && entry.conclusion.as_ref().is_some_and(concludes)
            && entry
                .premises
                .iter()
                .all(|premise| offered.contains(premise))
    });
    let refuted = refuting.is_some_and(|check| {
        read.claims.values().any(|entry| {
            entry.conclusion.is_none()
                && entry.premises.contains(check)
                && entry
                    .premises
                    .iter()
                    .all(|premise| premise == check || offered.contains(premise))
        })
    });
    if concluded || refuted {
        Written::Already
    } else {
        Written::Not
    }
}

fn turn(
    options: &Options,
    start: &Path,
    clock: &dyn Fn() -> Instant,
    disk: praxis::Disk<'_>,
) -> Result<Ended, Box<dyn Error>> {
    let (dir, lacking) = discover(
        start,
        &match given(options, "--store") {
            Some(dir) => vec![start.join(dir)],
            None => Vec::new(),
        },
        |dir| (dir.to_owned(), Vec::new()),
        |said| (start.to_owned(), vec![said]),
    );
    if let [said, ..] = lacking.as_slice() {
        return Err(Box::<dyn Error>::from(said.clone()));
    }
    let me = praxis::signer(
        &dir,
        given(options, "--key").unwrap_or_default(),
        disk,
        Ok,
        Err,
    );
    let trusted = praxis::trusted(&dir, given(options, "--view").unwrap_or(praxis::FIRST_VIEW))?;
    let mut store = open(&dir)?;
    let read = praxis::read(&store, &last(&store)?, &trusted)?;
    let accepted = read.sets.get("accepted").cloned().unwrap_or_default();
    let number = |id: &String| read.numbers.get(id).copied().unwrap_or(usize::MAX);
    let parsed = praxis_kit::statements(&read.claims);
    let known: BTreeMap<(usize, &String), Role> = parsed
        .iter()
        .map(|(id, _, statement)| ((number(id), id), role(statement)))
        .collect();
    let cells: Vec<(&String, &Cell, i64)> = known
        .iter()
        .filter_map(|((_, id), role)| match role {
            Role::Cell(cell, value) => Some((*id, cell, *value)),
            Role::Rule(_) | Role::Check(_) | Role::Other => None,
        })
        .collect();
    let key_of: BTreeMap<&String, &Cell> = cells.iter().map(|(id, cell, _)| (*id, *cell)).collect();
    let signed: BTreeSet<&String> = read.accept.iter().map(|(claim, _)| claim).collect();
    let bases = cells.iter().fold(
        BTreeMap::<&String, BTreeSet<&String>>::new(),
        |bases, (id, _, _)| {
            let step = read
                .conclusion
                .iter()
                .filter(|(step, concluded)| concluded == *id && accepted.contains(step))
                .map(|(step, _)| step)
                .min_by_key(|step| number(step));
            let basis: BTreeSet<&String> = match (
                signed.contains(id),
                step.and_then(|step| read.claims.get(step)),
            ) {
                (false, Some(entry)) => entry
                    .premises
                    .iter()
                    .filter_map(|premise| bases.get(premise))
                    .flatten()
                    .copied()
                    .collect(),
                (true, _) | (false, None) => BTreeSet::from([*id]),
            };
            bases.into_iter().chain([(*id, basis)]).collect()
        },
    );
    let held: BTreeMap<&Cell, Vec<&String>> = cells
        .iter()
        .filter(|(id, _, _)| accepted.contains(*id))
        .map(|(_, cell, _)| *cell)
        .collect::<BTreeSet<&Cell>>()
        .into_iter()
        .map(|cell| {
            (
                cell,
                cells
                    .iter()
                    .filter(|(id, other, _)| *other == cell && accepted.contains(*id))
                    .map(|(id, _, _)| *id)
                    .collect(),
            )
        })
        .collect();
    let definitions: BTreeMap<(i64, usize, usize), Definition<'_>> = known
        .iter()
        .filter_map(|((at, id), role)| match role {
            Role::Rule(defined) => accepted.contains(*id).then_some((*at, *id, defined)),
            Role::Cell(..) | Role::Check(_) | Role::Other => None,
        })
        .flat_map(|(at, rule, defined)| {
            defined
                .iter()
                .enumerate()
                .map(move |(index, (cell, reads))| ((cell.month(), at, index), (rule, cell, reads)))
        })
        .collect();
    let computing = definitions.values().find_map(|(rule, cell, reads)| {
        choices(reads, &held, &bases, &key_of)
            .into_iter()
            .find(|choice| {
                let offered: BTreeSet<&String> = choice.iter().copied().chain([*rule]).collect();
                written(
                    &read,
                    &offered,
                    &|conclusion| key_of.get(conclusion) == Some(cell),
                    None,
                ) == Written::Not
            })
            .map(|choice| Task::Compute {
                rule,
                cell,
                choice,
            })
    });
    let deciding = || {
        known
            .iter()
            .filter_map(|((_, id), role)| match role {
                Role::Check(reads) => (!read.aside.contains(*id)).then_some((*id, reads)),
                Role::Cell(..) | Role::Rule(_) | Role::Other => None,
            })
            .find_map(|(check, reads)| {
                choices(reads, &held, &bases, &key_of)
                    .into_iter()
                    .find(|choice| {
                        let offered: BTreeSet<&String> = choice.iter().copied().collect();
                        written(
                            &read,
                            &offered,
                            &|conclusion| conclusion == check,
                            Some(check),
                        ) == Written::Not
                    })
                    .map(|choice| Task::Decide { check, choice })
            })
    };
    let task = computing.or_else(deciding);
    let z3 = Z3::new()?;
    let mut wrote = |entry: Claim| -> Result<String, Box<dyn Error>> {
        let me = me.as_ref().map_err(Clone::clone)?;
        Ok(praxis::by(me, |by| praxis_core::claim(&mut store, &entry, by))?)
    };
    match task {
        None => Ok(Ended::Done(
            "recalculated: each formula and each check that the accepted cells allow is computed"
                .to_owned(),
        )),
        Some(Task::Compute { rule, cell, choice }) => {
            let offered: Vec<&String> = std::iter::once(rule).chain(choice).collect();
            let statements: Vec<&Statement> = offered
                .iter()
                .filter_map(|id| {
                    parsed
                        .iter()
                        .find(|(of, ..)| of == *id)
                        .map(|(.., statement)| statement)
                })
                .collect();
            let declarations: Vec<Declaration> = statements
                .first()
                .map(|statement| statement.declarations.clone())
                .unwrap_or_default();
            let declared = declarations
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<String>>()
                .join("\n");
            let began = clock();
            let premises = formulas(&z3, &read, &offered)?;
            let (value, core, checks) = valued(&z3, &premises, &statements, &declared, cell)?;
            let took = began.elapsed();
            let used: BTreeSet<String> = core
                .iter()
                .filter_map(|at| offered.get(*at).map(|id| (*id).clone()))
                .collect();
            let concluded = wrote(Claim {
                statement: stated(cell, value, &declarations).into_bytes(),
                premises: BTreeSet::new(),
                conclusion: None,
            })?;
            let step = wrote(Claim {
                statement: Vec::new(),
                premises: used.clone(),
                conclusion: Some(concluded),
            })?;
            Ok(Ended::Wrote {
                claims: vec![step],
                said: format!(
                    "{} is {}, from {} of {} statements; z3 took {:.1} ms in {checks} checks",
                    cell.term(),
                    grouped(value),
                    used.len(),
                    offered.len(),
                    took.as_secs_f64() * 1000.0
                ),
            })
        }
        Some(Task::Decide { check, choice }) => {
            let began = clock();
            let label = praxis::label(&read, check);
            let premises = formulas(&z3, &read, &choice)?;
            let asserted = formulas(&z3, &read, &[check])?;
            match z3.decide(&premises, asserted.first().copied())? {
                Answer::Unsatisfiable(core) => {
                    let used: BTreeSet<String> = core
                        .iter()
                        .filter_map(|at| choice.get(*at).map(|id| (*id).clone()))
                        .collect();
                    let step = wrote(Claim {
                        statement: Vec::new(),
                        premises: used.clone(),
                        conclusion: Some(check.clone()),
                    })?;
                    Ok(Ended::Wrote {
                        claims: vec![step],
                        said: format!(
                            "the check {label} holds by {} of {} cells; z3 took {:.1} ms",
                            used.len(),
                            choice.len(),
                            began.elapsed().as_secs_f64() * 1000.0
                        ),
                    })
                }
                Answer::Satisfiable => {
                    let step = wrote(Claim {
                        statement: Vec::new(),
                        premises: choice.iter().map(|id| (*id).clone()).collect(),
                        conclusion: Some(check.clone()),
                    })?;
                    let together: Vec<Formula<'_>> =
                        premises.iter().chain(&asserted).copied().collect();
                    let named: Vec<&String> = choice.iter().copied().chain([check]).collect();
                    match z3.decide(&together, None)? {
                        Answer::Unsatisfiable(core) => {
                            let clashing: BTreeSet<String> = core
                                .iter()
                                .filter_map(|at| named.get(*at).map(|id| (*id).clone()))
                                .collect();
                            let not = wrote(Claim {
                                statement: Vec::new(),
                                premises: clashing.clone(),
                                conclusion: None,
                            })?;
                            Ok(Ended::Wrote {
                                claims: vec![step, not],
                                said: format!(
                                    "the check {label} fails: {} of its {} cells cannot hold with it",
                                    clashing.len().saturating_sub(1),
                                    choice.len()
                                ),
                            })
                        }
                        Answer::Satisfiable => Ok(Ended::Wrote {
                            claims: vec![step],
                            said: format!(
                                "the check {label} does not follow from its {} cells",
                                choice.len()
                            ),
                        }),
                        Answer::Unknown(reason) => Err(format!(
                            "z3 answered unknown ({reason}) on whether the check {label} can hold"
                        )
                        .into()),
                    }
                }
                Answer::Unknown(reason) => {
                    Err(format!("z3 answered unknown ({reason}) on the check {label}").into())
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    strategy::main(
        "recalculate",
        USAGE,
        &args,
        &std::env::current_dir().unwrap(),
        &|file| match std::fs::read(file) {
            Ok(bytes) => (vec![bytes], String::new()),
            Err(e) => (Vec::new(), format!("{}: {e}", file.display())),
        },
        &|dir, name| {
            std::fs::create_dir_all(dir).unwrap();
            let held = std::fs::File::options()
                .append(true)
                .create(true)
                .open(dir.join(name))
                .unwrap();
            held.lock().unwrap();
            (vec![held], String::new())
        },
        &|line| println!("{line}"),
        &|said| eprintln!("{said}"),
        &|options, start, disk, wrote, ended| match turn(options, start, &Instant::now, disk) {
            Ok(Ended::Wrote { claims, said }) => wrote(claims, said),
            Ok(Ended::Done(said)) => ended(ExitCode::SUCCESS, said),
            Err(e) => ended(ExitCode::from(2), format!("recalculate: {e}")),
        },
    )
}
