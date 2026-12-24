use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const WHITESPACE: [char; 4] = [' ', '\t', '\n', '\r'];

const PUNCTUATION: &str = "~!@$%^&*_-+=<>.?/";

const COMMANDS: &str = "declare-sort, declare-const, declare-fun, and assert";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Symbol(String),
    Keyword(String),
    Literal(String),
    List(Vec<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Namespace {
    Sort,
    Function,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Declaration {
    Sort {
        name: String,
        arity: String,
    },
    Function {
        name: String,
        domain: Vec<Expr>,
        range: Expr,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub declarations: Vec<Declaration>,
    pub assertions: Vec<Expr>,
}

#[derive(Clone, Copy, Debug)]
pub struct Disagreement<'a> {
    pub statements: [usize; 2],
    pub declarations: [&'a Declaration; 2],
}

enum Token {
    Open,
    Close,
    Atom(Expr),
}

struct Lexeme<'t> {
    at: usize,
    token: Token,
    rest: &'t str,
}

struct Reading {
    top: Vec<(usize, Expr)>,
    open: Vec<(usize, Vec<Expr>)>,
}

fn symbol_length(text: &str) -> usize {
    text.find(|c: char| !(c.is_ascii_alphanumeric() || PUNCTUATION.contains(c)))
        .unwrap_or(text.len())
}

fn written(name: &str) -> String {
    match !name.is_empty()
        && symbol_length(name) == name.len()
        && !name.starts_with(|c: char| c.is_ascii_digit())
    {
        true => name.to_owned(),
        false => format!("|{name}|"),
    }
}

fn listed(items: &[Expr]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<String>>()
        .join(" ")
}

impl fmt::Display for Expr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Symbol(name) => write!(formatter, "{}", written(name)),
            Expr::Keyword(name) => write!(formatter, ":{name}"),
            Expr::Literal(text) => write!(formatter, "{text}"),
            Expr::List(items) => write!(formatter, "({})", listed(items)),
        }
    }
}

impl fmt::Display for Declaration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Declaration::Sort { name, arity } => {
                write!(formatter, "(declare-sort {} {arity})", written(name))
            }
            Declaration::Function {
                name,
                domain,
                range,
            } => match domain.as_slice() {
                [] => write!(formatter, "(declare-const {} {range})", written(name)),
                domain => write!(
                    formatter,
                    "(declare-fun {} ({}) {range})",
                    written(name),
                    listed(domain)
                ),
            },
        }
    }
}

impl Declaration {
    pub fn key(&self) -> (Namespace, &str) {
        match self {
            Declaration::Sort { name, .. } => (Namespace::Sort, name.as_str()),
            Declaration::Function { name, .. } => (Namespace::Function, name.as_str()),
        }
    }
}

impl Statement {
    pub fn declared(&self) -> BTreeSet<&str> {
        self.declarations
            .iter()
            .map(|declaration| declaration.key().1)
            .collect()
    }

    pub fn used(&self) -> BTreeSet<&str> {
        let declared = self.declared();
        self.assertions
            .iter()
            .flat_map(|assertion| free(assertion, &BTreeSet::new()))
            .filter_map(|name| declared.get(name.as_str()).copied())
            .collect()
    }
}

fn free(expr: &Expr, bound: &BTreeSet<String>) -> BTreeSet<String> {
    match expr {
        Expr::Symbol(name) => match bound.contains(name) {
            true => BTreeSet::new(),
            false => BTreeSet::from([name.clone()]),
        },
        Expr::List(items) => match items.as_slice() {
            [Expr::Symbol(binder), Expr::List(variables), body @ ..]
                if matches!(binder.as_str(), "forall" | "exists" | "let") =>
            {
                let pairs: Vec<&[Expr]> = variables
                    .iter()
                    .filter_map(|variable| match variable {
                        Expr::List(pair) => Some(pair.as_slice()),
                        Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) => None,
                    })
                    .collect();
                let inner: BTreeSet<String> = bound
                    .iter()
                    .cloned()
                    .chain(pairs.iter().filter_map(|pair| match pair.first() {
                        Some(Expr::Symbol(name)) => Some(name.clone()),
                        _ => None,
                    }))
                    .collect();
                pairs
                    .iter()
                    .flat_map(|pair| pair.iter().skip(1))
                    .flat_map(|value| free(value, bound))
                    .chain(body.iter().flat_map(|part| free(part, &inner)))
                    .collect()
            }
            others => others.iter().flat_map(|item| free(item, bound)).collect(),
        },
        Expr::Keyword(_) | Expr::Literal(_) => BTreeSet::new(),
    }
}

