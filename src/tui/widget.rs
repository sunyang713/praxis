use super::{
    CLAIMS, Drawn, FIELDS, KEYS, Mode, Pane, Purpose, RENDERINGS, Shift, State, Time, active,
    directed, screen, shapes, side,
};
use praxis_core::{Action, Relation, Set, Term, Type, View, query};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Widget, Wrap};
use std::collections::BTreeSet;

const TRUTH: [(&str, Color); 4] = [
    ("revised", Color::Reset),
    ("contradiction", Color::Red),
    ("contested", Color::Yellow),
    ("accepted", Color::Green),
];
const INK: Style = Style::new().fg(Color::Reset);
const LINE: Style = Style::new().fg(Color::DarkGray);
const CHOSEN: Style = Style::new().add_modifier(Modifier::BOLD);
const CURSOR: Style = Style::new().add_modifier(Modifier::REVERSED);
const AWAY: Style = Style::new().bg(Color::DarkGray);
const FAILED: Style = Style::new().fg(Color::Red);
const WORK: [&str; 3] = ["leased", "ready", "unsigned"];

fn ended(exit: praxis_core::Exit) -> &'static str {
    match exit {
        praxis_core::Exit::Proved => "proved",
        praxis_core::Exit::NotProved => "not proved",
    }
}

fn outcome(exit: praxis_core::Exit) -> Style {
    match exit {
        praxis_core::Exit::Proved => Style::new().fg(Color::Green),
        praxis_core::Exit::NotProved => FAILED,
    }
}

fn words(state: &State, member: &str) -> (&'static str, Color, &'static str) {
    let view = &state.read.view;
    let among = |set: &str| {
        view.sets
            .get(set)
            .is_some_and(|members| members.contains(member))
    };
    if view.claims.contains_key(member) {
        let (truth, color) = TRUTH
            .iter()
            .find(|(set, _)| among(set))
            .copied()
            .unwrap_or(("", Color::Reset));
        (
            truth,
            color,
            WORK.iter().find(|set| among(set)).copied().unwrap_or(""),
        )
    } else {
        (
            if view.machines.contains(member) {
                "trusted"
            } else {
                ""
            },
            Color::Reset,
            match (
                state.read.person.as_deref() == Some(member),
                state.read.wide.bytes.contains_key(member),
            ) {
                (true, _) => "yours",
                (false, true) => "bytes",
                (false, false) => "no bytes",
            },
        )
    }
}

fn widths<'a>(state: &State, members: impl Iterator<Item = &'a str>) -> (usize, usize) {
    members
        .map(|member| words(state, member))
        .fold((0, 0), |(first, second), (truth, _, work)| {
            (first.max(truth.len()), second.max(work.len()))
        })
}

fn labelled<'a>(state: &State, members: impl Iterator<Item = &'a str>) -> usize {
    members
        .map(|member| crate::label(&state.read.view, member).chars().count())
        .max()
        .unwrap_or(0)
}

