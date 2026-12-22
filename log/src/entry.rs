use crate::cas::{hash, hex};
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

const BYTES: [(Exit, u8); 3] = [
    (Exit::Proved, 0x00),
    (Exit::NotProved, 0x01),
    (Exit::Declined, 0x4d),
];

pub fn unhex(digits: &str) -> Vec<u8> {
    digits
        .chars()
        .map(|digit| digit.to_digit(16).unwrap())
        .collect::<Vec<u32>>()
        .chunks(2)
        .map(|pair| u8::try_from(pair.iter().fold(0, |byte, digit| byte * 16 + digit)).unwrap())
        .collect()
}

pub fn stated(key: &str, claim: &str, exit: Exit, from: &BTreeSet<String>) -> Vec<u8> {
    [key, claim]
        .into_iter()
        .flat_map(unhex)
        .chain(
            BYTES
                .iter()
                .filter(|(of, _)| *of == exit)
                .map(|(_, byte)| *byte),
        )
        .chain(from.iter().flat_map(|id| unhex(id)))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub id: String,
    pub key: String,
    pub claim: String,
    pub exit: Exit,
    pub from: BTreeSet<String>,
    pub signature: Vec<u8>,
}

impl Action {
    pub fn new(
        key: String,
        claim: String,
        exit: Exit,
        from: BTreeSet<String>,
        signature: Vec<u8>,
    ) -> Self {
        Self {
            id: hash(&[stated(&key, &claim, exit, &from), signature.clone()].concat()),
            key,
            claim,
            exit,
            from,
            signature,
        }
    }

    pub fn form(&self) -> Vec<u8> {
        [
            stated(&self.key, &self.claim, self.exit, &self.from),
            self.signature.clone(),
        ]
        .concat()
    }
}

impl TryFrom<&[u8]> for Action {
    type Error = crate::Error;

    fn try_from(form: &[u8]) -> crate::Result<Self> {
        let part = |from: usize, count: usize| -> Vec<u8> {
            form.iter().skip(from).take(count).copied().collect()
        };
        let listed = form.len().saturating_sub(7921);
        let exits: Vec<Exit> = BYTES
            .iter()
            .filter(|(_, byte)| part(64, 1).contains(byte))
            .map(|(exit, _)| *exit)
            .collect();
        let read: Vec<Self> = exits
            .into_iter()
            .map(|exit| {
                Self::new(
                    hex(&part(0, 32)),
                    hex(&part(32, 32)),
                    exit,
                    part(65, listed).chunks(32).map(hex).collect(),
                    part(65 + listed, 7856),
                )
            })
            .filter(|action| action.form() == form)
            .collect();
        match read.as_slice() {
            [action] => Ok(action.clone()),
            _ => Err(crate::Error::Malformed(format!(
                "an action of {} bytes",
                form.len()
            ))),
        }
    }
}
