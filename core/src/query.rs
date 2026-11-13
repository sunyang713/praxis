//! The query (PD19): a term whose value is a set of claims, written as an
//! s-expression, and outermost, a sort of one (PD31), whose value is a
//! sequence. Every view of every interface is one (P22).
//!
//! ```text
//! query    = set | "(" "sort" key set ")"
//! key      = "created" | "(" "topo" relation ")"
//! set      = "*" | literal | name
//!          | "(" "union" set set ")" | "(" "intersect" set* ")"
//!          | "(" "minus" set set ")" | "(" "image" relation set ")"
//!          | "(" "match" literal ")"
//! relation = name | "(" "converse" relation ")" | "(" "closure" relation ")"
//! literal  = '"' (any character but '"' or '\', or '\' then any character)* '"'
//! name     = [a-z] [a-z0-9-]*
//! ```
//!
//! A literal is a claim id, or in `match` a text; a name is a set or a
//! relation that a `Structure` interprets. `intersect` takes any number of
//! sets (PD29): `*` is its identity, so `(intersect)` is `*`. `(image R S)`
//! is everything one step of R reaches from S; `(closure R)` is R followed
//! one or more times; `(match "t")` is the claims whose text contains t
//! (PD24). complete-spec's vocabulary
//! (`:412-449`) derives from these: `sub` is `(image (converse part) _)`,
//! `(source sup S)` is `(minus S (image (converse part) *))`. A set's
//! sequence is creation order; `(sort (topo R) S)` puts each claim of S
//! before every claim of S that `(closure R)` reaches from it.

use praxis_graph::Snapshot;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::ControlFlow;
use std::str::FromStr;

/// A term whose value is a set of claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Set {
    All,
    Claim(String),
    Named(Name),
    Union(Box<Set>, Box<Set>),
    Intersect(Vec<Set>),
    Minus(Box<Set>, Box<Set>),
    Image(Rel, Box<Set>),
    Match(String),
}

/// The outermost term (PD31): a set, or a set sorted by a key. Its value is
/// a sequence of claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Set(Set),
    Sort(Key, Set),
}

/// What a sort orders by: creation, or a relation's topology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    Created,
    Topo(Rel),
}

/// A term whose value is a binary relation on claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rel {
    Named(Name),
    Converse(Box<Rel>),
    Closure(Box<Rel>),
}

/// A set's or a relation's name. Made only by `FromStr`, so it prints as
/// itself and parses back as a name.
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

impl fmt::Display for Set {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => f.write_str("*"),
            Self::Claim(id) => f.write_str(&quoted(id)),
            Self::Named(name) => write!(f, "{name}"),
            Self::Union(a, b) => write!(f, "(union {a} {b})"),
            Self::Intersect(terms) => write!(
                f,
                "(intersect{})",
                terms
                    .iter()
                    .map(|term| format!(" {term}"))
                    .collect::<String>()
            ),
            Self::Minus(a, b) => write!(f, "(minus {a} {b})"),
            Self::Image(r, s) => write!(f, "(image {r} {s})"),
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

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created => f.write_str("created"),
            Self::Topo(r) => write!(f, "(topo {r})"),
        }
    }
}

impl fmt::Display for Rel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Named(name) => write!(f, "{name}"),
            Self::Converse(r) => write!(f, "(converse {r})"),
            Self::Closure(r) => write!(f, "(closure {r})"),
        }
    }
}

/// Where the grammar stopped matching. `at` counts characters from 0.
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
    /// A literal opened at `at` and never closed.
    Unclosed { at: usize },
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
enum Kind {
    Open,
    Close,
    Word(String),
    Literal(String),
}

// A token and the characters it spans, `at` up to `end`, counted from 0.
#[derive(Debug)]
struct Token {
    at: usize,
    end: usize,
    kind: Kind,
}

impl Token {
    fn text(&self) -> String {
        match &self.kind {
            Kind::Open => "(".to_owned(),
            Kind::Close => ")".to_owned(),
            Kind::Word(text) => text.clone(),
            Kind::Literal(text) => quoted(text),
        }
    }
}

// The lexer as a Mealy machine over characters: its state is what the
// characters since the last token have begun.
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

