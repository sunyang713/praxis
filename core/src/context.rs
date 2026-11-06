//! The context a delegate reads on stdin (PD12), in PD14's text form: a flat
//! list of records, each a header line `<key…> <byte length>`, then exactly
//! that many bytes, then `\n`. It is the layout of `git cat-file --batch`. A
//! length, not a delimiter, ends each value, so the form is total over any
//! material, and the first header is where a prompt's text ends.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// A word in a header: a claim id or a state name. Non-empty, with no
/// whitespace or control character, so a header splits on its spaces.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Name(String);

#[derive(Debug, PartialEq, Eq)]
pub struct NotAName(pub String);

impl fmt::Display for NotAName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "not a header word (empty, or holds whitespace or a control character): {:?}",
            self.0
        )
    }
}

impl std::error::Error for NotAName {}

impl FromStr for Name {
    type Err = NotAName;

    fn from_str(text: &str) -> Result<Self, NotAName> {
        (!text.is_empty() && !text.chars().any(|c| c.is_whitespace() || c.is_control()))
            .then(|| Self(text.to_owned()))
            .ok_or_else(|| NotAName(text.to_owned()))
    }
}

/// A step's index as its name in `from`: a machine's states are indices, and
/// their labels belong to the notation (automata-spec `:122`). Decimal digits
/// are always one header word.
impl From<usize> for Name {
    fn from(index: usize) -> Self {
        Self(index.to_string())
    }
}

/// What complete-spec `:177-190` hands a delegate, less the claim id: a
/// delegate has no Praxis access (`:159`), so the id would be inert.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub request: Vec<u8>,
    /// By claim id.
    pub dependencies: BTreeMap<Name, Dependency>,
    /// By state name: the outputs of the states this one declares it sees.
    pub from: BTreeMap<Name, Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub request: Vec<u8>,
    pub material: Vec<u8>,
}

/// The request, then each dependency's request and material in id order,
/// then each visible output in state order. The maps fix the order, so one
/// context has one encoding, and one hash.
pub fn encode(context: &Context) -> Vec<u8> {
    std::iter::once((String::from("request"), &context.request))
        .chain(context.dependencies.iter().flat_map(|(id, dependency)| {
            [
                (format!("dependency {} request", id.0), &dependency.request),
                (
                    format!("dependency {} material", id.0),
                    &dependency.material,
                ),
            ]
        }))
        .chain(
            context
                .from
                .iter()
                .map(|(state, output)| (format!("from {}", state.0), output)),
        )
        .map(|(key, value)| {
            [
                format!("{key} {}\n", value.len()).as_bytes(),
                value.as_slice(),
                b"\n",
            ]
            .concat()
        })
        .collect::<Vec<_>>()
        .concat()
}