fn span(spans: &[Span<'static>]) -> usize {
    spans.iter().map(|span| span.content.chars().count()).sum()
}

fn fitted(spans: Vec<Span<'static>>, width: usize) -> Vec<Span<'static>> {
    let (kept, left) = spans.into_iter().fold(
        (Vec::new(), width),
        |(kept, left): (Vec<Span<'static>>, usize), span| {
            let text: String = span.content.chars().take(left).collect();
            let used = text.chars().count();
            (
                kept.into_iter()
                    .chain([Span::styled(text, span.style)])
                    .collect(),
                left - used,
            )
        },
    );
    kept.into_iter()
        .chain([Span::raw(" ".repeat(left))])
        .collect()
}

fn cut(spans: Vec<Span<'static>>, width: usize) -> Vec<Span<'static>> {
    if span(&spans) > width {
        fitted(spans, width.saturating_sub(1))
            .into_iter()
            .chain([Span::styled("…", INK)])
            .collect()
    } else {
        spans
    }
}

fn shelved<T>(blocks: Vec<Vec<T>>, height: usize) -> Vec<Vec<T>> {
    blocks
        .into_iter()
        .fold(Vec::new(), |columns: Vec<Vec<T>>, block| {
            let fits = columns
                .last()
                .is_some_and(|last| last.len() + block.len() <= height);
            let count = columns.len();
            let (full, open): (Vec<_>, Vec<_>) = columns
                .into_iter()
                .enumerate()
                .partition(|(at, _)| !fits || at + 1 < count);
            full.into_iter()
                .map(|(_, column)| column)
                .chain([open
                    .into_iter()
                    .flat_map(|(_, column)| column)
                    .chain(block)
                    .collect()])
                .collect()
        })
}

fn wrapped(spans: &[Span<'static>], width: usize) -> Vec<Vec<Span<'static>>> {
    let room = width.max(1);
    let cells: Vec<(char, Style)> = spans
        .iter()
        .flat_map(|span| {
            span.content
                .chars()
                .map(|c| (c, span.style))
                .collect::<Vec<_>>()
        })
        .collect();
    let lines = cells
        .split(|(c, _)| c.is_whitespace())
        .filter(|word| !word.is_empty())
        .flat_map(|word| word.chunks(room))
        .fold(
            Vec::new(),
            |lines: Vec<Vec<(char, Style)>>, word| match lines.split_last() {
                Some((last, rest)) if last.len() + 1 + word.len() <= room => rest
                    .iter()
                    .cloned()
                    .chain([last
                        .iter()
                        .copied()
                        .chain([(' ', Style::new())])
                        .chain(word.iter().copied())
                        .collect()])
                    .collect(),
                Some(_) | None => lines.into_iter().chain([word.to_vec()]).collect(),
            },
        );
    if lines.is_empty() {
        vec![Vec::new()]
    } else {
        lines
            .into_iter()
            .map(|line| {
                line.chunk_by(|a, b| a.1 == b.1)
                    .map(|run| {
                        Span::styled(
                            run.iter().map(|(c, _)| *c).collect::<String>(),
                            run.first().map_or(Style::new(), |(_, style)| *style),
                        )
                    })
                    .collect()
            })
            .collect()
    }
}

fn label(state: &State, member: &str) -> Span<'static> {
    let (_, color, _) = words(state, member);
    Span::styled(
        crate::label(&state.read.view, member),
        if state.focused.contains(member) {
            CHOSEN.fg(color)
        } else {
            Style::new().fg(color)
        },
    )
}

fn tail(
    state: &State,
    member: &str,
    (placed, wired): (&BTreeSet<(String, String)>, &BTreeSet<String>),
) -> Vec<Span<'static>> {
    let view = &state.read.view;
    let wide = &state.read.wide;
    let counted = |pairs: &BTreeSet<(String, String)>, noun: &str| {
        let count = pairs.iter().filter(|(_, by)| by == member).count();
        format!(
            "{count:>2} {:<7}",
            if count == 1 {
                noun.to_owned()
            } else {
                format!("{noun}s")
            }
        )
    };
    view.claims.get(member).map_or_else(
        || {
            vec![Span::raw(format!(
                "{} {} {}",
                counted(&wide.assignment, "claim"),
                counted(&wide.accept, "accept"),
                counted(&wide.reject, "reject")
            ))]
        },
        |entry| {
            let premises = view
                .order
                .iter()
                .filter(|id| entry.premises.contains(*id))
                .enumerate()
                .flat_map(|(at, id)| {
                    [
                        Span::styled(if at == 0 { "" } else { " ∧ " }, INK),
                        label(state, id),
                    ]
                });
            let put = |other: &String| placed.contains(&(member.to_owned(), other.clone()));
            let body: Vec<Span<'static>> = premises
                .filter(|_| !entry.premises.iter().all(put))
                .collect();
            let wire = wired.contains(member);
            let arrow =
                (!wire).then(|| Span::styled(if body.is_empty() { "→" } else { " →" }, INK));
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => vec![Span::raw(
                    String::from_utf8_lossy(&entry.statement)
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .to_owned(),
                )],
                (false, Some(conclusion)) => body
                    .into_iter()
                    .chain(arrow)
                    .chain(
                        Some(conclusion)
                            .filter(|conclusion| !put(conclusion))
                            .into_iter()
                            .flat_map(|conclusion| [Span::raw(" "), label(state, conclusion)]),
                    )
                    .collect(),
                (false, None) => body
                    .into_iter()
                    .chain(arrow)
                    .chain([Span::styled(if wire { "⊥" } else { " ⊥" }, INK)])
                    .collect(),
            }
        },
    )
}

fn said(state: &State, claim: &str) -> Vec<Span<'static>> {
    let view = &state.read.view;
    view.claims.get(claim).map_or_else(Vec::new, |entry| {
        if entry.premises.is_empty() {
            vec![Span::raw(
                String::from_utf8_lossy(&entry.statement).into_owned(),
            )]
        } else {
            view.order
                .iter()
                .filter(|id| entry.premises.contains(*id))
                .enumerate()
                .flat_map(|(at, id)| {
                    [
                        Span::styled(if at == 0 { "" } else { " ∧ " }, INK),
                        Span::raw(super::stated(view, id)),
                    ]
                })
                .chain([
                    Span::styled(" → ", INK),
                    entry.conclusion.as_ref().map_or_else(
                        || Span::styled("⊥", INK),
                        |conclusion| Span::raw(super::stated(view, conclusion)),
                    ),
                ])
                .collect()
        }
    })
}

fn expansion(
    state: &State,
    (relation, arrow): (&Relation, &'static str),
    member: &str,
    path: &BTreeSet<String>,
    room: usize,
) -> (Vec<Span<'static>>, usize) {
    let view = (state.here.read)(&state.read);
    let clause = |id: &str| {
        view.claims
            .get(id)
            .is_some_and(|entry| !entry.premises.is_empty())
    };
    let enclosed = |inner: Vec<Span<'static>>| -> Vec<Span<'static>> {
        [Span::styled("(", INK)]
            .into_iter()
            .chain(inner)
            .chain([Span::styled(")", INK)])
            .collect()
    };
    let within: BTreeSet<String> = path.iter().cloned().chain([member.to_owned()]).collect();
    let joint = if clause(member) { " ∧ " } else { " ∨ " };
    query(
        view,
        &Term::Set(Set::Image(
            relation.clone(),
            Box::new(Set::Literal(member.to_owned())),
        )),
    )
    .into_iter()
    .flatten()
    .fold(
        (Vec::new(), 0),
        |(spans, count): (Vec<Span<'static>>, usize), far| {
            if span(&spans) >= room {
                (spans, count)
            } else {
                let (inner, operands) = if within.contains(&far) {
                    (Vec::new(), 0)
                } else {
                    expansion(state, (relation, arrow), &far, &within, room - span(&spans))
                };
                let term = match (inner.is_empty(), clause(&far), operands > 1) {
                    (true, _, _) => vec![label(state, &far)],
                    (false, true, false) => inner,
                    (false, true, true) => enclosed(inner),
                    (false, false, _) => enclosed(
                        [label(state, &far), Span::styled(format!(" {arrow} "), INK)]
                            .into_iter()
                            .chain(inner)
                            .collect(),
                    ),
                };
                (
                    spans
                        .into_iter()
                        .chain((count > 0).then(|| Span::styled(joint, INK)))
                        .chain(term)
                        .collect(),
                    count + 1,
                )
            }
        },
    )
}

fn gutter(state: &State, member: &str) -> Span<'static> {
    Span::raw(if state.focused.contains(member) {
        "▌"
    } else {
        " "
    })
}

fn ledger(state: &State, member: &str, (first, second): (usize, usize)) -> Vec<Span<'static>> {
    let (truth, _, work) = words(state, member);
    [(work, second), (truth, first)]
        .into_iter()
        .filter(|(_, width)| *width > 0)
        .skip_while(|(word, _)| word.is_empty())
        .map(|(word, width)| Span::raw(format!(" {word:<width$}")))
        .collect()
}

fn reference(
    state: &State,
    member: &str,
    before: &str,
    room: usize,
    size: (usize, usize),
    pad: usize,
    drawn: (&BTreeSet<(String, String)>, &BTreeSet<String>),
) -> Vec<Span<'static>> {
    let name = label(state, member);
    let gap = 1 + pad.saturating_sub(name.content.chars().count());
    let state_words: Vec<Span<'static>> = Some(ledger(state, member, size))
        .filter(|words| 1 + name.content.chars().count() + span(words) <= room)
        .unwrap_or_default();
    fitted(
        cut(
            [
                gutter(state, member),
                Span::styled(before.to_owned(), LINE),
                name,
                Span::raw(" ".repeat(gap)),
            ]
            .into_iter()
            .chain(tail(state, member, drawn))
            .collect(),
            room.saturating_sub(span(&state_words)),
        ),
        room.saturating_sub(span(&state_words)),
    )
    .into_iter()
    .chain(state_words)
    .collect()
}

fn paired(wide: &View, pair: &(String, String)) -> String {
    let signed: Vec<&str> = [("accept", &wide.accept), ("reject", &wide.reject)]
        .into_iter()
        .filter(|(_, pairs)| pairs.contains(pair))
        .map(|(word, _)| word)
        .collect();
    if signed.is_empty() {
        if wide.lease.contains(pair) {
            "leased"
        } else {
            "unsigned"
        }
        .to_owned()
    } else {
        signed.join(" ")
    }
}

fn crossed(
    wide: &View,
    pairs: &BTreeSet<(String, String)>,
    from: &str,
    to: &str,
    word: &str,
) -> String {
    let claimed = |id: &str| wide.claims.contains_key(id);
    match (
        pairs.contains(&(from.to_owned(), to.to_owned())),
        claimed(from),
        claimed(to),
    ) {
        (false, _, _) => String::new(),
        (true, true, false) => paired(wide, &(from.to_owned(), to.to_owned())),
        (true, false, true) => paired(wide, &(to.to_owned(), from.to_owned())),
        (true, true, true) | (true, false, false) => word.to_owned(),
    }
}

pub(crate) enum Content {
    Gap,
    Text,
    Action,
    Head(String),
    Member(String),
}

pub(crate) struct Detail {
    label: String,
    lead: Vec<Span<'static>>,
    trail: Vec<Span<'static>>,
    line: Vec<Span<'static>>,
    pub(crate) content: Content,
}