// The character `c` at `at`, read between tokens.
fn begin(tokens: Vec<Token>, at: usize, c: char) -> (Vec<Token>, Lex) {
    match c {
        '(' => (
            push(
                tokens,
                Token {
                    at,
                    end: at + 1,
                    kind: Kind::Open,
                },
            ),
            Lex::Between,
        ),
        ')' => (
            push(
                tokens,
                Token {
                    at,
                    end: at + 1,
                    kind: Kind::Close,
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

// The source's tokens, each with the characters it spans, and where a
// literal the source leaves open begins.
fn lex(source: &str) -> (Vec<Token>, Option<usize>) {
    {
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
                            end: i + 1,
                            kind: Kind::Literal(text),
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
                (Lex::Word { at, text }, c)
                    if c.is_whitespace() || matches!(c, '(' | ')' | '"') =>
                {
                    begin(
                        push(
                            tokens,
                            Token {
                                at,
                                end: i,
                                kind: Kind::Word(text),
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
        match last {
            Lex::Between => (lexed, None),
            Lex::Word { at, text } => (
                push(
                    lexed,
                    Token {
                        at,
                        end: source.chars().count(),
                        kind: Kind::Word(text),
                    },
                ),
                None,
            ),
            Lex::Literal { at, .. } => (lexed, Some(at)),
        }
    }
}

// The source's tokens, for a parser: a literal left open is an error.
fn tokens(source: &str) -> Result<Vec<Token>, Error> {
    match lex(source) {
        (tokens, None) => Ok(tokens),
        (_, Some(at)) => Err(Error::Unclosed { at }),
    }
}

/// The words of the grammar: each form's head, and `created`.
const KEYWORDS: [&str; 10] = [
    "sort",
    "created",
    "topo",
    "union",
    "intersect",
    "minus",
    "image",
    "match",
    "converse",
    "closure",
];

/// What a piece of a query's text is, for an interface that colors it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Space,
    Paren,
    /// A word of the grammar (`KEYWORDS`): a form's head, or `created`.
    Keyword,
    /// Any other word: a set's or a relation's name, which a `Structure`
    /// knows or does not.
    Name,
    /// `*`, every claim.
    All,
    /// A quoted text, or one left open at the end.
    Literal,
}

/// The text cut into its pieces, each with what it is, as the parser's
/// lexer reads it. Total: the pieces' texts, in order, are the text, a
/// partial or malformed query's too, so a prompt can color what is being
/// typed.
pub fn parts(source: &str) -> Vec<(Part, String)> {
    let (tokens, unclosed) = lex(source);
    let text = |at: usize, end: usize| source.chars().skip(at).take(end - at).collect::<String>();
    let length = source.chars().count();
    let (pieces, end) = tokens
        .iter()
        .fold((Vec::new(), 0), |(pieces, from), token| {
            let part = match &token.kind {
                Kind::Open | Kind::Close => Part::Paren,
                Kind::Literal(_) => Part::Literal,
                Kind::Word(word) if word == "*" => Part::All,
                Kind::Word(word) if KEYWORDS.contains(&word.as_str()) => Part::Keyword,
                Kind::Word(_) => Part::Name,
            };
            (
                pieces
                    .into_iter()
                    .chain([
                        (Part::Space, text(from, token.at)),
                        (part, text(token.at, token.end)),
                    ])
                    .collect::<Vec<_>>(),
                token.end,
            )
        });
    // What follows the last token: a literal left open, else spaces.
    let tail = unclosed.map_or_else(
        || vec![(Part::Space, text(end, length))],
        |at| {
            vec![
                (Part::Space, text(end, at)),
                (Part::Literal, text(at, length)),
            ]
        },
    );
    pieces
        .into_iter()
        .chain(tail)
        .filter(|(_, piece)| !piece.is_empty())
        .collect()
}

// A parse that took every token.
fn whole<T>((term, rest): (T, &[Token])) -> Result<T, Error> {
    match rest {
        [] => Ok(term),
        _ => syntax("the end of the query", rest),
    }
}

impl FromStr for Set {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self, Error> {
        whole(set(&tokens(source)?)?)
    }
}

impl FromStr for Term {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self, Error> {
        let lexed = tokens(source)?;
        whole(match lexed.as_slice() {
            [
                Token {
                    kind: Kind::Open, ..
                },
                Token {
                    kind: Kind::Word(head),
                    ..
                },
                rest @ ..,
            ] if head == "sort" => {
                let (key, rest) = match rest {
                    [
                        Token {
                            kind: Kind::Word(word),
                            ..
                        },
                        rest @ ..,
                    ] if word == "created" => Ok((Key::Created, rest)),
                    [
                        Token {
                            kind: Kind::Open, ..
                        },
                        Token {
                            kind: Kind::Word(head),
                            ..
                        },
                        rest @ ..,
                    ] if head == "topo" => {
                        let (r, rest) = relation(rest)?;
                        let ((), rest) = close(rest)?;
                        Ok((Key::Topo(r), rest))
                    }
                    _ => syntax("created or (topo R)", rest),
                }?;
                let (s, rest) = set(rest)?;
                let ((), rest) = close(rest)?;
                Ok((Self::Sort(key, s), rest))
            }
            all => set(all).map(|(s, rest)| (Self::Set(s), rest)),
        }?)
    }
}

type Parsed<'t, T> = Result<(T, &'t [Token]), Error>;

fn syntax<T>(expected: &'static str, tokens: &[Token]) -> Result<T, Error> {
    Err(Error::Syntax {
        expected,
        found: tokens.first().map_or(Found::End, |token| Found::Token {
            at: token.at,
            text: token.text(),
        }),
    })
}

fn close(tokens: &[Token]) -> Parsed<'_, ()> {
    match tokens {
        [
            Token {
                kind: Kind::Close, ..
            },
            rest @ ..,
        ] => Ok(((), rest)),
        _ => syntax(")", tokens),
    }
}

fn name<'t>(tokens: &'t [Token], expected: &'static str) -> Parsed<'t, Name> {
    match tokens {
        [
            Token {
                at,
                kind: Kind::Word(text),
                ..
            },
            rest @ ..,
        ] => text
            .parse::<Name>()
            .map(|name| (name, rest))
            .map_err(|e| Error::Syntax {
                expected,
                found: Found::Token { at: *at, text: e.0 },
            }),
        _ => syntax(expected, tokens),
    }
}

fn binary(tokens: &[Token], make: fn(Box<Set>, Box<Set>) -> Set) -> Parsed<'_, Set> {
    let (a, rest) = set(tokens)?;
    let (b, rest) = set(rest)?;
    let ((), rest) = close(rest)?;
    Ok((make(Box::new(a), Box::new(b)), rest))
}

// Sets up to the form's `)`, which it takes.
fn sets(tokens: &[Token]) -> Parsed<'_, Vec<Set>> {
    match tokens {
        [
            Token {
                kind: Kind::Close, ..
            },
            rest @ ..,
        ] => Ok((Vec::new(), rest)),
        [] => syntax("a set or )", tokens),
        _ => {
            let (first, rest) = set(tokens)?;
            let (others, rest) = sets(rest)?;
            Ok((std::iter::once(first).chain(others).collect(), rest))
        }
    }
}

fn unary(tokens: &[Token], make: fn(Box<Rel>) -> Rel) -> Parsed<'_, Rel> {
    let (r, rest) = relation(tokens)?;
    let ((), rest) = close(rest)?;
    Ok((make(Box::new(r)), rest))
}

const HEADS: &str = "union, intersect, minus, image, or match";

fn set(tokens: &[Token]) -> Parsed<'_, Set> {
    match tokens {
        [
            Token {
                kind: Kind::Word(text),
                ..
            },
            rest @ ..,
        ] if text == "*" => Ok((Set::All, rest)),
        [
            Token {
                kind: Kind::Literal(id),
                ..
            },
            rest @ ..,
        ] => Ok((Set::Claim(id.clone()), rest)),
        [
            Token {
                kind: Kind::Word(_),
                ..
            },
            ..,
        ] => name(tokens, "a set").map(|(name, rest)| (Set::Named(name), rest)),
        [
            Token {
                kind: Kind::Open, ..
            },
            form @ ..,
        ] => match form {
            [
                Token {
                    kind: Kind::Word(head),
                    ..
                },
                rest @ ..,
            ] => match head.as_str() {
                "union" => binary(rest, Set::Union),
                "intersect" => sets(rest).map(|(terms, rest)| (Set::Intersect(terms), rest)),
                "minus" => binary(rest, Set::Minus),
                "image" => {
                    let (r, rest) = relation(rest)?;
                    let (s, rest) = set(rest)?;
                    let ((), rest) = close(rest)?;
                    Ok((Set::Image(r, Box::new(s)), rest))
                }
                "match" => match rest {
                    [
                        Token {
                            kind: Kind::Literal(text),
                            ..
                        },
                        rest @ ..,
                    ] => {
                        let ((), rest) = close(rest)?;
                        Ok((Set::Match(text.clone()), rest))
                    }
                    _ => syntax("a literal", rest),
                },
                _ => syntax(HEADS, form),
            },
            _ => syntax(HEADS, form),
        },
        _ => syntax("a set", tokens),
    }
}

fn relation(tokens: &[Token]) -> Parsed<'_, Rel> {
    match tokens {
        [
            Token {
                kind: Kind::Word(_),
                ..
            },
            ..,
        ] => name(tokens, "a relation").map(|(name, rest)| (Rel::Named(name), rest)),
        [
            Token {
                kind: Kind::Open, ..
            },
            form @ ..,
        ] => match form {
            [
                Token {
                    kind: Kind::Word(head),
                    ..
                },
                rest @ ..,
            ] => match head.as_str() {
                "converse" => unary(rest, Rel::Converse),
                "closure" => unary(rest, Rel::Closure),
                _ => syntax("converse or closure", form),
            },
            _ => syntax("converse or closure", form),
        },
        _ => syntax("a relation", tokens),
    }
}

pub type Relation = BTreeSet<(String, String)>;

/// What a query's names denote: the claims, in creation order, which a
/// sequence follows; each named set and relation (in model theory, a
/// structure for the query's signature); and each claim's texts, which
/// `match` reads. `structure` gives the graph's; an interface or a plugin
/// adds its own names to it before `eval` (P22's plugin seam, PD21's
/// `focus`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Structure {
    pub claims: Vec<String>,
    pub sets: BTreeMap<Name, BTreeSet<String>>,
    pub relations: BTreeMap<Name, Relation>,
    pub texts: BTreeMap<String, Vec<String>>,
}

