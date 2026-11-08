//! The machine notation (automata-spec `:98-122`): text in, `Machine<()>` out.
//!
//! ```text
//! machine      = "machine" name "{" declaration* transition* "}"
//! declaration  = name "[" annotation ("," annotation)* "]"
//! annotation   = "initial" | "final" | see | "auto-accept"
//! see          = "see" name+
//! transition   = name "--" event "-->" name
//! event        = "done" | "fail"
//! name         = identifier
//! ```
//!
//! Tokens are the words between whitespace and `{ } [ ] ,`, so `--` and
//! `-->` stand apart from names by whitespace. `:111` leaves `identifier`
//! open; here it is an ASCII letter, digit, or `_`, then any of those or `-`.
//! That admits every name of `:306-383` (`implement-verify`, `s0`) and never
//! `--` or `-->`. Keywords are positional, so a state may be named `done`
//! (`:310`).
//!
//! Labels are dropped once resolved: "The interpreter works with state
//! indices derived from declaration order" (`:122`). The non-final
//! declarations, in order, are the steps, and β binds them in that order, so
//! `initial` is on the first non-final declaration; anywhere else it would
//! reorder β.

use crate::{Accept, Invalid, Machine, Step, Symbol, Target};
use std::collections::BTreeMap;
use std::fmt;
use std::ops::ControlFlow;

const PUNCTUATION: [char; 5] = ['{', '}', '[', ']', ','];

#[derive(Clone, Copy, Debug)]
struct Token<'s> {
    line: usize,
    text: &'s str,
}

/// Where the grammar stopped matching.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    Token { line: usize, text: String },
    End,
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token { line, text } => write!(f, "`{text}` on line {line}"),
            Self::End => write!(f, "the end of the text"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The text is not a sentence of `:104-112`.
    Syntax {
        expected: &'static str,
        found: Found,
    },
    /// S is a set of names: one declaration each.
    Redeclared { state: String },
    /// An annotation, or a `see` target, given twice on one declaration.
    Repeated { state: String, annotation: String },
    /// A final state is not s₀ (`:17`: "s₀ ∉ F") and has no V, since β
    /// covers only S \ F (`:52`).
    FinalExcludes {
        state: String,
        annotation: &'static str,
    },
    /// `auto-accept` is a final state's policy (complete-spec `:151`).
    AutoAcceptNeedsFinal { state: String },
    /// No non-final declaration is `initial`.
    NoInitial,
    /// `initial` on a declaration other than the first non-final one.
    InitialNotFirst { state: String },
    /// A `see` or transition names a state that is not declared.
    Undeclared { name: String },
    /// A final state runs nothing, so it has no output to see. `:20` allows
    /// V(s) ⊆ S; `Step::see` narrows it to S \ F.
    SeesFinal { state: String, target: String },
    /// δ is undefined on F (`:19`).
    FromFinal { state: String },
    /// δ is a function: one row per (state, event).
    Twice { state: String, symbol: Symbol },
    /// The tuple fails `Machine::new`.
    Invalid(Invalid),
}