fn field(label: String, rows: Vec<Detail>) -> Vec<Detail> {
    if rows.is_empty() {
        vec![Detail {
            label,
            lead: Vec::new(),
            trail: Vec::new(),
            line: vec![Span::styled("—", INK)],
            content: Content::Gap,
        }]
    } else {
        rows.into_iter()
            .enumerate()
            .map(|(at, row)| Detail {
                label: if at == 0 {
                    label.clone()
                } else {
                    String::new()
                },
                ..row
            })
            .collect()
    }
}

pub(crate) fn detail(state: &State, member: &str) -> Vec<Detail> {
    let view = &state.read.view;
    let wide = &state.read.wide;
    let text = |line: Vec<Span<'static>>| Detail {
        label: String::new(),
        lead: Vec::new(),
        trail: Vec::new(),
        line,
        content: Content::Text,
    };
    let refer = |to: &str, lead: Vec<Span<'static>>, trail: Vec<Span<'static>>| Detail {
        label: String::new(),
        lead,
        trail,
        line: Vec::new(),
        content: Content::Member(to.to_owned()),
    };
    let gap = || Detail {
        label: String::new(),
        lead: Vec::new(),
        trail: Vec::new(),
        line: Vec::new(),
        content: Content::Gap,
    };
    let tallied = |pair: &(String, String)| Span::raw(format!(" {:<9}", paired(wide, pair)));
    let near = side(&state.read, member);
    let assigns: BTreeSet<String> = view
        .actions
        .iter()
        .filter(|action| {
            matches!(
                &action.r#type,
                Type::Assign { claim, machine } if claim == member || machine == member
            )
        })
        .map(|action| action.id.clone())
        .collect();
    [if view.claims.contains_key(member) {
        Detail {
            content: Content::Head(member.to_owned()),
            ..gap()
        }
    } else {
        refer(member, Vec::new(), Vec::new())
    }]
    .into_iter()
    .chain(view.claims.get(member).map_or_else(Vec::new, |entry| {
        if entry.premises.is_empty() {
            String::from_utf8_lossy(&entry.statement)
                .lines()
                .map(|line| text(vec![Span::raw(line.to_owned())]))
                .collect()
        } else {
            vec![text(said(state, member))]
        }
    }))
    .chain([gap()])
    .chain(field(
        "id".to_owned(),
        vec![text(vec![Span::raw(member.to_owned())])],
    ))
    .chain([gap()])
    .chain(
        shapes(&FIELDS, wide)
            .into_iter()
            .flat_map(|(relation, shape)| {
                let within = shape.from == shape.to;
                let reached = |relation: Relation| -> Vec<String> {
                    query(
                        if within && near == CLAIMS { view } else { wide },
                        &Term::Set(Set::Image(
                            relation,
                            Box::new(Set::Literal(member.to_owned())),
                        )),
                    )
                    .into_iter()
                    .flatten()
                    .collect()
                };
                let row = |far: &String, pair: (String, String)| {
                    refer(
                        far,
                        Vec::new(),
                        if within {
                            Vec::new()
                        } else {
                            vec![tallied(&pair)]
                        },
                    )
                };
                shape
                    .from
                    .contains(&near)
                    .then(|| {
                        field(
                            shape.name.to_owned(),
                            reached(relation.clone())
                                .iter()
                                .map(|far| row(far, (member.to_owned(), far.clone())))
                                .collect(),
                        )
                    })
                    .into_iter()
                    .chain(shape.to.contains(&near).then(|| {
                        field(
                            format!("{} of", shape.name),
                            reached(Relation::Converse(Box::new(relation.clone())))
                                .iter()
                                .map(|far| row(far, (far.clone(), member.to_owned())))
                                .collect(),
                        )
                    }))
                    .flatten()
                    .collect::<Vec<_>>()
            }),
    )
    .chain([gap()])
    .chain(field(
        "sign".to_owned(),
        view.actions
            .iter()
            .rev()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim: on,
                    machine,
                    exit,
                } if on == member || machine == member => Some(refer(
                    if on == member { machine } else { on },
                    vec![Span::styled(
                        format!("key {} ", crate::abbrev(&action.key)),
                        INK,
                    )],
                    vec![
                        Span::styled(format!(" {:<10}", ended(*exit)), outcome(*exit)),
                        Span::raw(
                            if view.machines.contains(machine) && view.keys.contains(&action.key) {
                                " counts"
                            } else {
                                ""
                            },
                        ),
                    ],
                )),
                Type::Claim { .. }
                | Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. }
                | Type::Sign { .. } => None,
            })
            .collect(),
    ))
    .chain({
        let accepted = view.sets.get("accepted").cloned().unwrap_or_default();
        match (view.claims.contains_key(member), accepted.contains(member)) {
            (true, true) => {
                let held = praxis_core::provenance(view, &accepted, member);
                field(
                    "accepted by".to_owned(),
                    held.keys
                        .iter()
                        .map(|(on, machine, key)| {
                            refer(
                                on,
                                vec![Span::styled(format!("key {} ", crate::abbrev(key)), INK)],
                                vec![Span::raw(format!(" by {}", crate::abbrev(machine)))],
                            )
                        })
                        .collect(),
                )
                .into_iter()
                .chain(field(
                    "longest chain".to_owned(),
                    vec![text(vec![Span::raw(held.chain.to_string())])],
                ))
                .chain(field(
                    "contested".to_owned(),
                    held.contested
                        .iter()
                        .map(|claim| refer(claim, Vec::new(), Vec::new()))
                        .collect(),
                ))
                .chain(field(
                    "depends on".to_owned(),
                    crate::without(view, member)
                        .into_iter()
                        .flat_map(|(which, claims)| {
                            claims
                                .into_iter()
                                .map(|claim| {
                                    refer(
                                        &claim,
                                        vec![Span::styled(format!("{which} "), INK)],
                                        Vec::new(),
                                    )
                                })
                                .collect::<Vec<_>>()
                        })
                        .collect(),
                ))
                .collect::<Vec<_>>()
            }
            (true, false) => Vec::new(),
            (false, _) => field(
                "accepts and rejects".to_owned(),
                vec![text(vec![Span::raw(crate::counted(view, member))])],
            ),
        }
    })
    .chain([gap()])
    .chain(field(
        "history".to_owned(),
        view.actions
            .iter()
            .filter(|action| match &action.r#type {
                Type::Claim { claim: made } => {
                    made == member
                        || view.claims.get(made).is_some_and(|entry| {
                            entry.premises.contains(member)
                                || entry.conclusion.as_deref() == Some(member)
                        })
                }
                Type::Revise { revision, revises } => {
                    revision.named() == member || revises.contains(member)
                }
                Type::Sign {
                    claim: on, machine, ..
                }
                | Type::Assign { claim: on, machine } => on == member || machine == member,
                Type::Withdraw { assigns: removed } => !removed.is_disjoint(&assigns),
            })
            .map(|action| Detail {
                label: String::new(),
                trail: Vec::new(),
                lead: vec![
                    Span::styled(format!("{} ", crate::abbrev(&action.id)), INK),
                    Span::raw(format!("{:<9}", action.r#type.word())),
                ],
                line: change(state, action),
                content: Content::Action,
            })
            .collect(),
    ))
    .collect()
}

pub(crate) fn stop(rows: &[Detail], row: usize) -> Option<usize> {
    let stops = || {
        rows.iter()
            .enumerate()
            .filter(|(_, detail)| !matches!(detail.content, Content::Gap))
            .map(|(at, _)| at)
    };
    stops()
        .rev()
        .find(|at| *at <= row)
        .or_else(|| stops().next())
}

