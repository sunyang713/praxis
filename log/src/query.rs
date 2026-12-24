use crate::view::{View, accepted, closure};
use std::collections::{BTreeMap, BTreeSet};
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
    End { at: usize },
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token { at, text } => write!(f, "`{text}` at {at}"),
            Self::End { at } => write!(f, "the end of the query at {at}"),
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
        end: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { expected, found } => write!(f, "expected {expected}, found {found}"),
            Self::Unclosed { at, end } => write!(
                f,
                "expected `\"` closing the literal at {at}, found the end of the query at {end}"
            ),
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
        (_, Some(at)) => Err(Error::Unclosed {
            at,
            end: source.chars().count(),
        }),
    }
}

impl FromStr for Set {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self, Error> {
        let lexed = tokens(source)?;
        let (top, stray) = forms(&lexed, source.chars().count());
        top.first()
            .map_or_else(|| unexpected("a set", None, stray), set)
            .and_then(|set| finished(set, top.get(1), stray))
    }
}

impl FromStr for Term {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self, Error> {
        let lexed = tokens(source)?;
        let (top, stray) = forms(&lexed, source.chars().count());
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
        close: Close,
    },
}

#[derive(Clone, Copy, Debug)]
enum Close {
    At(usize),
    End(usize),
}

type Opened<'t> = (Vec<(usize, Vec<Form<'t>>)>, Vec<Form<'t>>);

fn place<'t>((open, top): Opened<'t>, form: Form<'t>) -> Opened<'t> {
    match open.split_last() {
        None => (Vec::new(), push(top, form)),
        Some(((at, items), outer)) => (push(outer.to_vec(), (*at, push(items.clone(), form))), top),
    }
}

fn forms(tokens: &[Token], end: usize) -> (Vec<Form<'_>>, Close) {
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
                        close: Close::At(token.at),
                    },
                )),
            },
        },
    ) {
        ControlFlow::Continue(opened) => (opened, Close::End(end)),
        ControlFlow::Break((top, at)) => ((Vec::new(), top), Close::At(at)),
    };
    (
        open.into_iter()
            .rfold(None, |inner: Option<Form<'_>>, (at, items)| {
                Some(Form::List {
                    at,
                    items: items.into_iter().chain(inner).collect(),
                    close: Close::End(end),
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
    close: Close,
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
            (None, Close::At(at)) => Found::Token {
                at,
                text: ")".to_owned(),
            },
            (None, Close::End(at)) => Found::End { at },
        },
    })
}

fn closed(extra: &[Form], close: Close) -> Result<(), Error> {
    match (extra, close) {
        ([], Close::At(_)) => Ok(()),
        _ => unexpected(")", extra.first(), close),
    }
}

fn named(text: &str, at: usize, expected: &'static str) -> Result<Name, Error> {
    text.parse::<Name>().map_err(|e| Error::Syntax {
        expected,
        found: Found::Token { at, text: e.0 },
    })
}

fn claimed(text: &str) -> Option<&str> {
    (text.strip_prefix("px-").is_some_and(|digits| {
        !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
    }) || (text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))))
    .then_some(text)
}

fn set(form: &Form) -> Result<Set, Error> {
    match form {
        Form::Word { text: "*", .. } => Ok(Set::All),
        Form::Literal { text, .. } => Ok(Set::Literal((*text).to_owned())),
        Form::Word { at, text } => match claimed(text) {
            Some(claim) => Ok(Set::Literal(claim.to_owned())),
            None => named(text, *at, "a set").map(Set::Named),
        },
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
                        Close::At(_) => Ok(Set::Intersect(terms)),
                        Close::End(_) => unexpected("a set or )", None, *close),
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
        Form::Word { at, text } => match claimed(text) {
            Some(claim) => Err(Error::Syntax {
                expected: "a relation",
                found: Found::Token {
                    at: *at,
                    text: claim.to_owned(),
                },
            }),
            None => named(text, *at, "a relation").map(Relation::Named),
        },
        Form::Literal { at, text } => Err(Error::Syntax {
            expected: "a relation",
            found: Found::Token {
                at: *at,
                text: quoted(text),
            },
        }),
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
                        (false, Close::At(_)) => Ok(Relation::Intersect(terms)),
                        (true, _) | (false, Close::End(_)) => {
                            unexpected("a relation", None, *close)
                        }
                    }),
                _ => unexpected(RELATIONS, items.first(), *close),
            },
            _ => unexpected(RELATIONS, items.first(), *close),
        },
    }
}

