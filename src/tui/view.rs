use super::{
    Drawn, KEYS, Mode, Pane, Purpose, RENDERINGS, SHAPES, Shift, State, Time, active, screen,
    shapes,
};
use praxis_core::{Action, Reconciliation, Type, Verdict};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, List, ListItem, ListState, Paragraph, StatefulWidget, Widget, Wrap,
};
use std::collections::BTreeSet;

const TRUTH: [(&str, Color); 4] = [
    ("replaced", Color::DarkGray),
    ("contradiction", Color::Red),
    ("contested", Color::Yellow),
    ("accepted", Color::Green),
];
const WORK: [&str; 3] = ["leased", "ready", "unsigned"];

fn ended(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Accept => "accepted",
        Verdict::Reject => "rejected",
    }
}

fn mark(state: &State, member: &str, text: String) -> Span<'static> {
    if state.focused.contains(member) {
        Span::styled(
            text,
            Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )
    } else {
        Span::raw(text)
    }
}

fn words(state: &State, member: &str) -> (&'static str, Color, &'static str) {
    let reconciliation = &state.read.reconciliation;
    let among = |set: &str| {
        reconciliation
            .sets
            .get(set)
            .is_some_and(|members| members.contains(member))
    };
    if reconciliation.claims.contains_key(member) {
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
            if reconciliation.machines.contains(member) {
                "trusted"
            } else {
                ""
            },
            Color::Reset,
            if state.read.wide.bytes.contains_key(member) {
                "bytes"
            } else {
                "no bytes"
            },
        )
    }
}

pub(crate) fn widths<'a>(state: &State, members: impl Iterator<Item = &'a str>) -> (usize, usize) {
    members
        .map(|member| words(state, member))
        .fold((0, 0), |(first, second), (truth, _, work)| {
            (first.max(truth.len()), second.max(work.len()))
        })
}

fn padded(word: &str, width: usize) -> String {
    if width == 0 {
        String::new()
    } else {
        format!("{word:<width$} ")
    }
}

fn head(
    state: &State,
    member: &str,
    before: &str,
    (first, second): (usize, usize),
) -> Vec<Span<'static>> {
    let (truth, color, work) = words(state, member);
    vec![
        Span::styled(padded(truth, first), Style::new().fg(color)),
        Span::raw(padded(work, second)),
        Span::raw(before.to_owned()).dark_gray(),
        mark(
            state,
            member,
            format!("{} ", crate::label(&state.read.reconciliation, member)),
        ),
    ]
}

fn tail(state: &State, member: &str) -> String {
    let reconciliation = &state.read.reconciliation;
    let wide = &state.read.wide;
    let counted = |pairs: &BTreeSet<(String, String)>, noun: &str| {
        let count = pairs.iter().filter(|(_, by)| by == member).count();
        if count == 1 {
            format!("1 {noun}")
        } else {
            format!("{count} {noun}s")
        }
    };
    if reconciliation.claims.contains_key(member) {
        super::stated(reconciliation, member)
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned()
    } else {
        format!(
            "{}{} {} {}",
            if state.read.person.as_deref() == Some(member) {
                "yours "
            } else {
                ""
            },
            counted(&wide.assignment, "claim"),
            counted(&wide.accept, "accept"),
            counted(&wide.reject, "reject")
        )
    }
}

pub(crate) fn reference(
    state: &State,
    member: &str,
    before: &str,
    size: (usize, usize),
) -> Vec<Span<'static>> {
    head(state, member, before, size)
        .into_iter()
        .chain([Span::raw(tail(state, member))])
        .collect()
}

fn paired(wide: &Reconciliation, pair: &(String, String)) -> &'static str {
    match (
        wide.accept.contains(pair),
        wide.reject.contains(pair),
        wide.lease.contains(pair),
    ) {
        (true, true, _) => "contested",
        (true, false, _) => "accepted",
        (false, true, _) => "rejected",
        (false, false, true) => "leased",
        (false, false, false) => "unsigned",
    }
}