fn word(symbol: Symbol) -> &'static str {
    match symbol {
        Symbol::Done => "done",
        Symbol::Fail => "fail",
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { expected, found } => write!(f, "expected {expected}, found {found}"),
            Self::Redeclared { state } => write!(f, "{state} is declared twice"),
            Self::Repeated { state, annotation } => {
                write!(f, "{state} has `{annotation}` twice")
            }
            Self::FinalExcludes { state, annotation } => {
                write!(f, "{state} is final, so it cannot have `{annotation}`")
            }
            Self::AutoAcceptNeedsFinal { state } => {
                write!(f, "{state} has `auto-accept` but is not final")
            }
            Self::NoInitial => write!(f, "no non-final state is initial"),
            Self::InitialNotFirst { state } => write!(
                f,
                "{state} is initial but is not the first non-final declaration"
            ),
            Self::Undeclared { name } => write!(f, "{name} is not a declared state"),
            Self::SeesFinal { state, target } => {
                write!(f, "{state} sees {target}, which is final")
            }
            Self::FromFinal { state } => write!(f, "{state} is final and has a transition"),
            Self::Twice { state, symbol } => {
                write!(f, "{state} has two `{}` transitions", word(*symbol))
            }
            Self::Invalid(invalid) => write!(f, "{invalid}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Invalid(invalid) => Some(invalid),
            Self::Syntax { .. }
            | Self::Redeclared { .. }
            | Self::Repeated { .. }
            | Self::FinalExcludes { .. }
            | Self::AutoAcceptNeedsFinal { .. }
            | Self::NoInitial
            | Self::InitialNotFirst { .. }
            | Self::Undeclared { .. }
            | Self::SeesFinal { .. }
            | Self::FromFinal { .. }
            | Self::Twice { .. } => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flag {
    Initial,
    Final,
    AutoAccept,
}

/// A flag keeps the word it was written as, which names it in `Repeated`.
enum Annotation<'s> {
    Flag(Flag, &'s str),
    See(Vec<&'s str>),
}

struct Declaration<'s> {
    state: &'s str,
    annotations: Vec<Annotation<'s>>,
}

struct Transition<'s> {
    from: &'s str,
    symbol: Symbol,
    to: &'s str,
}

enum Kind<'s> {
    Step { initial: bool, see: Vec<&'s str> },
    Final(Accept),
}

type Parsed<'t, 's, T> = Result<(T, &'t [Token<'s>]), Error>;

fn syntax<T>(expected: &'static str, tokens: &[Token<'_>]) -> Result<T, Error> {
    Err(Error::Syntax {
        expected,
        found: tokens.first().map_or(Found::End, |token| Found::Token {
            line: token.line,
            text: token.text.to_owned(),
        }),
    })
}

fn keyword<'t, 's>(tokens: &'t [Token<'s>], word: &'static str) -> Parsed<'t, 's, ()> {
    match tokens {
        [token, rest @ ..] if token.text == word => Ok(((), rest)),
        _ => syntax(word, tokens),
    }
}

fn name<'t, 's>(tokens: &'t [Token<'s>]) -> Parsed<'t, 's, &'s str> {
    match tokens {
        [token, rest @ ..]
            if token.text.chars().enumerate().all(|(index, c)| {
                c.is_ascii_alphanumeric() || c == '_' || (index > 0 && c == '-')
            }) =>
        {
            Ok((token.text, rest))
        }
        _ => syntax("a name", tokens),
    }
}

/// The candidate whose word is the next token.
fn one_of<'t, 's, T: Copy, const N: usize>(
    tokens: &'t [Token<'s>],
    candidates: [T; N],
    word: fn(T) -> &'static str,
    expected: &'static str,
) -> Parsed<'t, 's, T> {
    tokens
        .split_first()
        .and_then(|(token, rest)| {
            candidates
                .into_iter()
                .find(|candidate| word(*candidate) == token.text)
                .map(|candidate| (candidate, rest))
        })
        .map_or_else(|| syntax(expected, tokens), Ok)
}

/// Zero or more items, while `item` finds one starting at the next tokens.
/// Every item takes at least one token, so `tokens.len() + 1` rounds reach
/// the round where `item` finds none.
fn many<'t, 's, T>(
    tokens: &'t [Token<'s>],
    item: impl Fn(&'t [Token<'s>]) -> Option<Parsed<'t, 's, T>>,
) -> Parsed<'t, 's, Vec<T>> {
    match (0..=tokens.len()).try_fold((Vec::new(), tokens), |(items, rest), _| match item(rest) {
        None => ControlFlow::Break(Ok((items, rest))),
        Some(Err(error)) => ControlFlow::Break(Err(error)),
        Some(Ok((one, rest))) => ControlFlow::Continue((
            items.into_iter().chain(std::iter::once(one)).collect(),
            rest,
        )),
    }) {
        ControlFlow::Break(parsed) => parsed,
        ControlFlow::Continue(state) => Ok(state),
    }
}