fn place(text: &str, at: usize) -> String {
    let before = text.get(..at).unwrap_or(text);
    format!(
        "line {} column {}",
        before.matches('\n').count() + 1,
        before
            .rsplit('\n')
            .next()
            .map_or(0, |line| line.chars().count())
            + 1
    )
}

fn skipped(rest: &str) -> &str {
    std::iter::successors(Some(rest.trim_start_matches(WHITESPACE)), |rest| {
        rest.strip_prefix(';').map(|comment| {
            comment
                .split_once('\n')
                .map_or("", |(_, after)| after)
                .trim_start_matches(WHITESPACE)
        })
    })
    .last()
    .unwrap_or(rest)
}

fn closing(body: &str) -> Option<usize> {
    std::iter::successors(body.find('"'), |quote| {
        match body.get(quote + 1..quote + 2) {
            Some("\"") => body
                .get(quote + 2..)
                .and_then(|after| after.find('"'))
                .map(|next| quote + 2 + next),
            _ => None,
        }
    })
    .last()
    .filter(|quote| body.get(quote + 1..quote + 2) != Some("\""))
}

fn radix(after: &str) -> Option<(Expr, &str)> {
    after
        .strip_prefix('x')
        .map(|digits| (digits, "0123456789abcdefABCDEF"))
        .or_else(|| after.strip_prefix('b').map(|digits| (digits, "01")))
        .and_then(|(body, alphabet)| {
            match body
                .find(|c: char| !alphabet.contains(c))
                .unwrap_or(body.len())
            {
                0 => None,
                length => {
                    let (number, beyond) = after.split_at(1 + length);
                    Some((Expr::Literal(format!("#{number}")), beyond))
                }
            }
        })
}

fn number(rest: &str) -> Result<(Token, &str), String> {
    let whole = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let (numeral, beyond) = rest.split_at(whole);
    let fraction = beyond.strip_prefix('.').map(|after| {
        after
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(after.len())
    });
    match (numeral.len() > 1 && numeral.starts_with('0'), fraction) {
        (true, _) => Err("a numeral begins with 0 only when it is 0".to_owned()),
        (false, Some(0)) => Err("a decimal has a digit after its .".to_owned()),
        (false, Some(digits)) => {
            let (decimal, after) = rest.split_at(whole + 1 + digits);
            Ok((Token::Atom(Expr::Literal(decimal.to_owned())), after))
        }
        (false, None) => Ok((Token::Atom(Expr::Literal(numeral.to_owned())), beyond)),
    }
}