fn crossed(
    wide: &Reconciliation,
    pairs: &BTreeSet<(String, String)>,
    from: &str,
    to: &str,
) -> &'static str {
    let claimed = |id: &str| wide.claims.contains_key(id);
    match (
        pairs.contains(&(from.to_owned(), to.to_owned())),
        claimed(from),
        claimed(to),
    ) {
        (false, _, _) => "",
        (true, true, false) => paired(wide, &(from.to_owned(), to.to_owned())),
        (true, false, true) => paired(wide, &(to.to_owned(), from.to_owned())),
        (true, true, true) | (true, false, false) => "x",
    }
}

pub(crate) enum Kind {
    Gap,
    Text,
    Member(String),
}

pub(crate) struct Detail {
    pub(crate) line: Line<'static>,
    pub(crate) kind: Kind,
}

pub(crate) fn detail(state: &State, member: &str) -> Vec<Detail> {
    let reconciliation = &state.read.reconciliation;
    let wide = &state.read.wide;
    let text = |line: Line<'static>| Detail {
        line,
        kind: Kind::Text,
    };
    let gap = |line: Line<'static>| Detail {
        line,
        kind: Kind::Gap,
    };
    let near: Vec<&str> = [
        &reconciliation.premise,
        &reconciliation.conclusion,
        &reconciliation.revision,
        &wide.assignment,
        &wide.accept,
        &wide.reject,
        &wide.lease,
    ]
    .into_iter()
    .flatten()
    .filter(|(from, to)| from == member || to == member)
    .flat_map(|(from, to)| [from.as_str(), to.as_str()])
    .chain([member])
    .collect();
    let claimed = |id: &str| reconciliation.claims.contains_key(id);
    let refer = |to: &str, lead: Vec<Span<'static>>| Detail {
        line: Line::from(
            lead.into_iter()
                .chain(reference(
                    state,
                    to,
                    "",
                    widths(
                        state,
                        near.iter()
                            .copied()
                            .filter(|other| claimed(other) == claimed(to)),
                    ),
                ))
                .collect::<Vec<_>>(),
        ),
        kind: Kind::Member(to.to_owned()),
    };
    let heading = |title: &'static str| [gap(Line::from("")), gap(Line::from(title).bold())];
    let listed = |rows: Vec<Detail>| {
        if rows.is_empty() {
            vec![gap(Line::from("—").dark_gray())]
        } else {
            rows
        }
    };
    let judged = |pair: &(String, String)| Span::raw(format!("{:<9} ", paired(wide, pair)));
    let named = |name: &'static str, id: &str| {
        text(Line::from(vec![
            Span::raw(format!("{name} ")).dark_gray(),
            Span::raw(id.to_owned()),
        ]))
    };
    let head = [refer(member, Vec::new()), gap(Line::from(""))];
    if reconciliation.claims.contains_key(member) {
        let statement = super::stated(reconciliation, member);
        let assigns: BTreeSet<String> = reconciliation
            .actions
            .iter()
            .filter(
                |action| matches!(&action.r#type, Type::Assign { claim: on, .. } if on == member),
            )
            .map(|action| action.id.clone())
            .collect();
        head.into_iter()
            .chain(
                statement
                    .lines()
                    .map(|line| text(Line::from(line.to_owned()))),
            )
            .chain([gap(Line::from("")), named("id", member)])
            .chain(
                shapes(&SHAPES, reconciliation)
                    .into_iter()
                    .filter(|(_, shape)| shape.term == shape.name)
                    .flat_map(|(_, shape)| {
                        let ends = |end: fn(&(String, String)) -> (&String, &String)| {
                            let far: BTreeSet<&String> = reconciliation
                                .relation(shape.name)
                                .into_iter()
                                .flatten()
                                .map(end)
                                .filter(|(near, _)| *near == member)
                                .map(|(_, far)| far)
                                .collect();
                            listed(
                                reconciliation
                                    .order
                                    .iter()
                                    .filter(|id| far.contains(id))
                                    .map(|id| refer(id, Vec::new()))
                                    .collect(),
                            )
                        };
                        heading(shape.forward)
                            .into_iter()
                            .chain(ends(|(from, to)| (from, to)))
                            .chain(heading(shape.backward))
                            .chain(ends(|(from, to)| (to, from)))
                            .collect::<Vec<_>>()
                    }),
            )
            .chain(heading("assigned"))
            .chain(listed(
                wide.assignment
                    .iter()
                    .filter(|(on, _)| on == member)
                    .map(|pair| refer(&pair.1, vec![judged(pair)]))
                    .collect(),
            ))
            .chain(heading("history"))
            .chain(
                reconciliation
                    .actions
                    .iter()
                    .filter(|action| match &action.r#type {
                        Type::Claim { claim: made } => {
                            made == member
                                || reconciliation.claims.get(made).is_some_and(|entry| {
                                    entry.premises.contains(member)
                                        || entry.conclusion.as_deref() == Some(member)
                                })
                        }
                        Type::Revise {
                            revision,
                            supersedes,
                        } => revision == member || supersedes.contains(member),
                        Type::Sign { claim: on, .. } | Type::Assign { claim: on, .. } => {
                            on == member
                        }
                        Type::Withdraw { assigns: removed } => !removed.is_disjoint(&assigns),
                    })
                    .map(|action| {
                        text(Line::from(vec![
                            Span::raw(format!("{} ", crate::abbrev(&action.id))).dark_gray(),
                            Span::raw(format!("{:<9}", action.r#type.word())),
                            Span::raw(change(reconciliation, action)),
                        ]))
                    }),
            )
            .chain(heading("signed verdicts"))
            .chain(listed(
                reconciliation
                    .actions
                    .iter()
                    .rev()
                    .filter_map(|action| match &action.r#type {
                        Type::Sign {
                            claim: on,
                            machine,
                            verdict,
                        } if on == member => Some(Detail {
                            line: Line::from(vec![
                                Span::raw(format!("{:<9} ", ended(*verdict))),
                                Span::raw(format!(
                                    "{:<7} ",
                                    if reconciliation.machines.contains(machine)
                                        && reconciliation.keys.contains(&action.key)
                                    {
                                        "counts"
                                    } else {
                                        ""
                                    }
                                )),
                                mark(state, machine, format!("{} ", crate::abbrev(machine))),
                                Span::raw(format!("key {}", crate::abbrev(&action.key)))
                                    .dark_gray(),
                            ]),
                            kind: Kind::Member(machine.clone()),
                        }),
                        Type::Claim { .. }
                        | Type::Revise { .. }
                        | Type::Assign { .. }
                        | Type::Withdraw { .. }
                        | Type::Sign { .. } => None,
                    })
                    .collect(),
            ))
            .collect()
    } else {
        let joined: BTreeSet<&(String, String)> = wide
            .assignment
            .iter()
            .chain(&wide.accept)
            .chain(&wide.reject)
            .chain(&wide.lease)
            .filter(|(_, by)| by == member)
            .collect();
        head.into_iter()
            .chain([named("hash", member)])
            .chain(heading("claims"))
            .chain(listed(
                wide.order
                    .iter()
                    .filter_map(|claim| joined.iter().find(|(on, _)| on == claim))
                    .map(|pair| refer(&pair.0, vec![judged(pair)]))
                    .collect(),
            ))
            .collect()
    }
}

