use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub request: Vec<u8>,
    pub dependencies: BTreeMap<Name, Dependency>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub request: Vec<u8>,
    pub proof: Vec<u8>,
}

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

pub fn records<'a>(pairs: impl IntoIterator<Item = (String, &'a [u8])>) -> Vec<u8> {
    pairs
        .into_iter()
        .map(|(key, value)| [format!("{key} {}\n", value.len()).as_bytes(), value, b"\n"].concat())
        .collect::<Vec<_>>()
        .concat()
}
