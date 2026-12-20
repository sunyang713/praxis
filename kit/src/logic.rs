use crate::smt::{self, Declaration, Expr, Statement};
use praxis_log::{Claim, Name, View};
use std::collections::{BTreeMap, BTreeSet};

pub const DECLARES: &str = "declares";

pub const USES: &str = "uses";

pub const READING: &str = "reading";

const TAKEN: [&str; 8] = [
    "premise",
    "conclusion",
    "accept",
    "reject",
    "decline",
    DECLARES,
    USES,
    READING,
];

const BINDERS: [&str; 5] = ["forall", "exists", "let", "match", "lambda"];

struct Equation {
    symbol: String,
    arguments: Vec<String>,
    value: String,
}

fn member(term: &Expr) -> String {
    match term {
        Expr::Symbol(name) => name.clone(),
        Expr::Keyword(_) | Expr::Literal(_) | Expr::List(_) => term.to_string(),
    }
}

fn binders(term: &Expr) -> BTreeSet<&str> {
    match term {
        Expr::List(items) => items
            .first()
            .and_then(|head| match head {
                Expr::Symbol(name) if BINDERS.contains(&name.as_str()) => Some(name.as_str()),
                Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) | Expr::List(_) => None,
            })
            .into_iter()
            .chain(items.iter().flat_map(binders))
            .collect(),
        Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) => BTreeSet::new(),
    }
}

fn applied(term: &Expr) -> Option<(&String, &[Expr])> {
    match term {
        Expr::Symbol(symbol) => Some((symbol, &[] as &[Expr])),
        Expr::List(items) => match items.as_slice() {
            [Expr::Symbol(symbol), arguments @ ..] => Some((symbol, arguments)),
            _ => None,
        },
        Expr::Keyword(_) | Expr::Literal(_) => None,
    }
}

fn equations(statement: &Statement) -> Vec<Equation> {
    let arities: BTreeMap<&str, usize> = statement
        .declarations
        .iter()
        .filter_map(|declaration| match declaration {
            Declaration::Function { name, domain, .. } => Some((name.as_str(), domain.len())),
            Declaration::Sort { .. } => None,
        })
        .collect();
    statement
        .assertions
        .iter()
        .filter_map(|assertion| match assertion {
            Expr::List(items) => match items.as_slice() {
                [Expr::Symbol(equals), left, value]
                    if equals.as_str() == "="
                        && binders(left).is_empty()
                        && binders(value).is_empty() =>
                {
                    applied(left)
                        .filter(|(symbol, arguments)| {
                            arities.get(symbol.as_str()) == Some(&arguments.len())
                        })
                        .map(|(symbol, arguments)| Equation {
                            symbol: symbol.clone(),
                            arguments: arguments.iter().map(member).collect(),
                            value: member(value),
                        })
                }
                _ => None,
            },
            Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) => None,
        })
        .collect()
}

fn reading(text: &str) -> Option<String> {
    text.lines()
        .next()
        .and_then(|first| first.trim_start().strip_prefix(';'))
        .map(|comment| comment.trim_start_matches(';').trim().to_owned())
        .filter(|english| !english.is_empty())
}

fn named(symbol: &str, at: usize) -> Option<String> {
    symbol.parse::<Name>().ok().map(|_| match at {
        0 => symbol.to_owned(),
        at => format!("{symbol}-{at}"),
    })
}

pub type Parsed = (String, Option<String>, Statement);

pub fn relations(read: View) -> View {
    let all = statements(&read.claims);
    within(&all, read)
}

pub fn statements(claims: &BTreeMap<String, Claim>) -> Vec<Parsed> {
    claims
        .iter()
        .filter(|(_, entry)| entry.premises.is_empty())
        .filter_map(|(id, entry)| {
            smt::statement(&entry.statement).ok().map(|statement| {
                (
                    id.clone(),
                    reading(&String::from_utf8_lossy(&entry.statement)),
                    statement,
                )
            })
        })
        .collect()
}

pub fn within(all: &[Parsed], read: View) -> View {
    let statements: Vec<&Parsed> = all
        .iter()
        .filter(|(id, ..)| read.claims.contains_key(id))
        .collect();
    let symbols = |of: fn(&Statement) -> BTreeSet<&str>| -> BTreeSet<(String, String)> {
        statements
            .iter()
            .flat_map(|(id, _, statement)| {
                of(statement)
                    .into_iter()
                    .map(|symbol| (id.clone(), symbol.to_owned()))
                    .collect::<Vec<(String, String)>>()
            })
            .collect()
    };
    let equated: Vec<(String, String, usize, String)> = statements
        .iter()
        .flat_map(|(id, _, statement)| {
            equations(statement)
                .into_iter()
                .flat_map(
                    |Equation {
                         symbol,
                         arguments,
                         value,
                     }| {
                        std::iter::once(value)
                            .chain(arguments)
                            .enumerate()
                            .map(|(at, text)| (id.clone(), symbol.clone(), at, text))
                            .collect::<Vec<(String, String, usize, String)>>()
                    },
                )
                .collect::<Vec<(String, String, usize, String)>>()
        })
        .collect();
    let sources: BTreeSet<(String, &str, usize)> = equated
        .iter()
        .filter_map(|(_, symbol, at, _)| {
            named(symbol, *at).map(|name| (name, symbol.as_str(), *at))
        })
        .collect();
    let given: BTreeSet<(String, String, String)> = equated
        .iter()
        .filter_map(|(id, symbol, at, text)| {
            named(symbol, *at)
                .filter(|name| {
                    !TAKEN.contains(&name.as_str())
                        && sources
                            .range((name.clone(), "", 0)..)
                            .take_while(|(other, ..)| other == name)
                            .count()
                            == 1
                })
                .map(|name| (name, id.clone(), text.clone()))
        })
        .collect();
    let names: BTreeSet<&String> = given.iter().map(|(name, ..)| name).collect();
    let computed: Vec<(&str, BTreeSet<(String, String)>)> = names
        .into_iter()
        .map(|name| {
            (
                name.as_str(),
                given
                    .range((name.clone(), String::new(), String::new())..)
                    .take_while(|(of, ..)| of == name)
                    .map(|(_, id, text)| (id.clone(), text.clone()))
                    .collect(),
            )
        })
        .collect();
    let readings: BTreeSet<(String, String)> = statements
        .iter()
        .filter_map(|(id, english, _)| {
            english
                .as_ref()
                .map(|english| (id.clone(), english.clone()))
        })
        .collect();
    crate::related(
        read,
        [
            (DECLARES, symbols(Statement::declared)),
            (USES, symbols(Statement::used)),
            (READING, readings),
        ]
        .into_iter()
        .chain(computed),
    )
}