/// The graph's names: sets `true`, `proved`, `leased`, `stale`, `queued`
/// (PD58); relations `part` (claim to its parent), `dep` (claim to what it
/// depends on), `supersede` (claim to the claim it replaces). Each claim's
/// texts are its id, its request, and its proof's bytes from `proofs` read as
/// UTF-8, invalid bytes replaced (PD24).
pub fn structure(snapshot: &Snapshot, proofs: &BTreeMap<String, Vec<u8>>) -> Structure {
    let name = |text: &str| Name(text.to_owned());
    Structure {
        texts: snapshot
            .claims
            .iter()
            .map(|c| {
                (
                    c.id.clone(),
                    [c.id.clone(), c.request.clone()]
                        .into_iter()
                        .chain(
                            proofs
                                .get(&c.id)
                                .map(|bytes| String::from_utf8_lossy(bytes).into_owned()),
                        )
                        .collect(),
                )
            })
            .collect(),
        claims: snapshot.claims.iter().map(|c| c.id.clone()).collect(),
        sets: [
            ("true", snapshot.truth.clone()),
            ("proved", snapshot.proof.keys().cloned().collect()),
            ("leased", snapshot.leased.clone()),
            ("stale", snapshot.stale.clone()),
            ("queued", snapshot.queued.iter().cloned().collect()),
        ]
        .into_iter()
        .map(|(text, members)| (name(text), members))
        .collect(),
        relations: [
            ("part", snapshot.part.clone()),
            ("dep", snapshot.dependency.clone()),
            ("supersede", snapshot.supersede.clone()),
        ]
        .into_iter()
        .map(|(text, pairs)| (name(text), pairs))
        .collect(),
    }
}

