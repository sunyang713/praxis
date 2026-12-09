use crate::store::cas::hash;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Claim {
    pub statement: Vec<u8>,
    pub premises: BTreeSet<String>,
    pub conclusion: Option<String>,
}

impl Claim {
    pub(crate) fn form(&self) -> Vec<u8> {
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

pub(crate) fn lined(form: &[u8]) -> Option<Vec<(&str, &str)>> {
    std::str::from_utf8(form)
        .ok()?
        .strip_suffix('\n')?
        .split('\n')
        .map(|line| {
            line.split_once(' ')
                .filter(|(head, _)| matches!(*head, "premise" | "conclusion"))
        })
        .collect()
}

impl From<&[u8]> for Claim {
    fn from(form: &[u8]) -> Self {
        lined(form).map_or_else(
            || Self {
                statement: form.to_vec(),
                ..Self::default()
            },
            |records| Self {
                statement: Vec::new(),
                premises: records
                    .iter()
                    .filter(|line| matches!(line, ("premise", _)))
                    .map(|(_, premise)| (*premise).to_owned())
                    .collect(),
                conclusion: records
                    .iter()
                    .find(|line| matches!(line, ("conclusion", _)))
                    .map(|(_, conclusion)| (*conclusion).to_owned()),
            },
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Accept,
    Reject,
}

impl Verdict {
    pub fn word(self) -> &'static str {
        match self {
            Self::Accept => "accept",
            Self::Reject => "reject",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Claim(String),
    Machine(String),
}

impl Line {
    fn head(&self) -> &'static str {
        match self {
            Self::Claim(_) => "claim",
            Self::Machine(_) => "machine",
        }
    }

    pub fn named(&self) -> &String {
        match self {
            Self::Claim(named) | Self::Machine(named) => named,
        }
    }

    pub fn claim(&self) -> Option<&String> {
        match self {
            Self::Claim(claim) => Some(claim),
            Self::Machine(_) => None,
        }
    }

    pub fn machine(&self) -> Option<&String> {
        match self {
            Self::Machine(machine) => Some(machine),
            Self::Claim(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Claim {
        claim: String,
    },
    Revise {
        revision: Line,
        revises: BTreeSet<String>,
    },
    Assign {
        claim: String,
        machine: String,
    },
    Withdraw {
        assigns: BTreeSet<String>,
    },
    Sign {
        claim: String,
        machine: String,
        verdict: Verdict,
    },
}

impl Type {
    pub fn word(&self) -> &'static str {
        match self {
            Self::Claim { .. } => "claim",
            Self::Revise { .. } => "revise",
            Self::Assign { .. } => "assign",
            Self::Withdraw { .. } => "withdraw",
            Self::Sign { .. } => "sign",
        }
    }
}

pub(crate) fn lines(after: &BTreeSet<String>, r#type: &Type, key: &str) -> String {
    after
        .iter()
        .map(|action| ("after", action.clone()))
        .chain([("type", r#type.word().to_owned())])
        .chain(match r#type {
            Type::Claim { claim } => vec![("claim", claim.clone())],
            Type::Revise { revision, revises } => {
                std::iter::once((revision.head(), revision.named().clone()))
                    .chain(revises.iter().map(|revised| ("revises", revised.clone())))
                    .collect()
            }
            Type::Assign { claim, machine } => {
                vec![("claim", claim.clone()), ("machine", machine.clone())]
            }
            Type::Withdraw { assigns } => assigns
                .iter()
                .map(|assign| ("assign", assign.clone()))
                .collect(),
            Type::Sign {
                claim,
                machine,
                verdict,
            } => vec![
                ("claim", claim.clone()),
                ("machine", machine.clone()),
                ("verdict", verdict.word().to_owned()),
            ],
        })
        .chain([("key", key.to_owned())])
        .map(|(head, value)| format!("{head} {value}\n"))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub id: String,
    pub after: BTreeSet<String>,
    pub r#type: Type,
    pub key: String,
    pub signature: String,
}

impl Action {
    pub(crate) fn new(
        after: BTreeSet<String>,
        r#type: Type,
        key: String,
        signature: String,
    ) -> Self {
        Self {
            id: hash(Self::form(&after, &r#type, &key, &signature).as_bytes()),
            after,
            r#type,
            key,
            signature,
        }
    }

    pub(crate) fn form(
        after: &BTreeSet<String>,
        r#type: &Type,
        key: &str,
        signature: &str,
    ) -> String {
        format!("{}signature {signature}\n", lines(after, r#type, key))
    }
}

impl std::str::FromStr for Action {
    type Err = crate::Error;

    fn from_str(form: &str) -> crate::Result<Self> {
        let all = |records: &[(&str, &str)], head: &str| -> Option<BTreeSet<String>> {
            records
                .iter()
                .all(|(found, _)| *found == head)
                .then(|| records.iter().map(|(_, id)| (*id).to_owned()).collect())
        };
        form.lines()
            .map(|line| line.split_once(' '))
            .collect::<Option<Vec<(&str, &str)>>>()
            .and_then(|records| {
                let named = records
                    .iter()
                    .take_while(|line| matches!(line, ("after", _)))
                    .count();
                match records.get(named..)? {
                    [
                        ("type", word),
                        body @ ..,
                        ("key", key),
                        ("signature", signature),
                    ] => match (*word, body) {
                        ("claim", [("claim", claim)]) => Some(Type::Claim {
                            claim: (*claim).to_owned(),
                        }),
                        ("revise", [(head, named), revised @ ..]) => [
                            Line::Claim((*named).to_owned()),
                            Line::Machine((*named).to_owned()),
                        ]
                        .into_iter()
                        .find(|revision| revision.head() == *head)
                        .zip(all(revised, "revises"))
                        .map(|(revision, revises)| Type::Revise { revision, revises }),
                        ("sign", [("claim", claim), ("machine", machine), ("verdict", said)]) => {
                            [Verdict::Accept, Verdict::Reject]
                                .into_iter()
                                .find(|verdict| verdict.word() == *said)
                                .map(|verdict| Type::Sign {
                                    claim: (*claim).to_owned(),
                                    machine: (*machine).to_owned(),
                                    verdict,
                                })
                        }
                        ("assign", [("claim", claim), ("machine", machine)]) => {
                            Some(Type::Assign {
                                claim: (*claim).to_owned(),
                                machine: (*machine).to_owned(),
                            })
                        }
                        ("withdraw", assigns) => {
                            all(assigns, "assign").map(|assigns| Type::Withdraw { assigns })
                        }
                        _ => None,
                    }
                    .and_then(|r#type| {
                        all(records.get(..named)?, "after").map(|after| {
                            Self::new(after, r#type, (*key).to_owned(), (*signature).to_owned())
                        })
                    }),
                    _ => None,
                }
            })
            .ok_or_else(|| crate::Error::Malformed(form.to_owned()))
    }
}
