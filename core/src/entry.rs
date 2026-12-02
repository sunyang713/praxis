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
        [
            self.premises
                .iter()
                .map(|premise| format!("premise {premise}\n"))
                .chain(
                    self.conclusion
                        .iter()
                        .map(|conclusion| format!("conclusion {conclusion}\n")),
                )
                .collect::<String>()
                .as_bytes(),
            b"\n",
            self.statement.as_slice(),
        ]
        .concat()
    }

    pub fn id(&self) -> String {
        named("claim", &self.form())
    }
}

impl TryFrom<&[u8]> for Claim {
    type Error = crate::Error;

    fn try_from(form: &[u8]) -> crate::Result<Self> {
        let blank = if form.first() == Some(&b'\n') {
            Some(0)
        } else {
            form.windows(2)
                .position(|pair| pair == b"\n\n")
                .map(|at| at + 1)
        };
        blank
            .and_then(|blank| {
                let lines = std::str::from_utf8(form.get(..blank)?).ok()?;
                let records: Vec<(&str, &str)> = lines
                    .lines()
                    .map(|line| line.split_once(' '))
                    .collect::<Option<_>>()?;
                Some(Self {
                    statement: form.get(blank + 1..)?.to_vec(),
                    premises: records
                        .iter()
                        .filter(|line| matches!(line, ("premise", _)))
                        .map(|(_, premise)| (*premise).to_owned())
                        .collect(),
                    conclusion: records
                        .iter()
                        .find(|line| matches!(line, ("conclusion", _)))
                        .map(|(_, conclusion)| (*conclusion).to_owned()),
                })
            })
            .ok_or_else(|| crate::Error::Malformed(String::from_utf8_lossy(form).into_owned()))
    }
}

fn named(kind: &str, content: &[u8]) -> String {
    hash(&[format!("{kind} {}\0", content.len()).as_bytes(), content].concat())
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
pub enum Type {
    Claim {
        claim: String,
    },
    Revise {
        revision: String,
        supersedes: BTreeSet<String>,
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
            Type::Revise {
                revision,
                supersedes,
            } => std::iter::once(("revision", revision.clone()))
                .chain(
                    supersedes
                        .iter()
                        .map(|superseded| ("supersedes", superseded.clone())),
                )
                .collect(),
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
        .map(|(kind, value)| format!("{kind} {value}\n"))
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
            id: named(
                "action",
                Self::form(&after, &r#type, &key, &signature).as_bytes(),
            ),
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
        let all = |records: &[(&str, &str)], kind: &str| -> Option<BTreeSet<String>> {
            records
                .iter()
                .all(|(found, _)| *found == kind)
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
                        ("revise", [("revision", revision), superseded @ ..]) => {
                            all(superseded, "supersedes").map(|supersedes| Type::Revise {
                                revision: (*revision).to_owned(),
                                supersedes,
                            })
                        }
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