fn lexeme<'t>(text: &str, rest: &'t str) -> Option<Result<Lexeme<'t>, String>> {
    let rest = skipped(rest);
    let at = text.len() - rest.len();
    let failed = |what: &str| format!("{}: {what}", place(text, at));
    rest.chars().next().map(|first| {
        let (_, after) = rest.split_at(first.len_utf8());
        match first {
            '(' => Ok((Token::Open, after)),
            ')' => Ok((Token::Close, after)),
            '"' => closing(after)
                .map(|quote| {
                    let (inside, beyond) = after.split_at(quote + 1);
                    (Token::Atom(Expr::Literal(format!("\"{inside}"))), beyond)
                })
                .ok_or_else(|| failed("the string has no closing \"")),
            '|' => after
                .split_once('|')
                .ok_or_else(|| failed("the quoted symbol has no closing |"))
                .and_then(|(name, beyond)| match name.contains('\\') {
                    true => Err(failed("a quoted symbol holds no \\")),
                    false => Ok((Token::Atom(Expr::Symbol(name.to_owned())), beyond)),
                }),
            ':' => match symbol_length(after) {
                0 => Err(failed("a keyword is : and then a symbol")),
                length => {
                    let (name, beyond) = after.split_at(length);
                    Ok((Token::Atom(Expr::Keyword(name.to_owned())), beyond))
                }
            },
            '#' => radix(after)
                .map(|(literal, beyond)| (Token::Atom(literal), beyond))
                .ok_or_else(|| {
                    failed("# begins #x and hexadecimal digits, or #b and binary digits")
                }),
            '0'..='9' => number(rest).map_err(|what| failed(&what)),
            _ => match symbol_length(rest) {
                0 => Err(failed(&format!("{first:?} begins no token of SMT-LIB"))),
                length => {
                    let (name, beyond) = rest.split_at(length);
                    Ok((Token::Atom(Expr::Symbol(name.to_owned())), beyond))
                }
            },
        }
        .map(|(token, rest)| Lexeme { at, token, rest })
    })
}

fn placed(reading: Reading, at: usize, expr: Expr) -> Reading {
    let Reading { mut top, mut open } = reading;
    match open.last_mut() {
        Some((_, items)) => items.push(expr),
        None => top.push((at, expr)),
    }
    Reading { top, open }
}

fn closed(reading: Reading) -> Option<Reading> {
    let Reading { top, mut open } = reading;
    open.pop()
        .map(|(at, items)| placed(Reading { top, open }, at, Expr::List(items)))
}

fn read(text: &str) -> Result<Vec<(usize, Expr)>, String> {
    std::iter::successors(lexeme(text, text), |previous| match previous {
        Ok(found) => lexeme(text, found.rest),
        Err(_) => None,
    })
    .try_fold(
        Reading {
            top: Vec::new(),
            open: Vec::new(),
        },
        |reading, lexed| {
            lexed.and_then(|Lexeme { at, token, .. }| match token {
                Token::Open => Ok(Reading {
                    open: reading
                        .open
                        .into_iter()
                        .chain([(at, Vec::new())])
                        .collect(),
                    top: reading.top,
                }),
                Token::Atom(expr) => Ok(placed(reading, at, expr)),
                Token::Close => {
                    closed(reading).ok_or_else(|| format!("{}: ) closes no (", place(text, at)))
                }
            })
        },
    )
    .and_then(|Reading { top, open }| match open.first() {
        Some((at, _)) => Err(format!("{}: ( has no closing )", place(text, *at))),
        None => Ok(top),
    })
}

fn sorted(sort: &Expr) -> Result<Expr, String> {
    match sort {
        Expr::Symbol(_) | Expr::List(_) => Ok(sort.clone()),
        Expr::Keyword(_) | Expr::Literal(_) => Err(format!("{sort} is no sort")),
    }
}

fn adding(statement: Statement, declaration: Declaration) -> Result<Statement, String> {
    match statement
        .declarations
        .iter()
        .any(|earlier| earlier.key() == declaration.key())
    {
        true => Err(format!(
            "{} is declared twice in the statement",
            written(declaration.key().1)
        )),
        false => {
            let Statement {
                mut declarations,
                assertions,
            } = statement;
            declarations.push(declaration);
            Ok(Statement {
                declarations,
                assertions,
            })
        }
    }
}

