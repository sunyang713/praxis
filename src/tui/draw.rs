use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub claim: String,
    pub before: String,
}

type Below<'a> = BTreeMap<&'a str, Vec<&'a str>>;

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
    let under = |root: &String| -> Vec<Row> {
        std::iter::successors(
            Some(vec![(
                Row {
                    claim: root.clone(),
                    before: String::new(),
                },
                String::new(),
                vec![root.as_str()],
            )]),
            |pending| {
                pending.split_first().map(|((row, lead, above), rest)| {
                    let under: Vec<&str> = below
                        .get(row.claim.as_str())
                        .map_or(&[][..], Vec::as_slice)
                        .iter()
                        .copied()
                        .filter(|child| !above.contains(child))
                        .collect();
                    under
                        .iter()
                        .enumerate()
                        .map(|(index, child)| {
                            let (mark, carry) = if index + 1 == under.len() {
                                ("└─ ", "   ")
                            } else {
                                ("├─ ", "│  ")
                            };
                            (
                                Row {
                                    claim: (*child).to_owned(),
                                    before: format!("{lead}{mark}"),
                                },
                                format!("{lead}{carry}"),
                                above.iter().copied().chain([*child]).collect(),
                            )
                        })
                        .chain(rest.iter().cloned())
                        .collect()
                })
            },
        )
        .filter_map(|pending| pending.first().map(|(row, _, _)| row.clone()))
        .collect()
    };
    order.iter().fold(
        order
            .iter()
            .filter(|claim| !lower.contains(claim.as_str()))
            .flat_map(&under)
            .collect::<Vec<Row>>(),
        |rows, member| {
            if rows.iter().any(|row| row.claim == *member) {
                rows
            } else {
                rows.into_iter().chain(under(member)).collect()
            }
        },
    )
}
