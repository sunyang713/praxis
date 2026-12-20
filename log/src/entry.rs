use crate::cas::hash;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Claim {
    pub statement: Vec<u8>,
    pub premises: BTreeSet<String>,
    pub conclusion: Option<String>,
}

impl Claim {
    pub fn form(&self) -> Vec<u8> {
        if self.premises.is_empty() {
            self.statement.clone()
        } else {
            self.premises
                .iter()
                .map(|premise| format!("premise {premise}\n"))
                .chain(
                    self.conclusion
                        .iter()
                        .map(|conclusion| format!("conclusion {conclusion}\n")),
                )
                .collect::<String>()
                .into_bytes()
        }
    }

    pub fn id(&self) -> String {
        hash(&self.form())
    }
}

pub fn encoded(form: &[u8]) -> Option<(BTreeSet<String>, Option<String>)> {
    let records = std::str::from_utf8(form)
        .ok()?
        .strip_suffix('\n')?
        .split('\n')
        .map(|line| {
            line.split_once(' ').filter(|(_, id)| {
                id.len() == 64 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            })
        })
        .collect::<Option<Vec<(&str, &str)>>>()?;
    let (premises, conclusion) = match records.split_last()? {
        (("conclusion", id), premises) => (premises, Some((*id).to_owned())),
        _ => (records.as_slice(), None),
    };
    premises
        .iter()
        .map(|record| match record {
            ("premise", id) => Some(*id),
            _ => None,
        })
        .collect::<Option<Vec<&str>>>()
        .filter(|ids| !ids.is_empty() && ids.iter().zip(ids.iter().skip(1)).all(|(a, b)| a < b))
        .map(|ids| (ids.into_iter().map(str::to_owned).collect(), conclusion))
}

impl From<&[u8]> for Claim {
    fn from(form: &[u8]) -> Self {
        encoded(form).map_or_else(
            || Self {
                statement: form.to_vec(),
                ..Self::default()
            },
            |(premises, conclusion)| Self {
                statement: Vec::new(),
                premises,
                conclusion,
            },
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Exit {
    Proved,
    NotProved,
    Declined,
}

impl Exit {
    pub const ALL: [Self; 3] = [Self::Proved, Self::NotProved, Self::Declined];

    pub fn code(self) -> &'static str {
        match self {
            Self::Proved => "0",
            Self::NotProved => "1",
            Self::Declined => "77",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Claim {
        claim: String,
    },
    Sign {
        claim: String,
        machine: String,
        exit: Exit,
    },
}

impl Type {
    pub fn word(&self) -> &'static str {
        match self {
            Self::Claim { .. } => "claim",
            Self::Sign { .. } => "sign",
        }
    }
}

pub fn lines(predecessors: &BTreeSet<String>, r#type: &Type, key: &str) -> String {
    predecessors
        .iter()
        .map(|action| ("predecessor", action.clone()))
        .chain([("type", r#type.word().to_owned())])
        .chain(match r#type {
            Type::Claim { claim } => vec![("claim", claim.clone())],
            Type::Sign {
                claim,
                machine,
                exit,
            } => vec![
                ("claim", claim.clone()),
                ("machine", machine.clone()),
                ("exit", exit.code().to_owned()),
            ],
        })
        .chain([("key", key.to_owned())])
        .map(|(head, value)| format!("{head} {value}\n"))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub id: String,
    pub predecessors: BTreeSet<String>,
    pub r#type: Type,
    pub key: String,
    pub signature: String,
}

impl Action {
    pub fn new(
        predecessors: BTreeSet<String>,
        r#type: Type,
        key: String,
        signature: String,
    ) -> Self {
        Self {
            id: hash(Self::form(&predecessors, &r#type, &key, &signature).as_bytes()),
            predecessors,
            r#type,
            key,
            signature,
        }
    }

    pub fn form(
        predecessors: &BTreeSet<String>,
        r#type: &Type,
        key: &str,
        signature: &str,
    ) -> String {
        format!("{}signature {signature}\n", lines(predecessors, r#type, key))
    }
}

impl std::str::FromStr for Action {
    type Err = crate::Error;

    fn from_str(form: &str) -> crate::Result<Self> {
        form.lines()
            .map(|line| line.split_once(' '))
            .collect::<Option<Vec<(&str, &str)>>>()
            .and_then(|records| {
                let (predecessors, rest) = records.split_at(
                    records
                        .iter()
                        .take_while(|line| matches!(line, ("predecessor", _)))
                        .count(),
                );
                match rest {
                    [
                        ("type", word),
                        body @ ..,
                        ("key", key),
                        ("signature", signature),
                    ] => match (*word, body) {
                        ("claim", [("claim", claim)]) => Some(Type::Claim {
                            claim: (*claim).to_owned(),
                        }),
                        ("sign", [("claim", claim), ("machine", machine), ("exit", code)]) => {
                            Exit::ALL
                                .into_iter()
                                .find(|exit| exit.code() == *code)
                                .map(|exit| Type::Sign {
                                    claim: (*claim).to_owned(),
                                    machine: (*machine).to_owned(),
                                    exit,
                                })
                        }
                        _ => None,
                    }
                    .map(|r#type| {
                        Self::new(
                            predecessors
                                .iter()
                                .map(|(_, id)| (*id).to_owned())
                                .collect(),
                            r#type,
                            (*key).to_owned(),
                            (*signature).to_owned(),
                        )
                    }),
                    _ => None,
                }
            })
            .ok_or_else(|| crate::Error::Malformed(form.to_owned()))
    }
}