fn commanded(statement: Statement, command: &Expr) -> Result<Statement, String> {
    match command {
        Expr::List(items) => match items.as_slice() {
            [Expr::Symbol(head), arguments @ ..] => match (head.as_str(), arguments) {
                ("assert", [Expr::Keyword(_)]) => {
                    Err("assert takes a term, as in (assert (> x 0))".to_owned())
                }
                ("assert", [term]) => {
                    let Statement {
                        declarations,
                        mut assertions,
                    } = statement;
                    assertions.push(term.clone());
                    Ok(Statement {
                        declarations,
                        assertions,
                    })
                }
                ("declare-const", [Expr::Symbol(name), range]) => {
                    sorted(range).and_then(|range| {
                        adding(
                            statement,
                            Declaration::Function {
                                name: name.clone(),
                                domain: Vec::new(),
                                range,
                            },
                        )
                    })
                }
                ("declare-fun", [Expr::Symbol(name), Expr::List(domain), range]) => domain
                    .iter()
                    .map(sorted)
                    .collect::<Result<Vec<Expr>, String>>()
                    .and_then(|domain| sorted(range).map(|range| (domain, range)))
                    .and_then(|(domain, range)| {
                        adding(
                            statement,
                            Declaration::Function {
                                name: name.clone(),
                                domain,
                                range,
                            },
                        )
                    }),
                ("declare-sort", [Expr::Symbol(name), Expr::Literal(arity)])
                    if arity.chars().all(|c| c.is_ascii_digit()) =>
                {
                    adding(
                        statement,
                        Declaration::Sort {
                            name: name.clone(),
                            arity: arity.clone(),
                        },
                    )
                }
                ("assert", _) => Err("assert takes one term, as in (assert (> x 0))".to_owned()),
                ("declare-const", _) => Err(
                    "declare-const takes a symbol and a sort, as in (declare-const x Int)"
                        .to_owned(),
                ),
                ("declare-fun", _) => Err(
                    "declare-fun takes a symbol, a list of sorts, and a sort, as in \
                     (declare-fun f (Int) Bool)"
                        .to_owned(),
                ),
                ("declare-sort", _) => Err(
                    "declare-sort takes a symbol and a numeral, as in (declare-sort Person 0)"
                        .to_owned(),
                ),
                (other, _) => Err(format!(
                    "{} is no command that a statement holds: a statement holds {COMMANDS}",
                    written(other)
                )),
            },
            _ => Err(format!(
                "a command is a list that begins with its name, and a statement holds {COMMANDS}"
            )),
        },
        Expr::Symbol(_) | Expr::Keyword(_) | Expr::Literal(_) => Err(format!(
            "{command} is no command: a command is a list, and a statement holds {COMMANDS}"
        )),
    }
}

pub fn statement(bytes: &[u8]) -> Result<Statement, String> {
    std::str::from_utf8(bytes)
        .map_err(|e| format!("the bytes are no UTF-8 text: {e}"))
        .and_then(|text| match text.find('\0') {
            Some(at) => Err(format!("{}: the text holds a NUL character", place(text, at))),
            None => read(text).map(|commands| (text, commands)),
        })
        .and_then(|(text, commands)| {
            commands.iter().try_fold(
                Statement {
                    declarations: Vec::new(),
                    assertions: Vec::new(),
                },
                |statement, (at, command)| {
                    commanded(statement, command)
                        .map_err(|what| format!("{}: {what}", place(text, *at)))
                },
            )
        })
        .and_then(|statement| match statement.assertions.is_empty() {
            true => Err(
                "the text asserts nothing, and a statement holds at least one (assert ...)"
                    .to_owned(),
            ),
            false => Ok(statement),
        })
}

pub fn disagreement(statements: &[Statement]) -> Option<Disagreement<'_>> {
    statements
        .iter()
        .enumerate()
        .flat_map(|(at, statement)| {
            statement
                .declarations
                .iter()
                .map(move |declaration| (at, declaration))
        })
        .try_fold(
            BTreeMap::<(Namespace, &str), (usize, &Declaration)>::new(),
            |seen, (at, declaration)| match seen.get(&declaration.key()).copied() {
                Some((first, earlier)) if earlier != declaration => Err(Disagreement {
                    statements: [first, at],
                    declarations: [earlier, declaration],
                }),
                Some(_) => Ok(seen),
                None => {
                    let mut seen = seen;
                    seen.insert(declaration.key(), (at, declaration));
                    Ok(seen)
                }
            },
        )
        .err()
}
