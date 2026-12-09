use crate::reconcile::{Reconciliation, accepted, closure};
use std::collections::BTreeSet;
use std::fmt;
use std::ops::ControlFlow;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Set {
    All,
    Literal(String),
    Named(Name),
    Union(Box<Set>, Box<Set>),
    Intersect(Vec<Set>),
    Minus(Box<Set>, Box<Set>),
    Image(Relation, Box<Set>),
    Accepted(Box<Set>),
    Match(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Set(Set),
    Sort(Order, Set),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Created,
    Topo(Relation),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Named(Name),
    Converse(Box<Relation>),
    Closure(Box<Relation>),
    Union(Box<Relation>, Box<Relation>),
    Intersect(Vec<Relation>),
    Minus(Box<Relation>, Box<Relation>),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Name(String);

#[derive(Debug, PartialEq, Eq)]
pub struct NotAName(pub String);

impl fmt::Display for NotAName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a name: {:?}", self.0)
    }
}

impl std::error::Error for NotAName {}

impl FromStr for Name {
    type Err = NotAName;

    fn from_str(text: &str) -> Result<Self, NotAName> {
        text.chars()
            .enumerate()
            .all(|(index, c)| {
                c.is_ascii_lowercase() || (index > 0 && (c.is_ascii_digit() || c == '-'))
            })
            .then(|| Self(text.to_owned()))
            .filter(|name| !name.0.is_empty())
            .ok_or_else(|| NotAName(text.to_owned()))
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn spaced<T: fmt::Display>(terms: &[T]) -> String {
    terms.iter().map(|term| format!(" {term}")).collect()
}

impl fmt::Display for Set {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => f.write_str("*"),
            Self::Literal(id) => f.write_str(&quoted(id)),
            Self::Named(name) => write!(f, "{name}"),
            Self::Union(a, b) => write!(f, "(union {a} {b})"),
            Self::Intersect(terms) => write!(f, "(intersect{})", spaced(terms)),
            Self::Minus(a, b) => write!(f, "(minus {a} {b})"),
            Self::Image(r, s) => write!(f, "(image {r} {s})"),
            Self::Accepted(s) => write!(f, "(accepted {s})"),
            Self::Match(text) => write!(f, "(match {})", quoted(text)),
        }
    }
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Set(set) => write!(f, "{set}"),
            Self::Sort(key, set) => write!(f, "(sort {key} {set})"),
        }
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created => f.write_str("created"),
            Self::Topo(r) => write!(f, "(topo {r})"),
        }
    }
}