fn change(state: &State, action: &Action) -> Vec<Span<'static>> {
    match &action.r#type {
        Type::Claim { claim } => [label(state, claim), Span::raw(" ")]
            .into_iter()
            .chain(tail(state, claim, (&BTreeSet::new(), &BTreeSet::new())))
            .collect(),
        Type::Revise { revision, revises } => {
            [label(state, revision.named()), Span::raw(" revises")]
                .into_iter()
                .chain(
                    revises
                        .iter()
                        .flat_map(|revised| [Span::raw(" "), label(state, revised)]),
                )
                .collect()
        }
        Type::Sign {
            claim,
            machine,
            exit,
        } => vec![
            label(state, claim),
            Span::raw(" "),
            label(state, machine),
            Span::styled(format!(" {}", ended(*exit)), outcome(*exit)),
        ],
        Type::Assign { claim, machine } => vec![
            label(state, claim),
            Span::raw(" to "),
            label(state, machine),
        ],
        Type::Withdraw { assigns } => vec![Span::raw(
            assigns
                .iter()
                .map(|assign| crate::abbrev(assign))
                .collect::<Vec<_>>()
                .join(" "),
        )],
    }
}

fn cell(at: usize) -> u16 {
    u16::try_from(at).unwrap_or(u16::MAX)
}

fn lit(buf: &mut Buffer, rect: Rect, mark: Style) {
    let rect = rect.intersection(buf.area);
    buf.set_style(rect, mark);
    rect.positions()
        .filter(|at| buf.cell(*at).is_some_and(|cell| cell.fg == Color::DarkGray))
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|at| buf.set_style(Rect::new(at.x, at.y, 1, 1), Style::new().fg(Color::Reset)));
}

fn top(selected: Option<usize>, height: u16) -> usize {
    selected.map_or(0, |at| (at + 1).saturating_sub(usize::from(height)))
}

fn scrolled(
    items: Vec<Vec<Line<'static>>>,
    selected: Option<usize>,
    area: Rect,
    buf: &mut Buffer,
) -> Option<Rect> {
    let heights: Vec<usize> = items.iter().map(Vec::len).collect();
    let height = usize::from(area.height);
    let before = |top: usize, at: usize| heights.iter().take(at).skip(top).sum::<usize>();
    let top = selected.map_or(0, |at| {
        (0..=at)
            .find(|top| before(*top, at + 1) <= height)
            .unwrap_or(at)
    });
    items
        .into_iter()
        .enumerate()
        .skip(top)
        .map(|(at, lines)| (at, before(top, at), lines))
        .take_while(|(_, start, _)| *start < height)
        .map(|(at, start, lines)| {
            let shown = lines.len().min(height - start);
            lines.iter().take(shown).enumerate().for_each(|(dy, line)| {
                buf.set_line(
                    area.x,
                    area.y.saturating_add(cell(start + dy)),
                    line,
                    area.width,
                );
            });
            (
                at,
                Rect {
                    x: area.x,
                    y: area.y.saturating_add(cell(start)),
                    width: area.width,
                    height: cell(shown),
                },
            )
        })
        .collect::<Vec<_>>()
        .into_iter()
        .find(|(at, _)| Some(*at) == selected)
        .map(|(_, rect)| rect)
}

