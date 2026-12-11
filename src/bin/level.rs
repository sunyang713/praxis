use praxis::strategy::{self, Shape};
use std::collections::BTreeSet;
use std::process::ExitCode;

const USAGE: &str = "usage: level [--store DIR] [--key FILE] [--view NAME] [--check] K...";

fn sets(claims: &BTreeSet<String>, k: usize) -> Vec<BTreeSet<String>> {
    claims
        .iter()
        .fold(
            vec![BTreeSet::new()],
            |sets: Vec<BTreeSet<String>>, claim| {
                sets.iter()
                    .cloned()
                    .chain(sets.iter().filter(|set| set.len() < k).map(|set| {
                        set.iter()
                            .cloned()
                            .chain([claim.clone()])
                            .collect::<BTreeSet<String>>()
                    }))
                    .collect()
            },
        )
        .into_iter()
        .filter(|set| set.len() == k)
        .collect()
}

fn wanted(set: &BTreeSet<String>) -> Vec<Shape> {
    set.iter()
        .filter(|_| set.len() > 1)
        .map(|conclusion| Shape {
            premises: set
                .iter()
                .filter(|claim| *claim != conclusion)
                .cloned()
                .collect(),
            conclusion: Some(conclusion.clone()),
        })
        .chain([Shape {
            premises: set.clone(),
            conclusion: None,
        }])
        .collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = strategy::options(&args);
    let check = options.rest.iter().any(|word| word == "--check");
    let ran = options
        .rest
        .iter()
        .filter(|word| *word != "--check")
        .map(|word| {
            word.parse::<usize>()
                .ok()
                .filter(|k| *k > 0)
                .ok_or_else(|| {
                    format!("{word:?} is no level, a whole number of 1 or more\n{USAGE}")
                })
        })
        .collect::<Result<BTreeSet<usize>, String>>()
        .and_then(|levels| {
            if levels.is_empty() {
                Err(USAGE.to_owned())
            } else {
                Ok(levels)
            }
        })
        .and_then(|levels| {
            let statements =
                strategy::labels(&options, "(minus current (image (converse premise) *))")?;
            let there: BTreeSet<Shape> = strategy::shapes(&options)?.into_values().collect();
            let lacking: Vec<(usize, BTreeSet<String>, Vec<Shape>)> = levels
                .iter()
                .flat_map(|k| sets(&statements, *k).into_iter().map(move |set| (*k, set)))
                .map(|(k, set)| {
                    let missing: Vec<Shape> = wanted(&set)
                        .into_iter()
                        .filter(|shape| !there.contains(shape))
                        .collect();
                    (k, set, missing)
                })
                .filter(|(_, _, missing)| !missing.is_empty())
                .collect();
            if check {
                Ok((
                    lacking
                        .iter()
                        .map(|(k, set, _)| {
                            format!("{k} {}", set.iter().cloned().collect::<Vec<_>>().join(" "))
                        })
                        .collect::<Vec<_>>(),
                    if lacking.is_empty() {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    },
                ))
            } else {
                lacking
                    .iter()
                    .flat_map(|(_, _, missing)| missing)
                    .map(|shape| strategy::write(&options, "claim", shape, &[]))
                    .collect::<Result<Vec<String>, String>>()
                    .map(|written| (written, ExitCode::SUCCESS))
            }
        });
    match ran {
        Ok((lines, code)) => {
            print!(
                "{}",
                lines
                    .iter()
                    .map(|line| format!("{line}\n"))
                    .collect::<String>()
            );
            code
        }
        Err(e) => {
            eprintln!("level: {e}");
            ExitCode::from(2)
        }
    }
}
