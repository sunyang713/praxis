use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawing {
    Tree,
    Layers,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub claim: String,
    pub before: String,
}

type Below<'a> = BTreeMap<&'a str, Vec<&'a str>>;

#[derive(Clone, Copy)]
enum Branch {
    Root,
    Middle,
    Last,
}

pub fn rows(order: &[String], edges: &BTreeSet<(String, String)>) -> Vec<Row> {
    let rank: BTreeMap<&str, usize> = order
        .iter()
        .enumerate()
        .map(|(index, claim)| (claim.as_str(), index))
        .collect();
    let below: Below<'_> = order
        .iter()
        .map(|upper| {
            let lowers: BTreeMap<usize, &str> = edges
                .range((upper.clone(), String::new())..)
                .take_while(|(from, _)| from == upper)
                .filter_map(|(_, lower)| {
                    rank.get(lower.as_str())
                        .map(|index| (*index, lower.as_str()))
                })
                .collect();
            (upper.as_str(), lowers.into_values().collect())
        })
        .collect();
    let lower: BTreeSet<&str> = below.values().flatten().copied().collect();
    order
        .iter()
        .map(String::as_str)
        .filter(|claim| !lower.contains(claim))
        .flat_map(|root| walk(root, "", Branch::Root, &below))
        .collect()
}

fn walk(claim: &str, lead: &str, branch: Branch, below: &Below<'_>) -> Vec<Row> {
    let (mark, carry) = match branch {
        Branch::Root => ("", ""),
        Branch::Middle => ("├─ ", "│  "),
        Branch::Last => ("└─ ", "   "),
    };
    let under = below.get(claim).map_or(&[][..], Vec::as_slice);
    let node = Row {
        claim: claim.to_owned(),
        before: format!("{lead}{mark}"),
    };
    let lead = format!("{lead}{carry}");
    std::iter::once(node)
        .chain(under.iter().enumerate().flat_map(|(index, child)| {
            let branch = if index + 1 == under.len() {
                Branch::Last
            } else {
                Branch::Middle
            };
            walk(child, &lead, branch, below)
        }))
        .collect()
}
