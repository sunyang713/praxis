//! The context a machine reads on stdin (PD12), in PD14's text form: a flat
//! list of records, each a header line `<key…> <byte length>`, then exactly
//! that many bytes, then `\n`. It is the layout of `git cat-file --batch`. A
//! length, not a delimiter, ends each value, so the form is total over any
//! proof.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// A word in a context's header: a claim id. Non-empty, with no whitespace or control
/// character, so a header splits on its spaces.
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

/// What complete-spec `:177-190` hands a delegate, less the claim id and the
/// outputs of earlier steps: a machine has no Praxis access (`:159`), so the
/// id would be inert, and it is one step (PD40).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub request: Vec<u8>,
    /// By claim id.
    pub dependencies: BTreeMap<Name, Dependency>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub request: Vec<u8>,
    pub proof: Vec<u8>,
}

/// The request, then each dependency's request and proof in id order. The
/// map fixes the order, so one context has one encoding, and one hash.
pub fn encode(context: &Context) -> Vec<u8> {
    records(
        std::iter::once((String::from("request"), context.request.as_slice())).chain(
            context.dependencies.iter().flat_map(|(id, dependency)| {
                [
                    (
                        format!("dependency {} request", id.0),
                        dependency.request.as_slice(),
                    ),
                    (
                        format!("dependency {} proof", id.0),
                        dependency.proof.as_slice(),
                    ),
                ]
            }),
        ),
    )
}

/// PD14's form of any keyed values, in the order given: the context's, and
/// an interface's name as the machine a person's proof records (PD44).
pub fn records<'a>(pairs: impl IntoIterator<Item = (String, &'a [u8])>) -> Vec<u8> {
    pairs
        .into_iter()
        .map(|(key, value)| [format!("{key} {}\n", value.len()).as_bytes(), value, b"\n"].concat())
        .collect::<Vec<_>>()
        .concat()
}