/// A name the structure does not interpret.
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

/// The term's claims in sequence (PD31): a set's, and a sort by `created`,
/// in creation order; a sort by `(topo R)`, each claim before every claim
/// that `(closure R)` reaches from it, ties in creation order, and on a
/// cycle the oldest claim left first.
pub fn sequence(term: &Term, structure: &Structure) -> Result<Vec<String>, Unknown> {
    let created = |members: &BTreeSet<String>| -> Vec<String> {
        structure
            .claims
            .iter()
            .filter(|claim| members.contains(*claim))
            .cloned()
            .collect()
    };
    match term {
        Term::Set(set) | Term::Sort(Key::Created, set) => Ok(created(&eval(set, structure)?)),
        Term::Sort(Key::Topo(r), set) => {
            let members = eval(set, structure)?;
            let before: Relation = denote(&Rel::Closure(Box::new(r.clone())), structure)?
                .into_iter()
                .filter(|(x, y)| x != y && members.contains(x) && members.contains(y))
                .collect();
            // Kahn's algorithm: each step takes the oldest claim left that no
            // claim left precedes.
            let left = created(&members);
            Ok(left
                .iter()
                .fold((Vec::new(), left.clone()), |(taken, left), _| {
                    let next = left
                        .iter()
                        .position(|claim| {
                            !before.iter().any(|(x, y)| y == claim && left.contains(x))
                        })
                        .unwrap_or(0);
                    let (picked, rest): (Vec<_>, Vec<_>) = left
                        .into_iter()
                        .enumerate()
                        .partition(|(index, _)| *index == next);
                    (
                        taken
                            .into_iter()
                            .chain(picked.into_iter().map(|(_, claim)| claim))
                            .collect(),
                        rest.into_iter().map(|(_, claim)| claim).collect(),
                    )
                })
                .0)
        }
    }
}