impl fmt::Display for Relation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Named(name) => write!(f, "{name}"),
            Self::Converse(r) => write!(f, "(converse {r})"),
            Self::Closure(r) => write!(f, "(closure {r})"),
            Self::Union(a, b) => write!(f, "(union {a} {b})"),
            Self::Intersect(terms) => write!(f, "(intersect{})", spaced(terms)),
            Self::Minus(a, b) => write!(f, "(minus {a} {b})"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    Token { at: usize, text: String },
    End,
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token { at, text } => write!(f, "`{text}` at {at}"),
            Self::End => f.write_str("the end of the query"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Syntax {
        expected: &'static str,
        found: Found,
    },
    Unclosed {
        at: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { expected, found } => write!(f, "expected {expected}, found {found}"),
            Self::Unclosed { at } => write!(f, "the literal at {at} is not closed"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug)]
enum Lexeme {
    Open,
    Close,
    Word(String),
    Literal(String),
}

#[derive(Debug)]
struct Token {
    at: usize,
    lexeme: Lexeme,
}

enum Lex {
    Between,
    Word {
        at: usize,
        text: String,
    },
    Literal {
        at: usize,
        text: String,
        escaped: bool,
    },
}

fn push<T>(items: Vec<T>, item: T) -> Vec<T> {
    items.into_iter().chain(std::iter::once(item)).collect()
}

fn begin(tokens: Vec<Token>, at: usize, c: char) -> (Vec<Token>, Lex) {
    match c {
        '(' => (
            push(
                tokens,
                Token {
                    at,
                    lexeme: Lexeme::Open,
                },
            ),
            Lex::Between,
        ),
        ')' => (
            push(
                tokens,
                Token {
                    at,
                    lexeme: Lexeme::Close,
                },
            ),
            Lex::Between,
        ),
        '"' => (
            tokens,
            Lex::Literal {
                at,
                text: String::new(),
                escaped: false,
            },
        ),
        c if c.is_whitespace() => (tokens, Lex::Between),
        c => (
            tokens,
            Lex::Word {
                at,
                text: c.to_string(),
            },
        ),
    }
}

fn tokens(source: &str) -> Result<Vec<Token>, Error> {
    let (lexed, last) = source.chars().enumerate().fold(
        (Vec::new(), Lex::Between),
        |(tokens, state), (i, c)| match (state, c) {
            (
                Lex::Literal {
                    at,
                    text,
                    escaped: false,
                },
                '"',
            ) => (
                push(
                    tokens,
                    Token {
                        at,
                        lexeme: Lexeme::Literal(text),
                    },
                ),
                Lex::Between,
            ),
            (
                Lex::Literal {
                    at,
                    text,
                    escaped: false,
                },
                '\\',
            ) => (
                tokens,
                Lex::Literal {
                    at,
                    text,
                    escaped: true,
                },
            ),
            (Lex::Literal { at, text, .. }, c) => (
                tokens,
                Lex::Literal {
                    at,
                    text: format!("{text}{c}"),
                    escaped: false,
                },
            ),
            (Lex::Word { at, text }, c) if c.is_whitespace() || matches!(c, '(' | ')' | '"') => {
                begin(
                    push(
                        tokens,
                        Token {
                            at,
                            lexeme: Lexeme::Word(text),
                        },
                    ),
                    i,
                    c,
                )
            }
            (Lex::Word { at, text }, c) => (
                tokens,
                Lex::Word {
                    at,
                    text: format!("{text}{c}"),
                },
            ),
            (Lex::Between, c) => begin(tokens, i, c),
        },
    );
    match match last {
        Lex::Between => (lexed, None),
        Lex::Word { at, text } => (
            push(
                lexed,
                Token {
                    at,
                    lexeme: Lexeme::Word(text),
                },
            ),
            None,
        ),
        Lex::Literal { at, .. } => (lexed, Some(at)),
    } {
        (tokens, None) => Ok(tokens),
        (_, Some(at)) => Err(Error::Unclosed { at }),
    }
}

impl FromStr for Set {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self, Error> {
        let lexed = tokens(source)?;
        let (top, stray) = forms(&lexed);
        top.first()
            .map_or_else(|| unexpected("a set", None, stray), set)
            .and_then(|set| finished(set, top.get(1), stray))
    }
}

impl FromStr for Term {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self, Error> {
        let lexed = tokens(source)?;
        let (top, stray) = forms(&lexed);
        match top.first() {
            Some(Form::List { items, close, .. })
                if matches!(items.first(), Some(Form::Word { text: "sort", .. })) =>
            {
                let args = items.get(1..).unwrap_or_default();
                match args {
                    [
                        Form::Word {
                            text: "created", ..
                        },
                        rest @ ..,
                    ] => Ok((Order::Created, rest)),
                    [
                        Form::List {
                            items: key,
                            close: key_close,
                            ..
                        },
                        rest @ ..,
                    ] if matches!(key.first(), Some(Form::Word { text: "topo", .. })) => {
                        match key.get(1..).unwrap_or_default() {
                            [r, extra @ ..] => relation(r).and_then(|relation| {
                                closed(extra, *key_close).map(|()| (Order::Topo(relation), rest))
                            }),
                            [] => unexpected("a relation", None, *key_close),
                        }
                    }
                    _ => unexpected("created or (topo R)", args.first(), *close),
                }
                .and_then(|(key, rest)| match rest {
                    [s, extra @ ..] => {
                        set(s).and_then(|set| closed(extra, *close).map(|()| Self::Sort(key, set)))
                    }
                    [] => unexpected("a set", None, *close),
                })
            }
            Some(form) => set(form).map(Self::Set),
            None => unexpected("a set", None, stray),
        }
        .and_then(|term| finished(term, top.get(1), stray))
    }
}

const SETS: &str = "union, intersect, minus, image, accepted, or match";
const RELATIONS: &str = "converse, closure, union, intersect, or minus";

#[derive(Clone, Debug)]
enum Form<'t> {
    Word {
        at: usize,
        text: &'t str,
    },
    Literal {
        at: usize,
        text: &'t str,
    },
    List {
        at: usize,
        items: Vec<Form<'t>>,
        close: Option<usize>,
    },
}

type Opened<'t> = (Vec<(usize, Vec<Form<'t>>)>, Vec<Form<'t>>);

