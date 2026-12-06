use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub claim: String,
    pub before: String,
}

type Below<'a> = BTreeMap<&'a str, Vec<&'a str>>;

const BOX: [char; 16] = [
    ' ', '─', '─', '─', '│', '╭', '╮', '┬', '│', '╰', '╯', '┴', '│', '├', '┤', '┼',
];

pub fn rows(
    order: &[String],
    edges: &BTreeSet<(String, String)>,
    wire: &dyn Fn(&str, &str) -> char,
) -> Vec<Row> {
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
                    let wires: Vec<char> =
                        under.iter().map(|child| wire(&row.claim, child)).collect();
                    under
                        .iter()
                        .zip(&wires)
                        .enumerate()
                        .map(|(index, (child, sign))| {
                            let (mark, carry) = if index + 1 == under.len() {
                                ('└', "   ")
                            } else {
                                ('├', "│  ")
                            };
                            (
                                Row {
                                    claim: (*child).to_owned(),
                                    before: match (wires.iter().all(|wire| *wire == '─'), sign) {
                                        (true, _) => format!("{lead}{mark}─ "),
                                        (false, '─') => format!("{lead}{mark}─   "),
                                        (false, sign) => format!("{lead}{mark}─ {sign} "),
                                    },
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

pub fn rails(order: &[String], edges: &BTreeSet<(String, String)>) -> Vec<Row> {
    let members: BTreeSet<&str> = order.iter().map(String::as_str).collect();
    let linked: BTreeSet<(&str, &str)> = edges
        .iter()
        .map(|(from, to)| (from.as_str(), to.as_str()))
        .filter(|(from, to)| from != to && members.contains(from) && members.contains(to))
        .collect();
    let reaching: BTreeSet<(&str, &str)> = linked.iter().map(|(from, to)| (*to, *from)).collect();
    let (sorted, _) = order.iter().fold(
        (Vec::new(), BTreeSet::new()),
        |(sorted, placed): (Vec<&str>, BTreeSet<&str>), _| {
            let open = order
                .iter()
                .map(String::as_str)
                .filter(|member| !placed.contains(member));
            let next = open
                .clone()
                .find(|member| {
                    reaching
                        .range((*member, "")..)
                        .take_while(|(to, _)| to == member)
                        .all(|(_, from)| placed.contains(from))
                })
                .or_else(|| open.clone().next());
            (
                sorted.into_iter().chain(next).collect(),
                placed.into_iter().chain(next).collect(),
            )
        },
    );
    let rank: BTreeMap<&str, usize> = sorted
        .iter()
        .enumerate()
        .map(|(at, member)| (*member, at))
        .collect();
    let (gutters, _) = sorted.iter().enumerate().fold(
        (Vec::new(), Vec::new()),
        |(gutters, lanes): (Vec<(&str, String)>, Vec<Option<&str>>), (here, member)| {
            let free = |at: &usize| !lanes.get(*at).is_some_and(Option::is_some);
            let incoming: Vec<usize> = lanes
                .iter()
                .enumerate()
                .filter(|(_, lane)| **lane == Some(*member))
                .map(|(at, _)| at)
                .collect();
            let column = incoming
                .first()
                .copied()
                .unwrap_or_else(|| (0..=lanes.len()).find(&free).unwrap_or(lanes.len()));
            let targets: Vec<&str> = linked
                .range((*member, "")..)
                .take_while(|(from, _)| from == member)
                .filter_map(|(_, to)| rank.get(to).map(|at| (*at, *to)))
                .filter(|(at, _)| *at > here)
                .collect::<BTreeMap<usize, &str>>()
                .into_values()
                .collect();
            let extra: Vec<usize> = targets.iter().skip(1).fold(Vec::new(), |taken, _| {
                let last = lanes.len() + taken.len() + 1;
                let at = (0..=last)
                    .find(|at| *at != column && free(at) && !taken.contains(at))
                    .unwrap_or(last);
                taken.into_iter().chain([at]).collect()
            });
            let width = extra
                .iter()
                .chain([&column])
                .map(|at| at + 1)
                .chain([lanes.len()])
                .max()
                .unwrap_or(0);
            let after: Vec<Option<&str>> = (0..width)
                .map(|at| {
                    match (
                        at == column,
                        extra.iter().position(|taken| *taken == at),
                        incoming.contains(&at),
                    ) {
                        (true, _, _) => targets.first().copied(),
                        (false, Some(nth), _) => targets.get(nth + 1).copied(),
                        (false, None, true) => None,
                        (false, None, false) => lanes.get(at).copied().flatten(),
                    }
                })
                .collect();
            let joined: Vec<usize> = incoming
                .iter()
                .chain(&extra)
                .copied()
                .chain([column])
                .collect();
            let low = joined.iter().min().copied().unwrap_or(column);
            let high = joined.iter().max().copied().unwrap_or(column);
            let gutter: String = (0..width)
                .flat_map(|at| {
                    let index: usize = [
                        (lanes.get(at).is_some_and(Option::is_some), 8),
                        (after.get(at).is_some_and(Option::is_some), 4),
                        (low < at && at <= high, 2),
                        (low <= at && at < high, 1),
                    ]
                    .into_iter()
                    .filter(|(held, _)| *held)
                    .map(|(_, bit)| bit)
                    .sum();
                    [
                        if at == column {
                            '•'
                        } else {
                            BOX.get(index).copied().unwrap_or(' ')
                        },
                        if low <= at && at < high { '─' } else { ' ' },
                    ]
                })
                .collect();
            let kept = after
                .iter()
                .rposition(Option::is_some)
                .map_or(0, |at| at + 1);
            (
                gutters.into_iter().chain([(*member, gutter)]).collect(),
                after.into_iter().take(kept).collect(),
            )
        },
    );
    let breadth = gutters
        .iter()
        .map(|(_, gutter)| gutter.trim_end().chars().count())
        .max()
        .unwrap_or(0);
    gutters
        .into_iter()
        .map(|(member, gutter)| Row {
            claim: member.to_owned(),
            before: format!("{:<breadth$} ", gutter.trim_end()),
        })
        .collect()
}
