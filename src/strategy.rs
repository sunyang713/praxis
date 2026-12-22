use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub given: Vec<String>,
    pub rest: Vec<String>,
}

pub fn options(args: &[String]) -> Options {
    match args {
        [flag, value, rest @ ..] if ["--store", "--key", "--view"].contains(&flag.as_str()) => {
            let next = options(rest);
            Options {
                given: [flag.clone(), value.clone()]
                    .into_iter()
                    .chain(next.given)
                    .collect(),
                ..next
            }
        }
        [word, rest @ ..] => {
            let next = options(rest);
            Options {
                rest: std::iter::once(word.clone()).chain(next.rest).collect(),
                ..next
            }
        }
        [] => Options::default(),
    }
}

pub fn praxis(args: &[String]) -> Result<Vec<String>, String> {
    Command::new("praxis")
        .args(args)
        .output()
        .map_err(|e| format!("praxis: {e}"))
        .and_then(|ran| {
            if ran.status.success() {
                Ok(String::from_utf8_lossy(&ran.stdout)
                    .lines()
                    .map(str::to_owned)
                    .collect())
            } else {
                Err(String::from_utf8_lossy(&ran.stderr).trim_end().to_owned())
            }
        })
}

pub fn query(options: &Options, term: &str) -> Result<Vec<String>, String> {
    praxis(
        &std::iter::once("query".to_owned())
            .chain(
                options
                    .given
                    .chunks(2)
                    .flat_map(|pair| match pair {
                        [flag, value] => match &**flag {
                            "--key" => Vec::new(),
                            _ => vec![flag.clone(), value.clone()],
                        },
                        _ => Vec::new(),
                    }),
            )
            .chain([term.to_owned()])
            .collect::<Vec<_>>(),
    )
}

pub fn labels(options: &Options, term: &str) -> Result<BTreeSet<String>, String> {
    query(options, term).map(|lines| {
        lines
            .iter()
            .filter_map(|line| line.split_once(" [").map(|(label, _)| label.to_owned()))
            .collect()
    })
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Shape {
    pub premises: BTreeSet<String>,
    pub conclusion: Option<String>,
}

fn shape(line: &str) -> Option<(String, Shape)> {
    let (label, rest) = line.split_once(" [")?;
    let (_, body) = rest.split_once("] ")?;
    let (premises, tail) = body.strip_prefix('{')?.split_once('}')?;
    Some((
        label.to_owned(),
        Shape {
            premises: premises.split(", ").map(str::to_owned).collect(),
            conclusion: tail.strip_prefix(" ⇒ ").map(str::to_owned),
        },
    ))
}

pub fn shapes(options: &Options) -> Result<BTreeMap<String, Shape>, String> {
    query(options, "(image (converse premise) *)")
        .map(|lines| lines.iter().filter_map(|line| shape(line)).collect())
}

pub fn claim(options: &Options, shape: &Shape) -> Result<String, String> {
    praxis(
        &std::iter::once("claim".to_owned())
            .chain(options.given.iter().cloned())
            .chain(
                shape
                    .premises
                    .iter()
                    .flat_map(|premise| ["--premise".to_owned(), premise.clone()]),
            )
            .chain(
                shape
                    .conclusion
                    .iter()
                    .flat_map(|conclusion| ["--conclusion".to_owned(), conclusion.clone()]),
            )
            .collect::<Vec<_>>(),
    )
    .map(|lines| lines.join("\n"))
}