pub(crate) fn stop(rows: &[Detail], row: usize) -> Option<usize> {
    let stops = || {
        rows.iter()
            .enumerate()
            .filter(|(_, detail)| !matches!(detail.kind, Kind::Gap))
            .map(|(at, _)| at)
    };
    stops()
        .rev()
        .find(|at| *at <= row)
        .or_else(|| stops().next())
}

fn change(reconciliation: &Reconciliation, action: &Action) -> String {
    match &action.r#type {
        Type::Claim { claim } => format!(
            "{} {}",
            crate::label(reconciliation, claim),
            super::stated(reconciliation, claim)
                .lines()
                .next()
                .unwrap_or_default()
        ),
        Type::Revise {
            revision,
            supersedes,
        } => format!(
            "{} supersedes {}",
            crate::label(reconciliation, revision),
            supersedes
                .iter()
                .map(|superseded| crate::label(reconciliation, superseded))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        Type::Sign {
            claim,
            machine,
            verdict,
        } => format!(
            "{} {} {}",
            crate::label(reconciliation, claim),
            crate::abbrev(machine),
            ended(*verdict)
        ),
        Type::Assign { claim, machine } => format!(
            "{} to {}",
            crate::label(reconciliation, claim),
            crate::abbrev(machine)
        ),
        Type::Withdraw { assigns } => assigns
            .iter()
            .map(|assign| crate::abbrev(assign))
            .collect::<Vec<_>>()
            .join(" "),
    }
}