fn annotation<'t, 's>(tokens: &'t [Token<'s>]) -> Parsed<'t, 's, Annotation<'s>> {
    match tokens {
        [see, rest @ ..] if see.text == "see" => {
            let (first, rest) = name(rest)?;
            let (more, rest) = many(rest, |rest| match rest {
                [token, ..] if token.text != "," && token.text != "]" => Some(name(rest)),
                _ => None,
            })?;
            Ok((
                Annotation::See(std::iter::once(first).chain(more).collect()),
                rest,
            ))
        }
        [token, ..] => one_of(
            tokens,
            [Flag::Initial, Flag::Final, Flag::AutoAccept],
            |flag| match flag {
                Flag::Initial => "initial",
                Flag::Final => "final",
                Flag::AutoAccept => "auto-accept",
            },
            "initial, final, see, or auto-accept",
        )
        .map(|(flag, rest)| (Annotation::Flag(flag, token.text), rest)),
        [] => syntax("initial, final, see, or auto-accept", tokens),
    }
}

/// The first item equal to an earlier one.
fn first_repeat<T: PartialEq>(items: &[T]) -> Option<&T> {
    items.iter().enumerate().find_map(|(index, item)| {
        items
            .iter()
            .take(index)
            .any(|earlier| earlier == item)
            .then_some(item)
    })
}