fn place<'t>((open, top): Opened<'t>, form: Form<'t>) -> Opened<'t> {
    match open.split_last() {
        None => (Vec::new(), push(top, form)),
        Some(((at, items), outer)) => (push(outer.to_vec(), (*at, push(items.clone(), form))), top),
    }
}

fn forms(tokens: &[Token]) -> (Vec<Form<'_>>, Option<usize>) {
    let ((open, top), stray) = match tokens.iter().try_fold(
        (Vec::new(), Vec::new()),
        |(open, top): Opened<'_>, token| match &token.lexeme {
            Lexeme::Open => ControlFlow::Continue((push(open, (token.at, Vec::new())), top)),
            Lexeme::Word(text) => {
                ControlFlow::Continue(place((open, top), Form::Word { at: token.at, text }))
            }
            Lexeme::Literal(text) => {
                ControlFlow::Continue(place((open, top), Form::Literal { at: token.at, text }))
            }
            Lexeme::Close => match open.split_last() {
                None => ControlFlow::Break((top, token.at)),
                Some(((at, items), outer)) => ControlFlow::Continue(place(
                    (outer.to_vec(), top),
                    Form::List {
                        at: *at,
                        items: items.clone(),
                        close: Some(token.at),
                    },
                )),
            },
        },
    ) {
        ControlFlow::Continue(opened) => (opened, None),
        ControlFlow::Break((top, at)) => ((Vec::new(), top), Some(at)),
    };
    (
        open.into_iter()
            .rfold(None, |inner: Option<Form<'_>>, (at, items)| {
                Some(Form::List {
                    at,
                    items: items.into_iter().chain(inner).collect(),
                    close: None,
                })
            })
            .into_iter()
            .fold(top, push),
        stray,
    )
}

fn unexpected<T>(
    expected: &'static str,
    next: Option<&Form>,
    close: Option<usize>,
) -> Result<T, Error> {
    Err(Error::Syntax {
        expected,
        found: match (next, close) {
            (Some(Form::Word { at, text }), _) => Found::Token {
                at: *at,
                text: (*text).to_owned(),
            },
            (Some(Form::Literal { at, text }), _) => Found::Token {
                at: *at,
                text: quoted(text),
            },
            (Some(Form::List { at, .. }), _) => Found::Token {
                at: *at,
                text: "(".to_owned(),
            },
            (None, Some(at)) => Found::Token {
                at,
                text: ")".to_owned(),
            },
            (None, None) => Found::End,
        },
    })
}

fn closed(extra: &[Form], close: Option<usize>) -> Result<(), Error> {
    match (extra, close) {
        ([], Some(_)) => Ok(()),
        _ => unexpected(")", extra.first(), None),
    }
}

fn named(text: &str, at: usize, expected: &'static str) -> Result<Name, Error> {
    text.parse::<Name>().map_err(|e| Error::Syntax {
        expected,
        found: Found::Token { at, text: e.0 },
    })
}