impl Widget for &State {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let label = KEYS
            .iter()
            .map(|key| key.label.chars().count())
            .max()
            .unwrap_or(0)
            + 1;
        let column = 1
            + label
            + KEYS
                .iter()
                .map(|key| key.help.chars().count())
                .max()
                .unwrap_or(0)
            + 2;
        let rows = KEYS
            .len()
            .div_ceil((usize::from(area.width) / column).max(1));
        let [bar, body, help, status] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(if self.help {
                u16::try_from(rows + 1).unwrap_or(u16::MAX)
            } else {
                0
            }),
            Constraint::Length(1),
        ])
        .areas(area);
        let [list, side] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(body);
        let [list, foot] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(list);
        let screen = screen(self);
        let reconciliation = &self.read.reconciliation;
        let shown = active(self);
        let sides: BTreeSet<&str> = [self.here.name, self.there.name].into();
        let tabs = Line::from(
            sides
                .into_iter()
                .map(|name| {
                    let span = Span::raw(format!(" {name} "));
                    if name == self.here.name {
                        span.reversed()
                    } else {
                        span.dark_gray()
                    }
                })
                .chain([Span::raw("  ")])
                .chain(
                    shapes(self.here.shapes, (self.here.read)(&self.read))
                        .into_iter()
                        .enumerate()
                        .map(|(index, (_, shape))| {
                            let span = Span::raw(format!(" {} ", shape.name));
                            if shown.as_ref().is_some_and(|(at, _, _)| *at == index) {
                                span.bold()
                            } else {
                                span.dark_gray()
                            }
                        }),
                )
                .chain([Span::raw(format!(
                    " · {}",
                    RENDERINGS
                        .get(self.here.rendering)
                        .map_or("", |rendering| rendering.name)
                ))])
                .collect::<Vec<_>>(),
        );
        let asked = self.here.query.term().to_string();
        let room = usize::from(foot.width);
        Line::from(if asked.chars().count() > room {
            format!(
                "{}…",
                asked
                    .chars()
                    .take(room.saturating_sub(1))
                    .collect::<String>()
            )
        } else {
            asked
        })
        .render(foot, buf);
        let tag = format!("tag {}", self.tag);
        let badge = match &self.time {
            Time::Live => Span::raw(format!(
                "{tag} · live {}",
                reconciliation
                    .actions
                    .last()
                    .map_or_else(|| "empty".to_owned(), |action| crate::abbrev(&action.id))
            ))
            .dark_gray(),
            Time::At(action) => Span::raw(format!(
                "{tag} · at {} of {}, read-only",
                crate::abbrev(action),
                self.actions
                    .last()
                    .map_or_else(String::new, |last| crate::abbrev(last))
            ))
            .reversed(),
        };
        let clock = Line::from(
            [badge.clone()]
                .into_iter()
                .chain(
                    reconciliation
                        .actions
                        .iter()
                        .find(|entry| Time::At(entry.id.clone()) == self.time)
                        .map(|entry| {
                            Span::raw(format!(
                                " {} {}",
                                entry.r#type.word(),
                                change(reconciliation, entry)
                            ))
                        }),
                )
                .collect::<Vec<_>>(),
        );
        let width = |line: &Line| u16::try_from(line.width()).unwrap_or(u16::MAX);
        let start = bar
            .width
            .saturating_sub(width(&clock))
            .max(width(&tabs).saturating_add(1))
            .min(bar.width.saturating_sub(width(&Line::from(badge))));
        tabs.render(bar, buf);
        clock.render(
            Rect {
                x: bar.x + start,
                width: bar.width - start,
                ..bar
            },
            buf,
        );

        let empty = Paragraph::new("Nothing here. C makes a claim.").dark_gray();
        let lit = Style::new().add_modifier(Modifier::REVERSED);
        match (&screen.drawn, screen.nodes.is_empty()) {
            (Drawn::Failed(error), _) => Paragraph::new(error.as_str())
                .red()
                .wrap(Wrap { trim: false })
                .render(list, buf),
            (
                Drawn::Rows(_)
                | Drawn::Layers(_)
                | Drawn::Matrix(..)
                | Drawn::Columns(..)
                | Drawn::Said(_),
                true,
            ) => empty.render(list, buf),
            (Drawn::Layers(layers), false) => {
                let cursor = screen.member();
                let here = layers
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
                let top = here.map_or(0, |placed| {
                    window(layers.lines.len(), list.height, placed.row)
                });
                let left = here.map_or(0, |placed| {
                    window(breadth, list.width, placed.x + placed.width / 2)
                });
                let cell = |at: usize| u16::try_from(at).unwrap_or(u16::MAX);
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
                            usize::from(list.width),
                            Style::new().dark_gray(),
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
                        let label = Line::from(
                            mark(
                                self,
                                &placed.claim,
                                format!(" {} ", crate::label(reconciliation, &placed.claim)),
                            )
                            .fg(TRUTH
                                .iter()
                                .find(|(set, _)| {
                                    reconciliation
                                        .sets
                                        .get(*set)
                                        .is_some_and(|members| members.contains(&placed.claim))
                                })
                                .map_or(Color::Reset, |(_, color)| *color)),
                        );
                        buf.set_line(
                            x,
                            list.y.saturating_add(cell(placed.row - top)),
                            &if Some(&placed.claim) == cursor.as_ref() {
                                label.reversed()
                            } else {
                                label
                            },
                            list.right().saturating_sub(x),
                        );
                    });
            }
            (Drawn::Rows(rows), false) => {
                let size = widths(self, rows.iter().map(|row| row.claim.as_str()));
                StatefulWidget::render(
                    List::new(rows.iter().map(|row| {
                        ListItem::new(Line::from(reference(self, &row.claim, &row.before, size)))
                    }))
                    .highlight_style(lit),
                    list,
                    buf,
                    &mut ListState::default().with_selected(screen.selected),
                );
            }
            (Drawn::Said(members), false) => {
                let size = widths(self, members.iter().map(String::as_str));
                StatefulWidget::render(
                    List::new(members.iter().map(|member| {
                        let lead = head(self, member, "", size);
                        let indent = Line::from(lead.clone()).width();
                        let room = usize::from(list.width).saturating_sub(indent).max(1);
                        let words = reconciliation.claims.get(member).map_or_else(
                            || tail(self, member),
                            |entry| {
                                let premises = reconciliation
                                    .order
                                    .iter()
                                    .filter(|id| entry.premises.contains(*id))
                                    .map(|id| super::stated(reconciliation, id))
                                    .collect::<Vec<_>>()
                                    .join(" and ");
                                match (entry.premises.is_empty(), &entry.conclusion) {
                                    (true, _) => {
                                        String::from_utf8_lossy(&entry.statement).into_owned()
                                    }
                                    (false, Some(conclusion)) => format!(
                                        "{premises} give {}",
                                        super::stated(reconciliation, conclusion)
                                    ),
                                    (false, None) => format!("{premises} are not all true"),
                                }
                            },
                        );
                        let wrapped = words.split_whitespace().fold(
                            Vec::new(),
                            |lines: Vec<String>, word| match lines.split_last() {
                                Some((last, rest))
                                    if last.chars().count() + 1 + word.chars().count() <= room =>
                                {
                                    rest.iter()
                                        .cloned()
                                        .chain([format!("{last} {word}")])
                                        .collect()
                                }
                                Some(_) | None => {
                                    lines.into_iter().chain([word.to_owned()]).collect()
                                }
                            },
                        );
                        ListItem::new(match wrapped.split_first() {
                            None => vec![Line::from(lead)],
                            Some((first, rest)) => {
                                std::iter::once(Line::from(
                                    lead.into_iter()
                                        .chain([Span::raw(first.clone())])
                                        .collect::<Vec<_>>(),
                                ))
                                .chain(rest.iter().map(|line| {
                                    Line::from(format!("{}{line}", " ".repeat(indent)))
                                }))
                                .collect()
                            }
                        })
                    }))
                    .highlight_style(lit),
                    list,
                    buf,
                    &mut ListState::default().with_selected(screen.selected),
                );
            }
            (Drawn::Matrix(members, pairs), false) => {
                let wide = &self.read.wide;
                let size = widths(self, members.iter().map(String::as_str));
                let heads: Vec<Vec<Span<'static>>> = members
                    .iter()
                    .map(|member| head(self, member, "", size))
                    .collect();
                let lead = heads
                    .iter()
                    .map(|spans| Line::from(spans.clone()).width())
                    .max()
                    .unwrap_or(0);
                let reached: Vec<(&String, usize)> = screen
                    .columns
                    .iter()
                    .map(|id| {
                        (
                            id,
                            members
                                .iter()
                                .map(|member| crossed(wide, pairs, member, id).len())
                                .chain([crate::label(reconciliation, id).chars().count()])
                                .max()
                                .unwrap_or(0)
                                + 1,
                        )
                    })
                    .collect();
                let edge = 4;
                let room = usize::from(list.width).saturating_sub(lead);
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
                                <= room
                        })
                        .unwrap_or(from)
                };
                let left = (0..=screen.column)
                    .find(|from| ending(*from) > screen.column)
                    .unwrap_or(screen.column);
                let end = ending(left);
                let across: Vec<(usize, &(&String, usize))> =
                    reached.iter().enumerate().take(end).skip(left).collect();
                let before = if left > 0 {
                    format!("{:<edge$}", format!("+{left}"))
                } else {
                    String::new()
                };
                let [top, rest] =
                    Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(list);
                Line::from(
                    [
                        Span::raw(" ".repeat(lead)),
                        Span::raw(before.clone()).dark_gray(),
                    ]
                    .into_iter()
                    .chain(across.iter().flat_map(|(at, (id, width))| {
                        let label = crate::label(reconciliation, id);
                        let pad = width.saturating_sub(label.chars().count());
                        let name = mark(self, id, label);
                        [
                            if *at == screen.column {
                                name.reversed()
                            } else {
                                name
                            },
                            Span::raw(" ".repeat(pad)),
                        ]
                    }))
                    .chain(
                        (end < reached.len())
                            .then(|| Span::raw(format!("+{}", reached.len() - end)).dark_gray()),
                    )
                    .collect::<Vec<_>>(),
                )
                .render(top, buf);
                StatefulWidget::render(
                    List::new(members.iter().zip(heads).enumerate().map(
                        |(row, (member, spans))| {
                            let used = Line::from(spans.clone()).width();
                            let here = Some(row) == screen.selected;
                            ListItem::new(Line::from(
                                spans
                                    .into_iter()
                                    .map(|span| if here { span.reversed() } else { span })
                                    .chain([Span::raw(" ".repeat(
                                        lead.saturating_sub(used) + before.chars().count(),
                                    ))])
                                    .chain(across.iter().flat_map(|(at, (id, width))| {
                                        let word = Span::raw(format!(
                                            "{:<1$}",
                                            crossed(wide, pairs, member, id),
                                            width.saturating_sub(1)
                                        ));
                                        [
                                            if here && *at == screen.column {
                                                word.reversed()
                                            } else {
                                                word
                                            },
                                            Span::raw(" "),
                                        ]
                                    }))
                                    .collect::<Vec<_>>(),
                            ))
                        },
                    )),
                    rest,
                    buf,
                    &mut ListState::default().with_selected(screen.selected),
                );
            }
            (Drawn::Columns(members, below, above), false) => {
                let cursor = screen.member();
                let (up, down) = shown.as_ref().map_or(("", ""), |(_, relation, shape)| {
                    if (shape.below)(relation.clone()) == *relation {
                        (shape.backward, shape.forward)
                    } else {
                        (shape.forward, shape.backward)
                    }
                });
                let [left, middle, right] = Layout::horizontal([
                    Constraint::Fill(1),
                    Constraint::Fill(2),
                    Constraint::Fill(1),
                ])
                .areas(list);
                let column = |title: &'static str,
                              pairs: &BTreeSet<(String, String)>,
                              area: Rect,
                              buf: &mut Buffer| {
                    let reached: Vec<&String> = self
                        .read
                        .wide
                        .order
                        .iter()
                        .filter(|id| {
                            cursor.as_ref().is_some_and(|member| {
                                pairs.contains(&(member.clone(), (*id).clone()))
                            })
                        })
                        .collect();
                    let size = widths(self, reached.iter().map(|id| id.as_str()));
                    Paragraph::new(
                        std::iter::once(Line::from(title).dark_gray())
                            .chain(
                                reached
                                    .into_iter()
                                    .map(|id| Line::from(reference(self, id, "", size))),
                            )
                            .collect::<Vec<_>>(),
                    )
                    .render(area, buf);
                };
                column(up, above, left, &mut *buf);
                column(down, below, right, &mut *buf);
                let block = Block::new()
                    .borders(Borders::LEFT | Borders::RIGHT)
                    .border_style(Style::new().dark_gray());
                let inner = block.inner(middle);
                block.render(middle, buf);
                let [top, rest] =
                    Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
                Line::from(shown.as_ref().map_or("", |(_, _, shape)| shape.name))
                    .dark_gray()
                    .render(top, buf);
                let size = widths(self, members.iter().map(String::as_str));
                StatefulWidget::render(
                    List::new(members.iter().map(|member| {
                        ListItem::new(Line::from(reference(self, member, "", size)))
                    }))
                    .highlight_style(lit),
                    rest,
                    buf,
                    &mut ListState::default().with_selected(screen.selected),
                );
            }
        }

        let pane = Block::new()
            .borders(Borders::LEFT)
            .border_style(Style::new().dark_gray());
        let ring = pane.inner(side);
        pane.render(side, buf);
        let inside = ring.inner(Margin {
            horizontal: 1,
            vertical: 1,
        });
        let length = self.store.chars().count();
        let room = usize::from(inside.width);
        Line::from(if length > room {
            format!(
                "…{}",
                self.store
                    .chars()
                    .skip((length + 1).saturating_sub(room))
                    .collect::<String>()
            )
        } else {
            self.store.clone()
        })
        .dark_gray()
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
        let details: Vec<Detail> = screen
            .member()
            .map_or_else(Vec::new, |member| detail(self, &member))
            .into_iter()
            .map(|row| match row.kind {
                Kind::Gap | Kind::Text => row,
                Kind::Member(_) => Detail {
                    line: Line::from(
                        row.line
                            .spans
                            .into_iter()
                            .fold(
                                (Vec::new(), usize::from(inside.width)),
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
                            )
                            .0,
                    ),
                    kind: row.kind,
                },
            })
            .collect();
        let cursor = match self.pane {
            Pane::Detail(row) => stop(&details, row),
            Pane::List => None,
        };
        let heights: Vec<usize> = details
            .iter()
            .map(|row| {
                Paragraph::new(row.line.clone())
                    .wrap(Wrap { trim: false })
                    .line_count(inside.width)
            })
            .collect();
        let height = usize::from(inside.height);
        let top = cursor.map_or(0, |cursor| {
            let middle = (0..cursor).rev().fold(cursor, |top, at| {
                if top == at + 1
                    && heights.iter().skip(at).take(cursor - at).sum::<usize>() <= height / 2
                {
                    at
                } else {
                    top
                }
            });
            (0..=middle)
                .find(|at| heights.iter().skip(*at).sum::<usize>() <= height)
                .unwrap_or(middle)
        });
        Paragraph::new(
            details
                .into_iter()
                .enumerate()
                .skip(top)
                .map(|(at, row)| {
                    if Some(at) == cursor {
                        row.line.reversed()
                    } else {
                        row.line
                    }
                })
                .collect::<Vec<_>>(),
        )
        .wrap(Wrap { trim: false })
        .render(inside, buf);

        let assigning = self
            .assigning
            .iter()
            .map(|claim| crate::label(reconciliation, claim))
            .collect::<Vec<_>>()
            .join(" ");
        match &self.mode {
            Mode::Prompt(prompt) => Line::from(
                [Span::raw(format!(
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
                            format!("revise {}", crate::label(reconciliation, claim))
                        }
                        Purpose::Trust =>
                            format!("trust in the tag {} the machine files, by path", self.tag),
                        Purpose::Assign => {
                            format!("assign {assigning} to the machine file, by path")
                        }
                    }
                ))
                .bold()]
                .into_iter()
                .chain([Span::raw(prompt.text.clone()), Span::raw("▏")])
                .chain(
                    prompt
                        .error
                        .iter()
                        .map(|error| Span::raw(format!("  {error}")).red()),
                )
                .collect::<Vec<_>>(),
            ),
            Mode::Normal => match (&self.message, self.pane, self.assigning.is_empty()) {
                (Some(Ok(told)), _, _) => Line::from(told.clone()),
                (Some(Err(failed)), _, _) => Line::from(failed.clone()).red(),
                (None, _, false) => Line::from(format!(
                    "Enter assigns {assigning} to the machine · P a machine's file · Esc leaves"
                ))
                .dark_gray(),
                (None, Pane::List, true) => Line::from(
                    "Enter in · Tab across · l detail · Space focus · n narrow · v rendering · ? keys",
                )
                .dark_gray(),
                (None, Pane::Detail(_), true) => {
                    Line::from("j k rows · Enter in · h list · ? keys").dark_gray()
                }
            },
        }
        .render(status, buf);
        if matches!(self.mode, Mode::Normal) {
            let crossing = if let Drawn::Matrix(_, pairs) = &screen.drawn {
                screen
                    .member()
                    .zip(screen.columns.get(screen.column))
                    .map(|(row, column)| {
                        format!(
                            "{} · ",
                            [
                                crate::label(reconciliation, &row),
                                crate::label(reconciliation, column),
                                crossed(&self.read.wide, pairs, &row, column).to_owned(),
                            ]
                            .into_iter()
                            .filter(|word| !word.is_empty())
                            .collect::<Vec<_>>()
                            .join(" ")
                        )
                    })
            } else {
                None
            };
            Line::from(format!(
                "{}{}",
                crossing.unwrap_or_default(),
                screen.selected.map_or_else(String::new, |at| {
                    format!("{} of {}", at + 1, screen.nodes.len())
                })
            ))
            .dark_gray()
            .right_aligned()
            .render(status, buf);
        }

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
            let columns: Vec<Vec<Line<'static>>> = listed
                .chunks(rows.max(1))
                .map(|keys| {
                    keys.iter()
                        .map(|key| {
                            Line::from(vec![
                                Span::raw(format!(" {:<label$}", key.label)).bold(),
                                Span::raw(key.help),
                            ])
                        })
                        .collect()
                })
                .collect();
            let block = Block::new()
                .borders(Borders::TOP)
                .border_style(Style::new().dark_gray())
                .title(match self.shift {
                    Shift::Unreported => " keys ",
                    Shift::Released => " keys; hold Shift for the capitals ",
                    Shift::Held => " keys with Shift held ",
                });
            let inner = block.inner(help);
            block.render(help, buf);
            Layout::horizontal(columns.iter().map(|_| Constraint::Fill(1)))
                .split(inner)
                .iter()
                .zip(columns)
                .for_each(|(column, lines)| Paragraph::new(lines).render(*column, buf));
        }
    }
}