/// The term's value. A literal naming no claim is the empty set.
pub fn eval(term: &Set, structure: &Structure) -> Result<BTreeSet<String>, Unknown> {
    let all = || {
        structure
            .claims
            .iter()
            .cloned()
            .collect::<BTreeSet<String>>()
    };
    match term {
        Set::All => Ok(all()),
        Set::Claim(id) => Ok(structure
            .claims
            .iter()
            .filter(|claim| *claim == id)
            .cloned()
            .collect()),
        Set::Named(name) => structure
            .sets
            .get(name)
            .cloned()
            .ok_or_else(|| Unknown::Set(name.clone())),
        Set::Union(a, b) => Ok(&eval(a, structure)? | &eval(b, structure)?),
        Set::Intersect(terms) => terms
            .iter()
            .try_fold(all(), |claims, term| Ok(&claims & &eval(term, structure)?)),
        Set::Minus(a, b) => Ok(&eval(a, structure)? - &eval(b, structure)?),
        Set::Image(r, s) => {
            let pairs = denote(r, structure)?;
            let from = eval(s, structure)?;
            Ok(pairs
                .into_iter()
                .filter(|(x, _)| from.contains(x))
                .map(|(_, y)| y)
                .collect())
        }
        Set::Match(text) => {
            let needle = text.to_lowercase();
            Ok(structure
                .texts
                .iter()
                .filter(|(_, texts)| {
                    texts
                        .iter()
                        .any(|haystack| haystack.to_lowercase().contains(&needle))
                })
                .map(|(claim, _)| claim.clone())
                .collect())
        }
    }
}

fn denote(term: &Rel, structure: &Structure) -> Result<Relation, Unknown> {
    match term {
        Rel::Named(name) => structure
            .relations
            .get(name)
            .cloned()
            .ok_or_else(|| Unknown::Relation(name.clone())),
        Rel::Converse(r) => Ok(denote(r, structure)?
            .into_iter()
            .map(|(x, y)| (y, x))
            .collect()),
        // R+, the least fixed point of S ↦ R ∪ (S ; R). One step of R from
        // `b` is the pairs sorted from `(b, "")` while their first is `b`. A
        // simple path uses each pair at most once, so `r.len()` rounds reach
        // the fixed point.
        Rel::Closure(r) => denote(r, structure).map(|r| {
            match (0..=r.len()).try_fold(r.clone(), |s, _| {
                let next: Relation = r
                    .iter()
                    .cloned()
                    .chain(s.iter().flat_map(|(a, b)| {
                        r.range((b.clone(), String::new())..)
                            .take_while(move |(x, _)| x == b)
                            .map(move |(_, c)| (a.clone(), c.clone()))
                    }))
                    .collect();
                if next == s {
                    ControlFlow::Break(s)
                } else {
                    ControlFlow::Continue(next)
                }
            }) {
                ControlFlow::Break(s) | ControlFlow::Continue(s) => s,
            }
        }),
    }
}