impl Widget for &State {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let label_width = KEYS
            .iter()
            .map(|key| key.label.chars().count())
            .max()
            .unwrap_or(0)
            + 1;
        let column = 1
            + label_width
            + KEYS
                .iter()
                .map(|key| key.help.chars().count())
                .max()
                .unwrap_or(0)
            + 2;
        let groups = || KEYS.chunk_by(|a, b| a.group == b.group);
        let rows = (groups().map(|keys| keys.len() + 1).max().unwrap_or(0)..)
            .find(|height| {
                shelved(
                    groups().map(|keys| vec![(); keys.len() + 1]).collect(),
                    *height,
                )
                .len()
                    <= (usize::from(area.width) / column).max(1)
            })
            .unwrap_or(0);
        let [bar, body, help, status] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(if self.help {
                u16::try_from(rows + 3).unwrap_or(u16::MAX)
            } else {
                0
            }),
            Constraint::Length(1),
        ])
        .areas(area);
        let [list, side] = Layout::horizontal([
            Constraint::Fill(1),
            if self.whole && self.trace.is_empty() {
                Constraint::Length(0)
            } else {
                Constraint::Fill(1)
            },
        ])
        .areas(body);
        let [side, activity] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(if self.trace.is_empty() {
                0
            } else {
                side.height.saturating_mul(2) / 5
            }),
        ])
        .areas(side);
        let traced = Block::new()
            .borders(Borders::LEFT | Borders::TOP)
            .border_type(match self.run() {
                super::Run::Asking => BorderType::Thick,
                super::Run::Idle | super::Run::Working => BorderType::Plain,
            })
            .border_style(match self.run() {
                super::Run::Idle => LINE,
                super::Run::Working => INK,
                super::Run::Asking => CHOSEN,
            });
        let [headed, tracing] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)])
            .areas(traced.inner(activity).inner(Margin {
                horizontal: 1,
                vertical: 0,
            }));
        traced.render(activity, buf);
        Line::styled(
            match self.run() {
                super::Run::Idle => "praxis work",
                super::Run::Working => "praxis work: running",
                super::Run::Asking => {
                    "praxis work asks: y proves it, n does not, Esc signs nothing"
                }
            },
            CHOSEN,
        )
        .render(headed, buf);
        let trail: Vec<String> = self
            .trace
            .lines()
            .flat_map(|line| {
                let room = usize::from(tracing.width).max(1);
                line.split(' ')
                    .flat_map(|word| {
                        let chars: Vec<char> = word.chars().collect();
                        if chars.is_empty() {
                            vec![String::new()]
                        } else {
                            chars
                                .chunks(room)
                                .map(|chunk| chunk.iter().collect::<String>())
                                .collect()
                        }
                    })
                    .fold(Vec::<String>::new(), |lines, word| {
                        match lines.split_last() {
                            Some((last, rest))
                                if last.chars().count() + 1 + word.chars().count() <= room =>
                            {
                                rest.iter()
                                    .cloned()
                                    .chain([format!("{last} {word}")])
                                    .collect()
                            }
                            Some(_) | None => lines.into_iter().chain([word]).collect(),
                        }
                    })
            })
            .collect();
        trail
            .iter()
            .skip(trail.len().saturating_sub(usize::from(tracing.height)))
            .zip(tracing.y..)
            .for_each(|(line, y)| {
                buf.set_line(tracing.x, y, &Line::raw(line.as_str()), tracing.width);
            });
        let [over, list, foot] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(list);
        let screen = screen(self);
        let view = &self.read.view;
        let shown = active(self);
        let mark = match self.pane {
            Pane::List => CURSOR,
            Pane::Detail(_) => AWAY,
        };
        let room = usize::from(list.width);
        let whole = BTreeSet::new();
        let unwired = BTreeSet::new();
        let drawn: BTreeSet<&String> = screen
            .nodes
            .iter()
            .map(|(_, member)| member)
            .chain(&screen.columns)
            .collect();
        let placed: BTreeSet<(String, String)> = screen
            .placed
            .iter()
            .filter(|(from, to)| drawn.contains(from) && drawn.contains(to))
            .flat_map(|(from, to)| [(from.clone(), to.clone()), (to.clone(), from.clone())])
            .collect();

        let dimension = |key: &'static str, values: Vec<(&'static str, Style)>| {
            [Span::styled(format!(" {key}"), INK)]
                .into_iter()
                .chain(
                    values
                        .into_iter()
                        .map(|(name, style)| Span::styled(format!(" {name}"), style)),
                )
                .chain([Span::raw(" ")])
                .collect::<Vec<_>>()
        };
        let valued = |values: Vec<(&'static str, usize)>, current: usize, count: usize| {
            let total = values.len();
            let from = current
                .saturating_sub(count / 2)
                .min(total.saturating_sub(count));
            let to = from.saturating_add(count);
            [("…", INK)]
                .into_iter()
                .filter(|_| count > 1 && from > 0)
                .chain(
                    values
                        .into_iter()
                        .filter(|(_, at)| (from..to).contains(at))
                        .map(|(name, at)| (name, if at == current { CHOSEN } else { INK })),
                )
                .chain([("…", INK)].into_iter().filter(|_| count > 1 && to < total))
                .collect::<Vec<_>>()
        };
        let sides: Vec<&'static str> = BTreeSet::from([self.here.name, self.there.name])
            .into_iter()
            .collect();
        let name = shown.as_ref().map_or("", |(_, _, shape)| shape.name);
        let word = if self.here.of {
            format!("{name} of")
        } else {
            name.to_owned()
        };
        let tabs = |(some, relations, renderings): (usize, usize, usize)| {
            Line::from(
                dimension(
                    "Tab",
                    valued(
                        sides.iter().copied().zip(0..).collect(),
                        sides
                            .iter()
                            .position(|name| *name == self.here.name)
                            .unwrap_or(0),
                        some,
                    ),
                )
                .into_iter()
                .chain(dimension(
                    "r",
                    valued(
                        shapes(self.here.shapes, (self.here.read)(&self.read))
                            .into_iter()
                            .map(|(_, shape)| shape.name)
                            .zip(0..)
                            .collect(),
                        shown.as_ref().map_or(usize::MAX, |(at, _, _)| *at),
                        relations,
                    ),
                ))
                .chain(dimension(
                    "o",
                    vec![("of", if self.here.of { CHOSEN } else { INK })],
                ))
                .chain(dimension(
                    "v",
                    valued(
                        RENDERINGS
                            .iter()
                            .map(|rendering| rendering.name)
                            .zip(0..)
                            .collect(),
                        self.here.rendering,
                        renderings,
                    ),
                ))
                .collect::<Vec<_>>(),
            )
        };
        let width = |line: &Line| cell(line.width());
        (1..=RENDERINGS.len())
            .rev()
            .map(|renderings| (usize::MAX, usize::MAX, renderings))
            .chain([(usize::MAX, 1, 1)])
            .map(&tabs)
            .find(|tabs| width(tabs) <= bar.width)
            .unwrap_or_else(|| tabs((1, 1, 1)))
            .render(bar, buf);
        let clock: Vec<Span<'static>> = [
            Span::styled(" , . named view ", INK),
            Span::styled(self.named_view.clone(), CHOSEN),
            Span::styled("  [ ] ", INK),
            Span::styled(
                match &self.time {
                    Time::Live => format!(
                        "live {}",
                        view.actions
                            .last()
                            .map_or_else(|| "empty".to_owned(), |action| crate::abbrev(&action.id))
                    ),
                    Time::At(action) => format!(
                        "at {} of {}, read-only",
                        crate::abbrev(action),
                        self.actions
                            .last()
                            .map_or_else(String::new, |last| crate::abbrev(last))
                    ),
                },
                CHOSEN,
            ),
        ]
        .into_iter()
        .chain(
            view.actions
                .iter()
                .find(|entry| Time::At(entry.id.clone()) == self.time)
                .into_iter()
                .flat_map(|entry| {
                    [Span::raw(format!(" {} ", entry.r#type.word()))]
                        .into_iter()
                        .chain(change(self, entry))
                }),
        )
        .chain([Span::raw("  ")])
        .collect();
        let captioned = RENDERINGS
            .get(self.here.rendering)
            .map_or_else(String::new, |rendering| {
                let (forward, turned) = rendering.caption;
                (if self.here.of { turned } else { forward }).replace("{}", name)
            });
        Line::styled(format!(" {captioned}"), CHOSEN).render(over, buf);

        let asked = format!(" {}", self.here.query.term());
        Line::from(cut(vec![Span::raw(asked)], room)).render(foot, buf);

        match (&screen.drawn, screen.nodes.is_empty()) {
            (Drawn::Failed(error), _) => Paragraph::new(error.as_str())
                .style(FAILED)
                .wrap(Wrap { trim: false })
                .render(list, buf),
            (
                Drawn::Rows(..)
                | Drawn::Layers(_)
                | Drawn::Matrix(..)
                | Drawn::Columns(..)
                | Drawn::Said(_)
                | Drawn::Formula(_),
                true,
            ) => Line::styled(" nothing", INK).render(list, buf),
            (Drawn::Layers(layers), false) => {
                let cursor = screen.member();
                let at = layers
                    .placed
                    .iter()
                    .find(|placed| Some(&placed.claim) == cursor.as_ref());
                let window = |extent: usize, size: u16, at: usize| {
                    at.saturating_sub(usize::from(size) / 2)
                        .min(extent.saturating_sub(usize::from(size)))
                };
                let breadth = layers
                    .lines
                    .iter()
                    .map(|line| line.chars().count())
                    .chain(layers.placed.iter().map(|placed| placed.x + placed.width))
                    .max()
                    .unwrap_or(0);
                let top = at.map_or(0, |placed| {
                    window(layers.lines.len(), list.height, placed.row)
                });
                let left = at.map_or(0, |placed| {
                    window(breadth, list.width, placed.x + placed.width / 2)
                });
                layers
                    .lines
                    .iter()
                    .skip(top)
                    .take(usize::from(list.height))
                    .enumerate()
                    .for_each(|(dy, line)| {
                        buf.set_stringn(
                            list.x,
                            list.y.saturating_add(cell(dy)),
                            line.chars().skip(left).collect::<String>(),
                            room,
                            LINE,
                        );
                    });
                layers
                    .placed
                    .iter()
                    .filter(|placed| {
                        placed.x >= left
                            && placed.row >= top
                            && placed.row < top + usize::from(list.height)
                    })
                    .for_each(|placed| {
                        let x = list.x.saturating_add(cell(placed.x - left));
                        let y = list.y.saturating_add(cell(placed.row - top));
                        let name = label(self, &placed.claim);
                        let reach = list.right().saturating_sub(x);
                        let shown = super::card((self.here.read)(&self.read), &placed.claim)
                            .into_iter()
                            .enumerate()
                            .map(|(at, line)| {
                                let body = match (at, line.strip_prefix(&*name.content)) {
                                    (0, Some(rest)) => vec![
                                        Span::styled(name.content.to_string(), name.style),
                                        Span::styled(rest.to_owned(), INK),
                                    ],
                                    (0, None) => vec![Span::styled(line, name.style)],
                                    _ => vec![Span::styled(line, INK)],
                                };
                                Line::from(fitted(
                                    [Span::raw(" ")].into_iter().chain(body).collect(),
                                    placed.width,
                                ))
                            })
                            .zip(y..list.bottom())
                            .map(|(line, row)| buf.set_line(x, row, &line, reach))
                            .count();
                        (Some(&placed.claim) == cursor.as_ref()).then(|| {
                            lit(
                                buf,
                                Rect::new(x, y, cell(placed.width).min(reach), cell(shown)),
                                mark,
                            );
                        });
                    });
            }
            (Drawn::Rows(rows, wired), false) => {
                let size = widths(
                    self,
                    rows.iter()
                        .skip(top(screen.selected, list.height))
                        .take(usize::from(list.height))
                        .map(|row| row.claim.as_str()),
                );
                let pad = labelled(self, rows.iter().map(|row| row.claim.as_str()));
                scrolled(
                    rows.iter()
                        .map(|row| {
                            vec![Line::from(reference(
                                self,
                                &row.claim,
                                &row.before,
                                room,
                                size,
                                pad,
                                (&placed, wired),
                            ))]
                        })
                        .collect(),
                    screen.selected,
                    list,
                    buf,
                )
                .into_iter()
                .for_each(|row| lit(buf, row, mark));
            }
            (Drawn::Said(members), false) => {
                let size = widths(self, members.iter().map(String::as_str));
                let pad = labelled(self, members.iter().map(String::as_str));
                scrolled(
                    members
                        .iter()
                        .map(|member| {
                            let name = label(self, member);
                            let gap = 1 + pad.saturating_sub(name.content.chars().count());
                            let lead = vec![gutter(self, member), name, Span::raw(" ".repeat(gap))];
                            let state_words = ledger(self, member, size);
                            let indent = span(&lead);
                            let within = room.saturating_sub(indent + span(&state_words));
                            let said = if view.claims.contains_key(member) {
                                said(self, member)
                            } else {
                                tail(self, member, (&whole, &unwired))
                            };
                            wrapped(&said, within)
                                .into_iter()
                                .enumerate()
                                .map(|(at, line)| {
                                    Line::from(if at == 0 {
                                        lead.iter()
                                            .cloned()
                                            .chain(fitted(line, within))
                                            .chain(state_words.iter().cloned())
                                            .collect::<Vec<_>>()
                                    } else {
                                        [Span::raw(" ".repeat(indent))]
                                            .into_iter()
                                            .chain(fitted(line, room.saturating_sub(indent)))
                                            .collect()
                                    })
                                })
                                .collect()
                        })
                        .collect(),
                    screen.selected,
                    list,
                    buf,
                )
                .into_iter()
                .for_each(|row| lit(buf, row, mark));
            }
            (Drawn::Formula(members), false) => {
                let size = widths(self, members.iter().map(String::as_str));
                let pad = labelled(self, members.iter().map(String::as_str));
                let arrow = if self.here.of { "→" } else { "←" };
                scrolled(
                    members
                        .iter()
                        .map(|member| {
                            let name = label(self, member);
                            let gap = 1 + pad.saturating_sub(name.content.chars().count());
                            let lead = vec![gutter(self, member), name, Span::raw(" ".repeat(gap))];
                            let state_words = ledger(self, member, size);
                            let within = room.saturating_sub(span(&state_words));
                            let (operands, _) = shown.as_ref().map_or_else(
                                || (Vec::new(), 0),
                                |(_, relation, _)| {
                                    expansion(
                                        self,
                                        (&directed(&self.here, relation.clone()), arrow),
                                        member,
                                        &BTreeSet::new(),
                                        within.saturating_sub(span(&lead)),
                                    )
                                },
                            );
                            let body: Vec<Span<'static>> = if operands.is_empty() {
                                tail(self, member, (&whole, &unwired))
                            } else {
                                [Span::styled(format!("{arrow} "), INK)]
                                    .into_iter()
                                    .chain(operands)
                                    .collect()
                            };
                            vec![Line::from(
                                fitted(cut(lead.into_iter().chain(body).collect(), within), within)
                                    .into_iter()
                                    .chain(state_words)
                                    .collect::<Vec<_>>(),
                            )]
                        })
                        .collect(),
                    screen.selected,
                    list,
                    buf,
                )
                .into_iter()
                .for_each(|row| lit(buf, row, mark));
            }
            (Drawn::Matrix(members, pairs), false) => {
                let wide = &self.read.wide;
                let pad = labelled(self, members.iter().map(String::as_str));
                let reached: Vec<(&String, usize)> = screen
                    .columns
                    .iter()
                    .map(|id| {
                        (
                            id,
                            members
                                .iter()
                                .map(|member| crossed(wide, pairs, member, id, "•").chars().count())
                                .chain([crate::label(view, id).chars().count()])
                                .max()
                                .unwrap_or(0)
                                + 1,
                        )
                    })
                    .collect();
                let lead = (room * 2 / 5).max(pad.max(word.chars().count()) + 2);
                let edge = 4;
                let across = room.saturating_sub(lead);
                let ending = |from: usize| {
                    (from..=reached.len())
                        .rev()
                        .find(|end| {
                            reached
                                .iter()
                                .take(*end)
                                .skip(from)
                                .map(|(_, width)| width)
                                .sum::<usize>()
                                + if from > 0 { edge } else { 0 }
                                + if *end < reached.len() { edge } else { 0 }
                                <= across
                        })
                        .unwrap_or(from)
                };
                let left = (0..=screen.column)
                    .find(|from| ending(*from) > screen.column)
                    .unwrap_or(screen.column);
                let end = ending(left);
                let seen: Vec<(usize, &(&String, usize))> =
                    reached.iter().enumerate().take(end).skip(left).collect();
                let before = if left > 0 {
                    format!("{:<edge$}", format!("+{left}"))
                } else {
                    String::new()
                };
                let chosen = |name: Span<'static>, at: Option<usize>, cursor: Option<usize>| {
                    if at == cursor {
                        name.patch_style(CHOSEN)
                    } else {
                        name
                    }
                };
                let [top, rest] =
                    Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(list);
                Line::from(
                    fitted(vec![Span::styled(format!(" {word}"), CHOSEN)], lead)
                        .into_iter()
                        .chain([Span::styled(before.clone(), INK)])
                        .chain(seen.iter().flat_map(|(at, (id, width))| {
                            let name = chosen(label(self, id), Some(*at), Some(screen.column));
                            let pad = width.saturating_sub(name.content.chars().count());
                            [name, Span::raw(" ".repeat(pad))]
                        }))
                        .chain(
                            (end < reached.len())
                                .then(|| Span::styled(format!("+{}", reached.len() - end), INK)),
                        )
                        .collect::<Vec<_>>(),
                )
                .render(top, buf);
                let offset = lead
                    + before.chars().count()
                    + seen
                        .iter()
                        .take_while(|(at, _)| *at < screen.column)
                        .map(|(_, (_, width))| width)
                        .sum::<usize>();
                let under = seen
                    .iter()
                    .find(|(at, _)| *at == screen.column)
                    .map_or(0, |(_, (_, width))| width.saturating_sub(1));
                scrolled(
                    members
                        .iter()
                        .enumerate()
                        .map(|(row, member)| {
                            let name = chosen(label(self, member), Some(row), screen.selected);
                            let gap = 1 + pad.saturating_sub(name.content.chars().count());
                            vec![Line::from(
                                fitted(
                                    [gutter(self, member), name, Span::raw(" ".repeat(gap))]
                                        .into_iter()
                                        .chain(tail(self, member, (&placed, &unwired)))
                                        .collect(),
                                    lead.saturating_sub(1),
                                )
                                .into_iter()
                                .chain([Span::raw(" ".repeat(1 + before.chars().count()))])
                                .chain(seen.iter().map(|(_, (id, width))| {
                                    Span::raw(format!(
                                        "{:<1$}",
                                        crossed(wide, pairs, member, id, "•"),
                                        *width
                                    ))
                                }))
                                .collect::<Vec<_>>(),
                            )]
                        })
                        .collect(),
                    screen.selected,
                    rest,
                    buf,
                )
                .into_iter()
                .for_each(|row| {
                    lit(
                        buf,
                        Rect {
                            x: row.x.saturating_add(cell(offset)),
                            width: cell(under),
                            ..row
                        }
                        .intersection(row),
                        mark,
                    );
                });
            }
            (Drawn::Columns(members, below, above), false) => {
                let cursor = screen.member();
                let thirds = |area: Rect| -> [Rect; 3] {
                    Layout::horizontal([
                        Constraint::Fill(1),
                        Constraint::Fill(2),
                        Constraint::Fill(1),
                    ])
                    .areas(area)
                };
                let [left, middle, right] = thirds(list);
                let block = Block::new()
                    .borders(Borders::LEFT | Borders::RIGHT)
                    .border_style(LINE);
                Line::raw(" ".repeat(room)).render(over, buf);
                captioned
                    .split(" · ")
                    .zip(thirds(over))
                    .zip([Block::new(), block.clone(), Block::new()])
                    .for_each(|((head, area), frame)| {
                        Line::styled(format!(" {head}"), CHOSEN).render(frame.inner(area), buf);
                    });
                let column = |pairs: &BTreeSet<(String, String)>, area: Rect, buf: &mut Buffer| {
                    Paragraph::new(
                        self.read
                            .wide
                            .order
                            .iter()
                            .filter(|id| {
                                cursor.as_ref().is_some_and(|member| {
                                    pairs.contains(&(member.clone(), (*id).clone()))
                                })
                            })
                            .map(|id| {
                                Line::from(reference(
                                    self,
                                    id,
                                    "",
                                    usize::from(area.width),
                                    (0, 0),
                                    labelled(self, pairs.iter().map(|(_, far)| far.as_str())),
                                    (&placed, &unwired),
                                ))
                            })
                            .collect::<Vec<_>>(),
                    )
                    .render(area, buf);
                };
                column(above, left, &mut *buf);
                column(below, right, &mut *buf);
                let inner = block.inner(middle);
                block.render(middle, buf);
                let size = widths(
                    self,
                    members
                        .iter()
                        .skip(top(screen.selected, inner.height))
                        .take(usize::from(inner.height))
                        .map(String::as_str),
                );
                let pad = labelled(self, members.iter().map(String::as_str));
                scrolled(
                    members
                        .iter()
                        .map(|member| {
                            vec![Line::from(reference(
                                self,
                                member,
                                "",
                                usize::from(inner.width),
                                size,
                                pad,
                                (&placed, &unwired),
                            ))]
                        })
                        .collect(),
                    screen.selected,
                    inner,
                    buf,
                )
                .into_iter()
                .for_each(|row| lit(buf, row, mark));
            }
        }

        let pane = Block::new()
            .borders(Borders::LEFT)
            .border_type(match (self.run(), &self.pane) {
                (super::Run::Idle | super::Run::Working, Pane::Detail(_)) => BorderType::Thick,
                (super::Run::Asking, _) | (_, Pane::List) => BorderType::Plain,
            })
            .border_style(match (self.run(), &self.pane) {
                (super::Run::Idle | super::Run::Working, Pane::Detail(_)) => CHOSEN,
                (super::Run::Asking, _) | (_, Pane::List) => LINE,
            });
        let ring = pane.inner(side);
        pane.render(side, buf);
        let inside = ring.inner(Margin {
            horizontal: 1,
            vertical: 1,
        });
        let length = self.store.chars().count();
        let within = usize::from(inside.width);
        Line::styled(
            if length > within {
                format!(
                    "…{}",
                    self.store
                        .chars()
                        .skip((length + 1).saturating_sub(within))
                        .collect::<String>()
                )
            } else {
                self.store.clone()
            },
            INK,
        )
        .right_aligned()
        .render(
            Rect {
                x: inside.x,
                y: ring.bottom().saturating_sub(1),
                width: inside.width,
                height: 1,
            }
            .intersection(ring),
            buf,
        );
        let details = screen
            .member()
            .map_or_else(Vec::new, |member| detail(self, &member));
        let fields = details
            .iter()
            .position(|row| !row.label.is_empty())
            .unwrap_or(details.len());
        let labels = details
            .iter()
            .map(|row| row.label.chars().count())
            .max()
            .unwrap_or(0);
        let claimed = |id: &str| view.claims.contains_key(id);
        let referred: Vec<&str> = details
            .iter()
            .filter_map(|row| match &row.content {
                Content::Member(to) => Some(to.as_str()),
                Content::Gap | Content::Text | Content::Action | Content::Head(_) => None,
            })
            .collect();
        let visual: Vec<(usize, Line<'static>)> = details
            .iter()
            .enumerate()
            .flat_map(|(at, row)| {
                let indent = if at < fields { 0 } else { labels + 1 };
                let hang = 1 + indent + span(&row.lead);
                let named = Span::styled(format!("{:<indent$}", row.label), CHOSEN);
                match &row.content {
                    Content::Head(to) => {
                        let words = ledger(self, to, widths(self, [to.as_str()].into_iter()));
                        vec![Line::from(
                            fitted(
                                vec![gutter(self, to), label(self, to).patch_style(CHOSEN)],
                                within.saturating_sub(span(&words)),
                            )
                            .into_iter()
                            .chain(words)
                            .collect::<Vec<_>>(),
                        )]
                    }
                    Content::Member(to) => {
                        let alike = || {
                            referred
                                .iter()
                                .copied()
                                .filter(|other| claimed(other) == claimed(to))
                        };
                        let entry = reference(
                            self,
                            to,
                            "",
                            (within + 1).saturating_sub(hang + span(&row.trail)),
                            widths(self, alike()),
                            labelled(self, alike()),
                            (&whole, &unwired),
                        );
                        vec![Line::from(
                            entry
                                .iter()
                                .take(1)
                                .cloned()
                                .chain([named])
                                .chain(row.lead.iter().cloned())
                                .chain(entry.iter().skip(1).cloned())
                                .chain(row.trail.iter().cloned())
                                .collect::<Vec<_>>(),
                        )]
                    }
                    Content::Action => vec![Line::from(cut(
                        [Span::raw(" "), named]
                            .into_iter()
                            .chain(row.lead.iter().cloned())
                            .chain(row.line.iter().cloned())
                            .collect(),
                        within,
                    ))],
                    Content::Gap | Content::Text => wrapped(&row.line, within.saturating_sub(hang))
                        .into_iter()
                        .enumerate()
                        .map(|(line, spans)| {
                            Line::from(if line == 0 {
                                [Span::raw(" "), named.clone()]
                                    .into_iter()
                                    .chain(row.lead.iter().cloned())
                                    .chain(spans)
                                    .collect::<Vec<_>>()
                            } else {
                                [Span::raw(" ".repeat(hang))]
                                    .into_iter()
                                    .chain(spans)
                                    .collect()
                            })
                        })
                        .collect(),
                }
                .into_iter()
                .map(move |line| (at, line))
            })
            .collect();
        let cursor = match self.pane {
            Pane::Detail(row) => stop(&details, row),
            Pane::List => None,
        };
        let top = cursor
            .and_then(|cursor| visual.iter().position(|(at, _)| *at == cursor))
            .map_or(0, |line| {
                line.saturating_sub(usize::from(inside.height) / 2)
                    .min(visual.len().saturating_sub(usize::from(inside.height)))
            });
        visual
            .iter()
            .skip(top)
            .take(usize::from(inside.height))
            .enumerate()
            .for_each(|(dy, (at, line))| {
                let y = inside.y.saturating_add(cell(dy));
                buf.set_line(inside.x, y, line, inside.width);
                (Some(*at) == cursor).then(|| {
                    lit(buf, Rect::new(inside.x, y, inside.width, 1), CURSOR);
                });
            });

        let assigning = self
            .assigning
            .iter()
            .map(|claim| crate::label(view, claim))
            .collect::<Vec<_>>()
            .join(" ");
        let right = if matches!(self.mode, Mode::Normal) {
            let crossing = if let Drawn::Matrix(_, pairs) = &screen.drawn {
                screen
                    .member()
                    .zip(screen.columns.get(screen.column))
                    .map(|(row, column)| {
                        let held = crossed(&self.read.wide, pairs, &row, column, &word);
                        let from = crate::label(view, &row);
                        let to = crate::label(view, column);
                        let rest = if held == word {
                            tail(self, column, (&whole, &unwired))
                                .iter()
                                .map(|span| &*span.content)
                                .collect::<String>()
                        } else {
                            held.clone()
                        };
                        let said = match (held.is_empty(), self.here.of) {
                            (true, _) => format!("{from}, {to}: no {word}"),
                            (false, false) => format!("{from}'s {name}: {to} {rest}"),
                            (false, true) => format!("{from} is {name} of: {to} {rest}"),
                        };
                        let most = usize::from(status.width) * 2 / 5;
                        if said.chars().count() > most {
                            format!(
                                "{}…",
                                said.chars()
                                    .take(most.saturating_sub(1))
                                    .collect::<String>()
                            )
                        } else {
                            said
                        }
                    })
            } else {
                None
            };
            crossing
                .into_iter()
                .chain(
                    screen
                        .selected
                        .map(|at| format!("{} of {}", at + 1, screen.nodes.len())),
                )
                .chain(["? keys".to_owned()])
                .collect::<Vec<_>>()
                .join(" · ")
        } else {
            String::new()
        };
        let far = cell(right.chars().count()).min(status.width);
        match &self.mode {
            Mode::Prompt(prompt) => Line::from(
                [Span::styled(
                    format!(
                        "{}: ",
                        match &prompt.purpose {
                            Purpose::Query => "query".to_owned(),
                            Purpose::Search => "search".to_owned(),
                            Purpose::Narrow => format!(
                                "narrow to one of {}, or to a set",
                                (self.here.read)(&self.read)
                                    .sets
                                    .keys()
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            ),
                            Purpose::Claim => "new claim".to_owned(),
                            Purpose::Revise { claim } => {
                                format!("revise {} with the claim, by px-N or id", crate::label(view, claim))
                            }
                            Purpose::Trust =>
                                format!("trust in the named view {} the machine files, by path", self.named_view),
                            Purpose::Assign => {
                                format!("assign {assigning} to the machine file, by path")
                            }
                        }
                    ),
                    INK,
                )]
                .into_iter()
                .chain([Span::raw(prompt.text.clone()), Span::raw("▏")])
                .chain(
                    prompt
                        .error
                        .iter()
                        .map(|error| Span::styled(format!("  {error}"), FAILED)),
                )
                .collect::<Vec<_>>(),
            ),
            Mode::Normal => Line::from(cut(
                clock
                    .into_iter()
                    .chain(match (&self.message, self.assigning.is_empty()) {
                        (Some(Ok(told)), _) => vec![Span::raw(told.clone())],
                        (Some(Err(failed)), _) => vec![Span::styled(failed.clone(), FAILED)],
                        (None, false) => vec![Span::styled(
                            format!(
                                "Enter assigns {assigning} to the machine · P a machine's file · Esc leaves"
                            ),
                            INK,
                        )],
                        (None, true) => Vec::new(),
                    })
                    .collect(),
                usize::from(status.width),
            )),
        }
        .render(status, buf);
        let free = (status.left()..status.right())
            .rev()
            .take_while(|x| {
                buf.cell((*x, status.y))
                    .is_some_and(|cell| cell.symbol() == " ")
            })
            .count();
        (usize::from(far) < free).then(|| {
            Line::styled(right, INK).render(
                Rect {
                    x: status.right().saturating_sub(far),
                    width: far,
                    ..status
                },
                buf,
            );
        });

        if self.help {
            let listed: Vec<_> = KEYS
                .iter()
                .filter(|key| {
                    let typed_with_shift = key.shift
                        || key.codes.iter().any(|code| {
                            matches!(code, KeyCode::BackTab | KeyCode::Char('A'..='Z'))
                        });
                    match self.shift {
                        Shift::Unreported => true,
                        Shift::Held => typed_with_shift,
                        Shift::Released => !typed_with_shift,
                    }
                })
                .collect();
            let columns: Vec<Vec<Line<'static>>> = shelved(
                listed
                    .chunk_by(|a, b| a.group == b.group)
                    .map(|keys| {
                        keys.first()
                            .map(|key| {
                                Line::styled(
                                    format!(
                                        " {}{}",
                                        key.group
                                            .chars()
                                            .take(1)
                                            .flat_map(char::to_uppercase)
                                            .collect::<String>(),
                                        key.group.chars().skip(1).collect::<String>()
                                    ),
                                    CHOSEN,
                                )
                            })
                            .into_iter()
                            .chain(keys.iter().map(|key| {
                                Line::from(format!("  {:<label_width$}{}", key.label, key.help))
                            }))
                            .collect()
                    })
                    .collect(),
                rows,
            );
            let block = Block::new().borders(Borders::TOP).border_style(LINE);
            let [headed, _, inner] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Min(0),
            ])
            .areas(block.inner(help));
            block.render(help, buf);
            Line::styled(
                match self.shift {
                    Shift::Unreported => " Keys",
                    Shift::Released => " Keys; hold Shift for the capitals",
                    Shift::Held => " Keys with Shift held",
                },
                CHOSEN,
            )
            .render(headed, buf);
            Layout::horizontal(columns.iter().map(|_| Constraint::Fill(1)))
                .split(inner)
                .iter()
                .zip(columns)
                .for_each(|(column, lines)| Paragraph::new(lines).render(*column, buf));
        }
    }
}