fn finished<T>(term: T, next: Option<&Form>, stray: Close) -> Result<T, Error> {
    match (next, stray) {
        (None, Close::End(_)) => Ok(term),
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

pub fn query(view: &View, term: &Term) -> Result<Vec<String>, Unknown> {
    let created = |members: &BTreeSet<String>| -> Vec<String> {
        let named: BTreeSet<&String> = view.order.iter().collect();
        view.order
            .iter()
            .filter(|member| members.contains(*member))
            .chain(members.iter().filter(|member| !named.contains(member)))
            .cloned()
            .collect()
    };
    match term {
        Term::Set(set) | Term::Sort(Order::Created, set) => Ok(created(&eval(set, view)?)),
        Term::Sort(Order::Topo(r), set) => {
            let members = eval(set, view)?;
            let before: BTreeSet<(String, String)> =
                denote(&Relation::Closure(Box::new(r.clone())), view)?
                    .into_iter()
                    .filter(|(from, to)| {
                        from != to && members.contains(from) && members.contains(to)
                    })
                    .collect();
            let left = created(&members);
            Ok(left
                .iter()
                .fold((Vec::new(), left.clone()), |(taken, left), _| {
                    let next = left
                        .iter()
                        .position(|member| {
                            !before
                                .iter()
                                .any(|(from, to)| to == member && left.contains(from))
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

impl View {
    pub fn left<R>(
        &self,
        assigned: &BTreeMap<String, String>,
        among: &BTreeSet<String>,
        found: impl FnOnce(Vec<(String, String)>) -> R,
        refused: impl FnOnce(String) -> R,
    ) -> R {
        let selected: Vec<(Vec<(&String, BTreeSet<String>)>, Vec<String>)> = assigned
            .iter()
            .map(|(key, text)| {
                let answered: Result<Vec<String>, String> =
                    match <Term as FromStr>::from_str(text) {
                        Ok(term) => match query(self, &term) {
                            Ok(claims) => Ok(claims),
                            Err(e) => Err(e.to_string()),
                        },
                        Err(e) => Err(e.to_string()),
                    };
                match answered {
                    Ok(claims) => (
                        vec![(
                            key,
                            claims
                                .into_iter()
                                .filter(|claim| {
                                    among.contains(claim) && !self.aside.contains(claim)
                                })
                                .collect(),
                        )],
                        Vec::new(),
                    ),
                    Err(why) => (
                        Vec::new(),
                        vec![format!("the query {text} of the machine {key}: {why}")],
                    ),
                }
            })
            .collect();
        let signed: BTreeSet<(&String, &String)> = self
            .actions
            .iter()
            .map(|action| (&action.claim, &action.key))
            .collect();
        match selected.iter().flat_map(|(_, whys)| whys).next() {
            Some(why) => refused(why.clone()),
            None => found(
                self.order
                    .iter()
                    .filter(|claim| self.claims.contains_key(*claim))
                    .flat_map(|claim| {
                        selected
                            .iter()
                            .flat_map(|(machines, _)| machines)
                            .filter(|(key, claims)| {
                                claims.contains(claim) && !signed.contains(&(claim, *key))
                            })
                            .map(|(key, _)| (claim.clone(), (*key).clone()))
                            .collect::<Vec<(String, String)>>()
                    })
                    .collect(),
            ),
        }
    }
}

fn eval(term: &Set, view: &View) -> Result<BTreeSet<String>, Unknown> {
    let numbered = |claim: &String| view.numbers.get(claim).map(|number| format!("px-{number}"));
    match term {
        Set::All => Ok(view.claims.keys().cloned().collect()),
        Set::Literal(id) => Ok(view
            .order
            .iter()
            .chain(&view.aside)
            .chain(view.sets.values().flatten())
            .chain(
                view.relations
                    .values()
                    .flatten()
                    .flat_map(|(from, to)| [from, to]),
            )
            .filter(|member| *member == id || numbered(member).as_ref() == Some(id))
            .cloned()
            .collect()),
        Set::Named(name) if name.0 == "aside" => Ok(view.aside.clone()),
        Set::Named(name) => view
            .sets
            .get(&name.0)
            .cloned()
            .ok_or_else(|| Unknown::Set(name.clone())),
        Set::Union(a, b) => Ok(&eval(a, view)? | &eval(b, view)?),
        Set::Intersect(terms) => terms
            .iter()
            .map(|term| eval(term, view))
            .collect::<Result<Vec<_>, _>>()
            .map(|sets| {
                sets.into_iter()
                    .reduce(|met, set| &met & &set)
                    .unwrap_or_else(|| view.claims.keys().cloned().collect())
            }),
        Set::Minus(a, b) => Ok(&eval(a, view)? - &eval(b, view)?),
        Set::Image(r, s) => {
            let pairs = denote(r, view)?;
            let members = eval(s, view)?;
            Ok(pairs
                .into_iter()
                .filter(|(from, _)| members.contains(from))
                .map(|(_, to)| to)
                .collect())
        }
        Set::Accepted(s) => Ok(accepted(view, &eval(s, view)?)),
        Set::Match(text) => {
            let needle = text.to_lowercase();
            Ok(view
                .claims
                .iter()
                .filter(|(claim, entry)| {
                    [
                        Some((*claim).clone()),
                        numbered(claim),
                        Some(
                            entry
                                .statement
                                .utf8_chunks()
                                .flat_map(|chunk| {
                                    chunk.valid().chars().chain(std::iter::repeat_n(
                                        '\u{FFFD}',
                                        chunk.invalid().len(),
                                    ))
                                })
                                .collect::<String>(),
                        ),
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

fn denote(term: &Relation, view: &View) -> Result<BTreeSet<(String, String)>, Unknown> {
    match term {
        Relation::Named(name) => view
            .relation(&name.0)
            .cloned()
            .ok_or_else(|| Unknown::Relation(name.clone())),
        Relation::Converse(r) => Ok(denote(r, view)?
            .into_iter()
            .map(|(from, to)| (to, from))
            .collect()),
        Relation::Closure(r) => denote(r, view).map(|r| closure(&r)),
        Relation::Union(a, b) => Ok(&denote(a, view)? | &denote(b, view)?),
        Relation::Minus(a, b) => Ok(&denote(a, view)? - &denote(b, view)?),
        Relation::Intersect(terms) => terms
            .iter()
            .map(|term| denote(term, view))
            .collect::<Result<Vec<BTreeSet<(String, String)>>, Unknown>>()
            .map(|relations| {
                relations
                    .into_iter()
                    .reduce(|met, relation| &met & &relation)
                    .unwrap_or_default()
            }),
    }
}