/// Parses one machine definition: the grammar first, then the constraints
/// of `:13-20` on what it names.
pub fn parse(source: &str) -> Result<Machine<()>, Error> {
    let tokens: Vec<Token<'_>> = source
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
            line.split_whitespace()
                .flat_map(|chunk| {
                    chunk
                        .split(PUNCTUATION)
                        .zip(
                            chunk
                                .matches(PUNCTUATION)
                                .map(Some)
                                .chain(std::iter::once(None)),
                        )
                        .flat_map(|(word, punctuation)| std::iter::once(word).chain(punctuation))
                        .filter(|text| !text.is_empty())
                })
                .map(move |text| Token {
                    line: index + 1,
                    text,
                })
        })
        .collect();
    let ((), rest) = keyword(&tokens, "machine")?;
    // "The machine name is an author convenience" (`:120`).
    let (_, rest) = name(rest)?;
    let ((), rest) = keyword(rest, "{")?;
    let (declarations, rest) = many(rest, |rest| match rest {
        [_, open, ..] if open.text == "[" => Some(name(rest).and_then(|(state, rest)| {
            let ((), rest) = keyword(rest, "[")?;
            let (first, rest) = annotation(rest)?;
            let (more, rest) = many(rest, |rest| match rest {
                [comma, after @ ..] if comma.text == "," => Some(annotation(after)),
                _ => None,
            })?;
            let ((), rest) = keyword(rest, "]")?;
            Ok((
                Declaration {
                    state,
                    annotations: std::iter::once(first).chain(more).collect(),
                },
                rest,
            ))
        })),
        _ => None,
    })?;
    let (transitions, rest) = many(rest, |rest| match rest {
        [_, arrow, ..] if arrow.text == "--" => Some(name(rest).and_then(|(from, rest)| {
            let ((), rest) = keyword(rest, "--")?;
            let (symbol, rest) = one_of(rest, [Symbol::Done, Symbol::Fail], word, "done or fail")?;
            let ((), rest) = keyword(rest, "-->")?;
            let (to, rest) = name(rest)?;
            Ok((Transition { from, symbol, to }, rest))
        })),
        _ => None,
    })?;
    match rest {
        [close] if close.text == "}" => Ok(()),
        [close, extra @ ..] if close.text == "}" => syntax("the end of the text", extra),
        _ => syntax(
            if transitions.is_empty() {
                "a declaration, a transition, or }"
            } else {
                "a transition or }"
            },
            rest,
        ),
    }?;

    let states: Vec<&str> = declarations.iter().map(|declared| declared.state).collect();
    first_repeat(&states).map_or(Ok(()), |state| {
        Err(Error::Redeclared {
            state: (*state).to_owned(),
        })
    })?;
    let kinds = declarations
        .iter()
        .map(|declared| {
            let state = declared.state.to_owned();
            let labels: Vec<String> = declared
                .annotations
                .iter()
                .flat_map(|annotation| match annotation {
                    Annotation::Flag(_, word) => vec![(*word).to_owned()],
                    Annotation::See(names) => {
                        names.iter().map(|name| format!("see {name}")).collect()
                    }
                })
                .collect();
            let has = |wanted: Flag| {
                declared.annotations.iter().any(
                    |annotation| matches!(annotation, Annotation::Flag(flag, _) if *flag == wanted),
                )
            };
            let see: Vec<&str> = declared
                .annotations
                .iter()
                .flat_map(|annotation| match annotation {
                    Annotation::See(names) => names.clone(),
                    Annotation::Flag(..) => Vec::new(),
                })
                .collect();
            match (
                first_repeat(&labels),
                has(Flag::Final),
                has(Flag::Initial),
                see.is_empty(),
                has(Flag::AutoAccept),
            ) {
                (Some(label), ..) => Err(Error::Repeated {
                    state,
                    annotation: label.clone(),
                }),
                (None, true, true, _, _) => Err(Error::FinalExcludes {
                    state,
                    annotation: "initial",
                }),
                (None, true, false, false, _) => Err(Error::FinalExcludes {
                    state,
                    annotation: "see",
                }),
                (None, true, false, true, auto) => {
                    Ok(Kind::Final(if auto { Accept::Auto } else { Accept::Hold }))
                }
                (None, false, _, _, true) => Err(Error::AutoAcceptNeedsFinal { state }),
                (None, false, initial, _, false) => Ok(Kind::Step { initial, see }),
            }
            .map(|kind| (declared.state, kind))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let steps: Vec<(&str, bool, &[&str])> = kinds
        .iter()
        .filter_map(|(state, kind)| match kind {
            Kind::Step { initial, see } => Some((*state, *initial, see.as_slice())),
            Kind::Final(_) => None,
        })
        .collect();
    let finals: Vec<(&str, Accept)> = kinds
        .iter()
        .filter_map(|(state, kind)| match kind {
            Kind::Final(accept) => Some((*state, *accept)),
            Kind::Step { .. } => None,
        })
        .collect();
    match (
        steps.first(),
        steps.iter().skip(1).find(|(_, initial, _)| *initial),
    ) {
        (_, Some((state, ..))) => Err(Error::InitialNotFirst {
            state: (*state).to_owned(),
        }),
        (Some((_, true, _)), None) => Ok(()),
        (Some((_, false, _)), None) | (None, None) => Err(Error::NoInitial),
    }?;
    let index: BTreeMap<&str, Target> = steps
        .iter()
        .enumerate()
        .map(|(i, (state, ..))| (*state, Target::Step(i)))
        .chain(
            finals
                .iter()
                .enumerate()
                .map(|(i, (state, _))| (*state, Target::Final(i))),
        )
        .collect();
    let target = |name: &str| {
        index.get(name).copied().ok_or_else(|| Error::Undeclared {
            name: name.to_owned(),
        })
    };
    let sees = steps
        .iter()
        .map(|(state, _, see)| {
            see.iter()
                .map(|name| match target(name)? {
                    Target::Step(i) => Ok(i),
                    Target::Final(_) => Err(Error::SeesFinal {
                        state: (*state).to_owned(),
                        target: (*name).to_owned(),
                    }),
                })
                .collect()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let edges = transitions
        .iter()
        .map(|row| match target(row.from)? {
            Target::Step(from) => Ok(((from, row.symbol), target(row.to)?)),
            Target::Final(_) => Err(Error::FromFinal {
                state: row.from.to_owned(),
            }),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let rows: Vec<(&str, Symbol)> = transitions
        .iter()
        .map(|row| (row.from, row.symbol))
        .collect();
    first_repeat(&rows).map_or(Ok(()), |(state, symbol)| {
        Err(Error::Twice {
            state: (*state).to_owned(),
            symbol: *symbol,
        })
    })?;
    let on = |from: usize, symbol: Symbol| {
        edges
            .iter()
            .find(|(key, _)| *key == (from, symbol))
            .map(|(_, to)| *to)
    };
    let mut built = sees.into_iter().enumerate().map(|(i, see)| Step {
        done: on(i, Symbol::Done),
        fail: on(i, Symbol::Fail),
        see,
        bind: (),
    });
    built.next().map_or(Err(Error::NoInitial), |initial| {
        Machine::new(
            initial,
            built.collect(),
            finals.into_iter().map(|(_, accept)| accept).collect(),
        )
        .map_err(Error::Invalid)
    })
}