fn set(form: &Form) -> Result<Set, Error> {
    match form {
        Form::Word { text: "*", .. } => Ok(Set::All),
        Form::Literal { text, .. } => Ok(Set::Literal((*text).to_owned())),
        Form::Word { at, text } => named(text, *at, "a set").map(Set::Named),
        Form::List { items, close, .. } => match items.as_slice() {
            [Form::Word { text, .. }, args @ ..] => match *text {
                "union" | "minus" => match args {
                    [a, b, extra @ ..] => {
                        let left = Box::new(set(a)?);
                        let right = Box::new(set(b)?);
                        closed(extra, *close).map(|()| {
                            if *text == "union" {
                                Set::Union(left, right)
                            } else {
                                Set::Minus(left, right)
                            }
                        })
                    }
                    [a] => set(a).and_then(|_| unexpected("a set", None, *close)),
                    [] => unexpected("a set", None, *close),
                },
                "intersect" => args
                    .iter()
                    .map(set)
                    .collect::<Result<Vec<_>, _>>()
                    .and_then(|terms| match close {
                        Some(_) => Ok(Set::Intersect(terms)),
                        None => unexpected("a set or )", None, None),
                    }),
                "image" => match args {
                    [r, s, extra @ ..] => {
                        let relation = relation(r)?;
                        let from = Box::new(set(s)?);
                        closed(extra, *close).map(|()| Set::Image(relation, from))
                    }
                    [r] => relation(r).and_then(|_| unexpected("a set", None, *close)),
                    [] => unexpected("a relation", None, *close),
                },
                "accepted" => match args {
                    [s, extra @ ..] => {
                        let among = Box::new(set(s)?);
                        closed(extra, *close).map(|()| Set::Accepted(among))
                    }
                    [] => unexpected("a set", None, *close),
                },
                "match" => match args {
                    [Form::Literal { text, .. }, extra @ ..] => {
                        closed(extra, *close).map(|()| Set::Match((*text).to_owned()))
                    }
                    _ => unexpected("a literal", args.first(), *close),
                },
                _ => unexpected(SETS, items.first(), *close),
            },
            _ => unexpected(SETS, items.first(), *close),
        },
    }
}

fn relation(form: &Form) -> Result<Relation, Error> {
    match form {
        Form::Word { at, text } => named(text, *at, "a relation").map(Relation::Named),
        Form::Literal { .. } => unexpected("a relation", Some(form), None),
        Form::List { items, close, .. } => match items.as_slice() {
            [Form::Word { text, .. }, args @ ..] => match *text {
                "converse" | "closure" => match args {
                    [r, extra @ ..] => {
                        let inner = Box::new(relation(r)?);
                        closed(extra, *close).map(|()| {
                            if *text == "converse" {
                                Relation::Converse(inner)
                            } else {
                                Relation::Closure(inner)
                            }
                        })
                    }
                    [] => unexpected("a relation", None, *close),
                },
                "union" | "minus" => match args {
                    [a, b, extra @ ..] => {
                        let left = Box::new(relation(a)?);
                        let right = Box::new(relation(b)?);
                        closed(extra, *close).map(|()| {
                            if *text == "union" {
                                Relation::Union(left, right)
                            } else {
                                Relation::Minus(left, right)
                            }
                        })
                    }
                    [a] => relation(a).and_then(|_| unexpected("a relation", None, *close)),
                    [] => unexpected("a relation", None, *close),
                },
                "intersect" => args
                    .iter()
                    .map(relation)
                    .collect::<Result<Vec<_>, _>>()
                    .and_then(|terms| match (terms.is_empty(), close) {
                        (false, Some(_)) => Ok(Relation::Intersect(terms)),
                        (true, _) | (false, None) => unexpected("a relation", None, *close),
                    }),
                _ => unexpected(RELATIONS, items.first(), *close),
            },
            _ => unexpected(RELATIONS, items.first(), *close),
        },
    }
}

fn finished<T>(term: T, next: Option<&Form>, stray: Option<usize>) -> Result<T, Error> {
    match (next, stray) {
        (None, None) => Ok(term),
        _ => unexpected("the end of the query", next, stray),
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Unknown {
    Set(Name),
    Relation(Name),
}

impl fmt::Display for Unknown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Set(name) => write!(f, "no set is named {name}"),
            Self::Relation(name) => write!(f, "no relation is named {name}"),
        }
    }
}

impl std::error::Error for Unknown {}

