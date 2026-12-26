use praxis::strategy::{self, Options};
use praxis_core::{Claim, View, discover, last, open};
use praxis_z3::{Answer, Formula, Z3};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "usage: sudoku [--store DIR] [--key NAME] [--view NAME]";

const NINE: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

#[derive(Clone, Copy)]
struct Cell {
    row: u8,
    column: u8,
    digit: u8,
}

enum Ended {
    Wrote { claim: String, said: String },
    Solved(String),
    Full,
    Stuck(String),
}

fn stated(cell: Cell) -> String {
    let Cell { row, column, digit } = cell;
    format!(
        "; The cell at row {row}, column {column} of the puzzle holds {digit}.\n\
         (declare-fun cell (Int Int) Int)\n\
         (assert (= (cell {row} {column}) {digit}))"
    )
}

fn given<'a>(options: &'a Options, flag: &str) -> Option<&'a str> {
    options.given.chunks(2).find_map(|pair| match pair {
        [named, value] if named == flag => Some(value.as_str()),
        _ => None,
    })
}

fn numbered(read: &View, ids: impl IntoIterator<Item = String>) -> Vec<String> {
    ids.into_iter()
        .map(|id| (read.numbers.get(&id).copied().unwrap_or(usize::MAX), id))
        .collect::<BTreeSet<(usize, String)>>()
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn formulas<'z>(z3: &'z Z3, read: &View, ids: &[String]) -> Result<Vec<Formula<'z>>, String> {
    ids.iter()
        .map(|id| {
            let label = praxis::label(read, id);
            read.claims
                .get(id)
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

fn forced<'z>(
    z3: &'z Z3,
    premises: &[Formula<'z>],
    empty: &[(u8, u8)],
) -> Result<Option<(Cell, Vec<usize>, usize)>, String> {
    empty
        .iter()
        .flat_map(|(row, column)| {
            NINE.map(|digit| Cell {
                row: *row,
                column: *column,
                digit,
            })
        })
        .enumerate()
        .find_map(|(at, cell)| {
            match z3
                .read(&stated(cell))
                .and_then(|conclusion| z3.decide(premises, Some(conclusion)))
            {
                Ok(Answer::Unsatisfiable(core)) => Some(Ok((cell, core, at + 1))),
                Ok(Answer::Satisfiable) => None,
                Ok(Answer::Unknown(reason)) => Some(Err(format!(
                    "z3 answered unknown ({reason}) on whether row {}, column {} holds {}",
                    cell.row, cell.column, cell.digit
                ))),
                Err(e) => Some(Err(e)),
            }
        })
        .transpose()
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
    let read = praxis_kit::relations(praxis::read(&store, &last(&store)?, &trusted)?);
    let accepted = read.sets.get("accepted").cloned().unwrap_or_default();
    let goals = numbered(&read, trusted.goals.iter().cloned());
    let waiting: Vec<&String> = goals
        .iter()
        .filter(|goal| !accepted.contains(*goal))
        .collect();
    let of = |name: &str| -> BTreeMap<String, u8> {
        read.relations
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|(claim, value)| value.parse().ok().map(|number| (claim.clone(), number)))
            .collect()
    };
    let (rows, columns, digits) = (of("cell-1"), of("cell-2"), of("cell"));
    let filled: BTreeMap<(u8, u8), String> = numbered(&read, accepted.iter().cloned())
        .into_iter()
        .filter(|id| digits.contains_key(id))
        .filter_map(|id| Some(((*rows.get(&id)?, *columns.get(&id)?), id)))
        .collect();
    let empty: Vec<(u8, u8)> = NINE
        .iter()
        .flat_map(|row| NINE.iter().map(move |column| (*row, *column)))
        .filter(|place| !filled.contains_key(place))
        .collect();
    let z3 = Z3::new()?;
    let mut wrote = |entry: Claim| -> Result<String, Box<dyn Error>> {
        let me = me.as_ref().map_err(Clone::clone)?;
        Ok(praxis::by(me, |by| praxis_core::claim(&mut store, &entry, by))?)
    };
    match (goals.is_empty(), waiting.first(), empty.is_empty()) {
        (false, None, _) => Ok(Ended::Solved(praxis::labels(&read, &goals))),
        (_, _, false) => {
            let offered = numbered(
                &read,
                praxis_kit::statements(&read.claims)
                    .into_iter()
                    .map(|(id, ..)| id)
                    .filter(|id| accepted.contains(id) && !trusted.goals.contains(id)),
            );
            let began = clock();
            let premises = formulas(&z3, &read, &offered)?;
            let found = forced(&z3, &premises, &empty)?;
            let took = began.elapsed();
            match found {
                None => Ok(Ended::Stuck(format!(
                    "z3 forces no empty cell from the {} accepted statements, and {} cells are \
                     empty",
                    offered.len(),
                    empty.len()
                ))),
                Some((cell, core, checks)) => {
                    let used: BTreeSet<String> = core
                        .iter()
                        .filter_map(|at| offered.get(*at).cloned())
                        .collect();
                    let concluded = wrote(Claim {
                        statement: stated(cell).into_bytes(),
                        premises: BTreeSet::new(),
                        conclusion: None,
                    })?;
                    let step = wrote(Claim {
                        statement: Vec::new(),
                        premises: used.clone(),
                        conclusion: Some(concluded),
                    })?;
                    Ok(Ended::Wrote {
                        claim: step,
                        said: format!(
                            "row {}, column {}: {}, forced by {} of {} statements; z3 took {:.1} \
                             ms in {checks} checks",
                            cell.row,
                            cell.column,
                            cell.digit,
                            used.len(),
                            offered.len(),
                            took.as_secs_f64() * 1000.0
                        ),
                    })
                }
            }
        }
        (true, _, true) => Ok(Ended::Full),
        (false, Some(goal), true) => {
            let cells = numbered(&read, filled.values().cloned());
            let label = praxis::label(&read, goal);
            let began = clock();
            let premises = formulas(&z3, &read, &cells)?;
            let concluded = formulas(&z3, &read, std::slice::from_ref(*goal))?;
            let answer = z3.decide(&premises, concluded.first().copied())?;
            let took = began.elapsed();
            match answer {
                Answer::Unsatisfiable(core) => {
                    let used: BTreeSet<String> = core
                        .iter()
                        .filter_map(|at| cells.get(*at).cloned())
                        .collect();
                    let step = wrote(Claim {
                        statement: Vec::new(),
                        premises: used.clone(),
                        conclusion: Some((*goal).clone()),
                    })?;
                    Ok(Ended::Wrote {
                        claim: step,
                        said: format!(
                            "the goal {label}: from {} of {} cells; z3 took {:.1} ms",
                            used.len(),
                            cells.len(),
                            took.as_secs_f64() * 1000.0
                        ),
                    })
                }
                Answer::Satisfiable => Ok(Ended::Stuck(format!(
                    "the {} cells do not imply the goal {label}",
                    cells.len()
                ))),
                Answer::Unknown(reason) => {
                    Err(format!("z3 answered unknown ({reason}) on the goal {label}").into())
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    strategy::main(
        "sudoku",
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
            Ok(Ended::Wrote { claim, said }) => wrote(vec![claim], said),
            Ok(Ended::Solved(goals)) => {
                ended(ExitCode::SUCCESS, format!("solved: the goal {goals} is accepted"))
            }
            Ok(Ended::Full) => {
                ended(ExitCode::SUCCESS, "the grid is full, and the view has no goal".to_owned())
            }
            Ok(Ended::Stuck(why)) => ended(ExitCode::FAILURE, format!("stuck: {why}")),
            Err(e) => ended(ExitCode::from(2), format!("sudoku: {e}")),
        },
    )
}
