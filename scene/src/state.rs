use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    #[default]
    Log,
    Derivation,
}

impl Order {
    pub fn word(self) -> &'static str {
        match self {
            Self::Log => "log",
            Self::Derivation => "derivation",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub(crate) word: &'static str,
    pub(crate) size: u32,
    pub(crate) line: u32,
    pub(crate) measure: u32,
}

const SMALL: Step = Step {
    word: "small",
    size: 12,
    line: 18,
    measure: 46,
};

const MEDIUM: Step = Step {
    word: "medium",
    size: 14,
    line: 20,
    measure: 40,
};

const LARGE: Step = Step {
    word: "large",
    size: 16,
    line: 24,
    measure: 37,
};

const LARGEST: Step = Step {
    word: "largest",
    size: 18,
    line: 26,
    measure: 34,
};

pub(crate) const STEPS: [Step; 4] = [SMALL, MEDIUM, LARGE, LARGEST];

impl Default for Step {
    fn default() -> Self {
        MEDIUM
    }
}

impl Step {
    pub(crate) fn named(word: &str) -> Self {
        match word {
            "small" => SMALL,
            "large" => LARGE,
            "largest" => LARGEST,
            _ => MEDIUM,
        }
    }

    pub fn ratio(self) -> f64 {
        f64::from(self.size) / f64::from(MEDIUM.size)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Render {
    pub page: String,
    pub parts: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub store: String,
    pub view: String,
    pub at: Option<usize>,
    pub order: Order,
    pub add: BTreeSet<String>,
    pub drop: BTreeSet<String>,
    pub aside: BTreeSet<String>,
    pub restore: BTreeSet<String>,
    pub goal: BTreeSet<String>,
    pub ungoal: BTreeSet<String>,
    pub focus: String,
    pub q: String,
    pub hood: bool,
    pub text: Step,
    pub legend: String,
    pub render: Render,
}

pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'.'
            | b'_'
            | b'~'
            | b':'
            | b','
            | b'*'
            | b'('
            | b')' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

pub fn decode(text: &str) -> String {
    let bytes: Vec<u8> = text
        .replace('+', " ")
        .split('%')
        .enumerate()
        .flat_map(|(index, piece)| {
            match (
                index,
                piece.get(..2).and_then(|hex| u8::from_str_radix(hex, 16).ok()),
            ) {
                (0, _) => piece.as_bytes().to_vec(),
                (_, Some(byte)) => {
                    [&[byte], piece.as_bytes().get(2..).unwrap_or_default()].concat()
                }
                (_, None) => [b"%", piece.as_bytes()].concat(),
            }
        })
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn listed(value: &str) -> BTreeSet<String> {
    value
        .split(',')
        .filter(|member| !member.is_empty())
        .map(str::to_owned)
        .collect()
}

impl State {
    pub fn parse(query: &str) -> Self {
        let pairs: Vec<(String, String)> = query
            .trim_start_matches('?')
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(name, value)| (decode(name), decode(value)))
            .collect();
        let value = |name: &str| {
            pairs
                .iter()
                .find(|(named, _)| named == name)
                .map_or("", |(_, value)| value.as_str())
        };
        Self {
            store: value("store").to_owned(),
            view: value("view").to_owned(),
            at: value("at").parse().ok(),
            order: match value("order") {
                "derivation" => Order::Derivation,
                _ => Order::Log,
            },
            add: listed(value("add")),
            drop: listed(value("drop")),
            aside: listed(value("aside")),
            restore: listed(value("restore")),
            goal: listed(value("goal")),
            ungoal: listed(value("ungoal")),
            focus: value("focus").to_owned(),
            q: value("q").to_owned(),
            hood: value("hood") == "1",
            text: Step::named(value("text")),
            legend: match value("legend") {
                "0" => "0",
                _ => "",
            }
            .to_owned(),
            render: Render::default(),
        }
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = |set: &BTreeSet<String>| set.iter().cloned().collect::<Vec<_>>().join(",");
        let pairs = [
            ("store", self.store.clone()),
            ("view", self.view.clone()),
            ("at", self.at.map_or_else(String::new, |at| at.to_string())),
            (
                "order",
                match self.order {
                    Order::Log => String::new(),
                    Order::Derivation => "derivation".to_owned(),
                },
            ),
            ("add", joined(&self.add)),
            ("drop", joined(&self.drop)),
            ("aside", joined(&self.aside)),
            ("restore", joined(&self.restore)),
            ("goal", joined(&self.goal)),
            ("ungoal", joined(&self.ungoal)),
            ("focus", self.focus.clone()),
            ("q", self.q.clone()),
            ("hood", if self.hood { "1" } else { "" }.to_owned()),
            (
                "text",
                match self.text.word {
                    "medium" => String::new(),
                    _ => self.text.word.to_owned(),
                },
            ),
            ("legend", self.legend.clone()),
        ];
        f.write_str(
            &pairs
                .iter()
                .filter(|(_, value)| !value.is_empty())
                .map(|(name, value)| format!("{name}={}", encode(value)))
                .collect::<Vec<_>>()
                .join("&"),
        )
    }
}