pub fn query(reconciliation: &Reconciliation, term: &Term) -> Result<Vec<String>, Unknown> {
    let created = |members: &BTreeSet<String>| -> Vec<String> {
        reconciliation
            .order
            .iter()
            .filter(|member| members.contains(*member))
            .cloned()
            .collect()
    };
    match term {
        Term::Set(set) | Term::Sort(Order::Created, set) => {
            Ok(created(&eval(set, reconciliation)?))
        }
        Term::Sort(Order::Topo(r), set) => {
            let members = eval(set, reconciliation)?;
            let before: BTreeSet<(String, String)> =
                denote(&Relation::Closure(Box::new(r.clone())), reconciliation)?
                    .into_iter()
                    .filter(|(x, y)| x != y && members.contains(x) && members.contains(y))
                    .collect();
            let left = created(&members);
            Ok(left
                .iter()
                .fold((Vec::new(), left.clone()), |(taken, left), _| {
                    let next = left
                        .iter()
                        .position(|member| {
                            !before.iter().any(|(x, y)| y == member && left.contains(x))
                        })
                        .unwrap_or(0);
                    let (picked, rest): (Vec<_>, Vec<_>) = left
                        .into_iter()
                        .enumerate()
                        .partition(|(index, _)| *index == next);
                    (
                        taken
                            .into_iter()
                            .chain(picked.into_iter().map(|(_, member)| member))
                            .collect(),
                        rest.into_iter().map(|(_, member)| member).collect(),
                    )
                })
                .0)
        }
    }
}

fn eval(term: &Set, reconciliation: &Reconciliation) -> Result<BTreeSet<String>, Unknown> {
    let numbered = |claim: &String| {
        reconciliation
            .numbers
            .get(claim)
            .map(|number| format!("px-{number}"))
    };
    match term {
        Set::All => Ok(reconciliation.claims.keys().cloned().collect()),
        Set::Literal(id) => Ok(reconciliation
            .order
            .iter()
            .filter(|member| *member == id || numbered(member).as_ref() == Some(id))
            .cloned()
            .collect()),
        Set::Named(name) => reconciliation
            .sets
            .get(&name.0)
            .cloned()
            .ok_or_else(|| Unknown::Set(name.clone())),
        Set::Union(a, b) => Ok(&eval(a, reconciliation)? | &eval(b, reconciliation)?),
        Set::Intersect(terms) => terms.iter().try_fold(
            reconciliation.claims.keys().cloned().collect(),
            |members: BTreeSet<String>, term| Ok(&members & &eval(term, reconciliation)?),
        ),
        Set::Minus(a, b) => Ok(&eval(a, reconciliation)? - &eval(b, reconciliation)?),
        Set::Image(r, s) => {
            let pairs = denote(r, reconciliation)?;
            let from = eval(s, reconciliation)?;
            Ok(pairs
                .into_iter()
                .filter(|(x, _)| from.contains(x))
                .map(|(_, y)| y)
                .collect())
        }
        Set::Accepted(s) => Ok(accepted(reconciliation, &eval(s, reconciliation)?)),
        Set::Match(text) => {
            let needle = text.to_lowercase();
            Ok(reconciliation
                .claims
                .iter()
                .filter(|(claim, entry)| {
                    [
                        Some((*claim).clone()),
                        numbered(claim),
                        Some(String::from_utf8_lossy(&entry.statement).into_owned()),
                    ]
                    .into_iter()
                    .flatten()
                    .any(|haystack| haystack.to_lowercase().contains(&needle))
                })
                .map(|(claim, _)| claim.clone())
                .collect())
        }
    }
}

fn denote(
    term: &Relation,
    reconciliation: &Reconciliation,
) -> Result<BTreeSet<(String, String)>, Unknown> {
    match term {
        Relation::Named(name) => reconciliation
            .relation(&name.0)
            .cloned()
            .ok_or_else(|| Unknown::Relation(name.clone())),
        Relation::Converse(r) => Ok(denote(r, reconciliation)?
            .into_iter()
            .map(|(x, y)| (y, x))
            .collect()),
        Relation::Closure(r) => denote(r, reconciliation).map(|r| closure(&r)),
        Relation::Union(a, b) => Ok(&denote(a, reconciliation)? | &denote(b, reconciliation)?),
        Relation::Minus(a, b) => Ok(&denote(a, reconciliation)? - &denote(b, reconciliation)?),
        Relation::Intersect(terms) => terms
            .iter()
            .map(|term| denote(term, reconciliation))
            .collect::<Result<Vec<BTreeSet<(String, String)>>, Unknown>>()
            .map(|relations| {
                relations
                    .into_iter()
                    .reduce(|met, relation| &met & &relation)
                    .unwrap_or_default()
            }),
    }
}
