use crate::store::cas::hash;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub statement: Vec<u8>,
    pub premises: BTreeSet<String>,
    pub conclusion: Option<String>,
}

impl Parts {
    pub fn id(&self) -> String {
        named(
            "claim",
            &[
                lines(
                    self.premises
                        .iter()
                        .map(|premise| ("premise", premise.as_str()))
                        .chain(
                            self.conclusion
                                .iter()
                                .map(|conclusion| ("conclusion", conclusion.as_str())),
                        ),
                )
                .as_bytes(),
                b"\n",
                self.statement.as_slice(),
            ]
            .concat(),
        )
    }
}

fn named(kind: &str, content: &[u8]) -> String {
    hash(&[format!("{kind} {}\0", content.len()).as_bytes(), content].concat())
}

fn lines<'a>(records: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    records
        .into_iter()
        .map(|(key, value)| format!("{key} {value}\n"))
        .collect()
}

pub fn environment(machines: &BTreeSet<String>) -> String {
    named(
        "environment",
        lines(machines.iter().map(|machine| ("machine", machine.as_str()))).as_bytes(),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Execution {
    pub id: String,
    pub machine: String,
    pub claim: String,
    pub code: i32,
    pub answer: String,
    pub time: String,
    pub context: String,
    pub trace: String,
}

pub(crate) fn execution(machine: &str, claim: &str, code: i32, answer: &str, time: &str) -> String {
    named(
        "execution",
        lines([
            ("machine", machine),
            ("claim", claim),
            ("exit", code.to_string().as_str()),
            ("answer", answer),
            ("time", time),
        ])
        .as_bytes(),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Claim {
        claim: String,
    },
    Revise {
        revision: String,
        of: String,
    },
    Execute {
        execution: String,
        context: String,
        trace: String,
    },
    Assign {
        claim: String,
        machine: String,
    },
    Unassign {
        assigns: BTreeSet<String>,
    },
    Declare {
        environment: String,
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
            Self::Declare { .. } => "declare",
        }
    }

    pub(crate) fn records(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Claim { claim } => vec![("claim", claim.clone())],
            Self::Revise { revision, of } => {
                vec![("revision", revision.clone()), ("of", of.clone())]
            }
            Self::Execute {
                execution,
                context,
                trace,
            } => vec![
                ("execution", execution.clone()),
                ("context", context.clone()),
                ("trace", trace.clone()),
            ],
            Self::Assign { claim, machine } => {
                vec![("claim", claim.clone()), ("machine", machine.clone())]
            }
            Self::Unassign { assigns } => assigns
                .iter()
                .map(|assign| ("assign", assign.clone()))
                .collect(),
            Self::Declare { environment } => vec![("environment", environment.clone())],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub parents: BTreeSet<String>,
    pub act: Act,
}

impl Event {
    pub(crate) fn new(parents: BTreeSet<String>, act: Act) -> Self {
        let records: Vec<(&str, String)> = parents
            .iter()
            .map(|parent| ("parent", parent.clone()))
            .chain([("act", act.word().to_owned())])
            .chain(act.records())
            .collect();
        Self {
            id: named(
                "event",
                lines(records.iter().map(|(key, value)| (*key, value.as_str()))).as_bytes(),
            ),
            parents,
            act,
        }
    }
}
