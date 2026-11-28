use crate::store::cas::hash;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub statement: Vec<u8>,
    pub premises: BTreeSet<String>,
    pub conclusion: Option<String>,
}

impl Parts {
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

impl TryFrom<&[u8]> for Parts {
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
                        .filter(|(key, _)| *key == "premise")
                        .map(|(_, premise)| (*premise).to_owned())
                        .collect(),
                    conclusion: records
                        .iter()
                        .find(|(key, _)| *key == "conclusion")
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
pub enum Exit {
    Accept,
    Reject,
}

impl Exit {
    pub fn code(self) -> i32 {
        match self {
            Self::Accept => 0,
            Self::Reject => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Claim {
        claim: String,
    },
    Revise {
        revision: String,
        supersedes: BTreeSet<String>,
    },
    Execute {
        claim: String,
        exit: Exit,
    },
    Assign {
        claim: String,
        machine: String,
    },
    Unassign {
        assigns: BTreeSet<String>,
    },
}

impl Act {
    pub fn word(&self) -> &'static str {
        match self {
            Self::Claim { .. } => "claim",
            Self::Revise { .. } => "revise",
            Self::Execute { .. } => "execute",
            Self::Assign { .. } => "assign",
            Self::Unassign { .. } => "unassign",
        }
    }
}

pub(crate) fn lines(after: &BTreeSet<String>, act: &Act, by: &str) -> String {
    after
        .iter()
        .map(|action| ("after", action.clone()))
        .chain([("type", act.word().to_owned())])
        .chain(match act {
            Act::Claim { claim } => vec![("claim", claim.clone())],
            Act::Revise {
                revision,
                supersedes,
            } => std::iter::once(("revision", revision.clone()))
                .chain(
                    supersedes
                        .iter()
                        .map(|superseded| ("supersedes", superseded.clone())),
                )
                .collect(),
            Act::Execute { claim, exit } => {
                vec![("claim", claim.clone()), ("exit", exit.code().to_string())]
            }
            Act::Assign { claim, machine } => {
                vec![("claim", claim.clone()), ("machine", machine.clone())]
            }
            Act::Unassign { assigns } => assigns
                .iter()
                .map(|assign| ("assign", assign.clone()))
                .collect(),
        })
        .chain([("by", by.to_owned())])
        .map(|(key, value)| format!("{key} {value}\n"))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub id: String,
    pub after: BTreeSet<String>,
    pub act: Act,
    pub by: String,
    pub answer: String,
}

impl Action {
    pub(crate) fn new(after: BTreeSet<String>, act: Act, by: String, answer: String) -> Self {
        Self {
            id: named("action", Self::form(&after, &act, &by, &answer).as_bytes()),
            after,
            act,
            by,
            answer,
        }
    }

    pub(crate) fn form(after: &BTreeSet<String>, act: &Act, by: &str, answer: &str) -> String {
        format!("{}answer {answer}\n", lines(after, act, by))
    }
}

impl std::str::FromStr for Action {
    type Err = crate::Error;

    fn from_str(form: &str) -> crate::Result<Self> {
        let all = |records: &[(&str, &str)], key: &str| -> Option<BTreeSet<String>> {
            records
                .iter()
                .all(|(found, _)| *found == key)
                .then(|| records.iter().map(|(_, id)| (*id).to_owned()).collect())
        };
        form.lines()
            .map(|line| line.split_once(' '))
            .collect::<Option<Vec<(&str, &str)>>>()
            .and_then(|records| {
                let named = records
                    .iter()
                    .take_while(|(key, _)| *key == "after")
                    .count();
                match records.get(named..)? {
                    [("type", word), body @ .., ("by", by), ("answer", answer)] => {
                        match (*word, body) {
                            ("claim", [("claim", claim)]) => Some(Act::Claim {
                                claim: (*claim).to_owned(),
                            }),
                            ("revise", [("revision", revision), superseded @ ..]) => {
                                all(superseded, "supersedes").map(|supersedes| Act::Revise {
                                    revision: (*revision).to_owned(),
                                    supersedes,
                                })
                            }
                            ("execute", [("claim", claim), ("exit", code)]) => {
                                [Exit::Accept, Exit::Reject]
                                    .into_iter()
                                    .find(|exit| exit.code().to_string() == *code)
                                    .map(|exit| Act::Execute {
                                        claim: (*claim).to_owned(),
                                        exit,
                                    })
                            }
                            ("assign", [("claim", claim), ("machine", machine)]) => {
                                Some(Act::Assign {
                                    claim: (*claim).to_owned(),
                                    machine: (*machine).to_owned(),
                                })
                            }
                            ("unassign", assigns) => {
                                all(assigns, "assign").map(|assigns| Act::Unassign { assigns })
                            }
                            _ => None,
                        }
                        .and_then(|act| {
                            all(records.get(..named)?, "after").map(|after| {
                                Self::new(after, act, (*by).to_owned(), (*answer).to_owned())
                            })
                        })
                    }
                    _ => None,
                }
            })
            .ok_or_else(|| crate::Error::Malformed(form.to_owned()))
    }
}
