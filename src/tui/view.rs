use super::{Drawn, KEYS, Mode, Pane, Purpose, Shift, State, Time, screen, shapes};
use praxis_core::{Action, Reconciliation, Type, Verdict};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, List, ListItem, ListState, Paragraph, StatefulWidget, Widget, Wrap,
};
use std::collections::BTreeSet;

const SPINNER: [&str; 4] = ["◐", "◓", "◑", "◒"];
const FLIGHT: [Color; 2] = [Color::Cyan, Color::DarkGray];

const WORDS: [(&str, Color); 10] = [
    ("accepted", Color::Green),
    ("trusted", Color::Green),
    ("contested", Color::Yellow),
    ("revise", Color::Yellow),
    ("unsigned", Color::Blue),
    ("leased", Color::Cyan),
    ("focus", Color::Magenta),
    ("contradiction", Color::Red),
    ("in a contradiction", Color::Red),
    ("rejected", Color::Red),
];

fn words(state: &State, claim: &str) -> Vec<&'static str> {
    let reconciliation = &state.read.reconciliation;
    let member = |set: &str| {
        reconciliation
            .sets
            .get(set)
            .is_some_and(|members| members.contains(claim))
    };
    let leased = member("leased");
    let current = !member("replaced");
    [
        (
            true,
            match (current, member("accepted")) {
                (false, _) => "replaced",
                (true, true) => "accepted",
                (true, false) => "not accepted",
            },
        ),
        (current && member("contested"), "contested"),
        (current && member("contradiction"), "in a contradiction"),
        (!leased && member("unsigned"), "unsigned"),
        (leased, "leased"),
        (state.focused.contains(claim), "focus"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, word)| word)
    .collect()
}

fn ended(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Accept => "accepted",
        Verdict::Reject => "rejected",
    }
}

fn word(text: String, otherwise: Style) -> Span<'static> {
    let style = WORDS
        .iter()
        .find(|(word, _)| text.trim_end() == *word || text.starts_with(&format!("{word} ")))
        .map_or(otherwise, |(_, color)| Style::new().fg(*color));
    Span::styled(text, style)
}

pub(crate) enum Kind {
    Gap,
    Text,
}

pub(crate) struct Detail {
    pub(crate) line: Line<'static>,
    pub(crate) kind: Kind,
}

fn signed(reconciliation: &Reconciliation, pair: &(String, String)) -> &'static str {
    match (
        reconciliation.accept.contains(pair),
        reconciliation.reject.contains(pair),
        reconciliation.lease.contains(pair),
    ) {
        (true, true, _) => "contested",
        (true, false, _) => "accepted",
        (false, true, _) => "rejected",
        (false, false, true) => "leased",
        (false, false, false) => "unsigned",
    }
}

pub(crate) fn detail(state: &State, claim: &str) -> Vec<Detail> {
    let reconciliation = &state.read.reconciliation;
    let shapes = shapes(&state.read.reconciliation);
    let text = |line: Line<'static>| Detail {
        line,
        kind: Kind::Text,
    };
    let gap = |line: Line<'static>| Detail {
        line,
        kind: Kind::Gap,
    };
    let heading = |title: &'static str| [gap(Line::from("")), gap(Line::from(title).bold())];
    let nothing = || gap(Line::from("—").dark_gray());
    let words = words(state, claim);
    let statement = super::stated(reconciliation, claim);
    let gutter = shapes
        .iter()
        .map(|(name, _)| name.to_string().chars().count())
        .chain(["assigned".len()])
        .max()
        .unwrap_or(0)
        + 1;
    let assigned: Vec<Span<'static>> = reconciliation
        .assignment
        .iter()
        .filter(|(on, _)| on == claim)
        .enumerate()
        .flat_map(|(index, pair)| {
            (index > 0)
                .then(|| Span::raw(" · ").dark_gray())
                .into_iter()
                .chain([
                    Span::raw(format!("{} ", crate::short(&pair.1))),
                    word(signed(reconciliation, pair).to_owned(), Style::new()),
                ])
        })
        .collect();
    let assigns: BTreeSet<&String> = reconciliation
        .actions
        .iter()
        .filter(|action| matches!(&action.r#type, Type::Assign { claim: on, .. } if on == claim))
        .map(|action| &action.id)
        .collect();
    std::iter::once(text(Line::from(
        [
            Span::raw(crate::label(reconciliation, claim)).bold(),
            Span::raw("  "),
        ]
        .into_iter()
        .chain(words.iter().enumerate().flat_map(|(index, state)| {
            (index > 0)
                .then(|| Span::raw(" · ").dark_gray())
                .into_iter()
                .chain([word((*state).to_owned(), Style::new().dark_gray())])
        }))
        .collect::<Vec<_>>(),
    )))
    .chain([gap(Line::from(""))])
    .chain(
        statement
            .lines()
            .map(|line| text(Line::from(line.to_owned()))),
    )
    .chain([
        gap(Line::from("")),
        text(Line::from(vec![
            Span::raw(format!("{:<gutter$}", "id")).dark_gray(),
            Span::raw(claim.to_owned()),
        ])),
    ])
    .chain(shapes.iter().map(|(name, shape)| {
        let related = reconciliation.relation(&name.to_string());
        let forward: BTreeSet<&str> = related
            .into_iter()
            .flatten()
            .filter(|(from, _)| from == claim)
            .map(|(_, to)| to.as_str())
            .collect();
        let backward: BTreeSet<&str> = related
            .into_iter()
            .flatten()
            .filter(|(_, to)| to == claim)
            .map(|(from, _)| from.as_str())
            .collect();
        text(Line::from(vec![
            Span::raw(format!("{:<gutter$}", name.to_string())).dark_gray(),
            Span::raw(format!(
                "{} {} · {} {}",
                shape.forward,
                ids(reconciliation, &forward),
                shape.backward,
                ids(reconciliation, &backward)
            )),
        ]))
    }))
    .chain([text(Line::from(
        [Span::raw(format!("{:<gutter$}", "assigned")).dark_gray()]
            .into_iter()
            .chain(if assigned.is_empty() {
                vec![Span::raw("—")]
            } else {
                assigned
            })
            .collect::<Vec<_>>(),
    ))])
    .chain(heading("history"))
    .chain(
        reconciliation
            .actions
            .iter()
            .filter(|action| match &action.r#type {
                Type::Claim { claim: made } => {
                    made == claim
                        || reconciliation.claims.get(made).is_some_and(|entry| {
                            entry.premises.contains(claim)
                                || entry.conclusion.as_deref() == Some(claim)
                        })
                }
                Type::Revise {
                    revision,
                    supersedes,
                } => revision == claim || supersedes.contains(claim),
                Type::Sign { claim: on, .. } | Type::Assign { claim: on, .. } => on == claim,
                Type::Withdraw { assigns: removed } => !removed.is_disjoint(
                    &assigns
                        .iter()
                        .map(|assign| (*assign).clone())
                        .collect::<BTreeSet<String>>(),
                ),
            })
            .map(|action| {
                text(Line::from(vec![
                    Span::raw(format!("{} ", crate::short(&action.id))).dark_gray(),
                    word(format!("{:<9}", action.r#type.word()), Style::new()),
                    Span::raw(change(reconciliation, action)),
                ]))
            }),
    )
    .chain(heading("signed verdicts"))
    .chain({
        let shown: Vec<Detail> = reconciliation
            .actions
            .iter()
            .rev()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim: on,
                    machine,
                    verdict,
                } if on == claim => Some(text(Line::from(vec![
                    Span::raw(format!("{}  ", crate::short(machine))),
                    word(ended(*verdict).to_owned(), Style::new()),
                    Span::raw(format!("  key {}", crate::short(&action.key))).dark_gray(),
                    if reconciliation.machines.contains(machine)
                        && reconciliation.keys.contains(&action.key)
                    {
                        Span::raw("")
                    } else {
                        Span::raw("  not counted here").dark_gray()
                    },
                ]))),
                Type::Claim { .. }
                | Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. }
                | Type::Sign { .. } => None,
            })
            .collect();
        if shown.is_empty() {
            vec![nothing()]
        } else {
            shown
        }
    })
    .collect()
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

fn ids(reconciliation: &Reconciliation, set: &BTreeSet<&str>) -> String {
    let listed: Vec<String> = reconciliation
        .order
        .iter()
        .filter(|id| set.contains(id.as_str()))
        .map(|id| crate::label(reconciliation, id))
        .collect();
    if listed.is_empty() {
        "—".to_owned()
    } else {
        listed.join(" ")
    }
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
            crate::short(machine),
            ended(*verdict)
        ),
        Type::Assign { claim, machine } => format!(
            "{} to {}",
            crate::label(reconciliation, claim),
            crate::short(machine)
        ),
        Type::Withdraw { assigns } => assigns
            .iter()
            .map(|assign| crate::short(assign))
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
        let screen = screen(self);
        let shapes = shapes(&self.read.reconciliation);
        let reconciliation = &self.read.reconciliation;
        let member = |set: &str, claim: &String| {
            reconciliation
                .sets
                .get(set)
                .is_some_and(|members| members.contains(claim))
        };

        let machines = super::machines(&self.read);
        let current = self.relation.checked_rem(shapes.len());
        let query = if self.pane == Pane::Machines {
            Line::from(vec![
                Span::raw(" machines ").reversed(),
                Span::raw(format!(
                    "  the tag {} trusts {} of {}",
                    self.tag,
                    machines
                        .iter()
                        .filter(|machine| reconciliation.machines.contains(*machine))
                        .count(),
                    machines.len()
                )),
            ])
        } else {
            Line::from(
                shapes
                    .iter()
                    .enumerate()
                    .map(|(index, (name, _))| {
                        let span = Span::raw(format!(" {name} "));
                        if Some(index) == current {
                            span.reversed()
                        } else {
                            span.dark_gray()
                        }
                    })
                    .chain([Span::raw("  "), Span::raw(self.query.term().to_string())])
                    .collect::<Vec<_>>(),
            )
        };
        let tag = format!("tag {}", self.tag);
        let badge = match &self.time {
            Time::Live => Span::raw(format!(
                "{tag} · live {}",
                reconciliation
                    .actions
                    .last()
                    .map_or_else(|| "empty".to_owned(), |action| crate::short(&action.id))
            ))
            .dark_gray(),
            Time::At(action) => Span::raw(format!(
                "{tag} · at {} of {}, read-only",
                crate::short(action),
                self.actions
                    .last()
                    .map_or_else(String::new, |last| crate::short(last))
            ))
            .black()
            .on_yellow(),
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
                            [
                                Span::raw(" "),
                                word(entry.r#type.word().to_owned(), Style::new()),
                                Span::raw(format!(" {}", change(reconciliation, entry))),
                            ]
                        })
                        .into_iter()
                        .flatten(),
                )
                .collect::<Vec<_>>(),
        );
        let width = |line: &Line| u16::try_from(line.width()).unwrap_or(u16::MAX);
        let placed = Line::from(
            std::iter::once(Span::raw(format!("{}  ", self.store)).dark_gray())
                .chain(clock.spans.iter().cloned())
                .collect::<Vec<_>>(),
        );
        let clock = if width(&query)
            .saturating_add(1)
            .saturating_add(width(&placed))
            <= bar.width
        {
            placed
        } else {
            clock
        };
        let start = bar
            .width
            .saturating_sub(width(&clock))
            .max(width(&query).saturating_add(1))
            .min(bar.width.saturating_sub(width(&Line::from(badge))));
        query.render(bar, buf);
        clock.render(
            Rect {
                x: bar.x + start,
                width: bar.width - start,
                ..bar
            },
            buf,
        );

        let under = super::machine_under(self);
        let wide = &self.read.wide;
        let counted = |count: usize, noun: &str| {
            if count == 1 {
                format!("1 {noun}")
            } else {
                format!("{count} {noun}s")
            }
        };
        let empty = Paragraph::new("No claims here. C makes one.").dark_gray();
        match &screen.drawn {
            _ if self.pane == Pane::Machines => StatefulWidget::render(
                List::new(machines.iter().map(|machine| {
                    let of = |pairs: &BTreeSet<(String, String)>| {
                        pairs.iter().filter(|(_, by)| by == machine).count()
                    };
                    ListItem::new(Line::from(vec![
                        word(
                            format!(
                                "{:<8}",
                                if reconciliation.machines.contains(machine) {
                                    "trusted"
                                } else {
                                    ""
                                }
                            ),
                            Style::new(),
                        ),
                        Span::raw(format!(" {}  ", crate::short(machine))),
                        Span::raw(format!(
                            "{:<10}",
                            if wide.bytes.contains_key(machine) {
                                "bytes"
                            } else {
                                "no bytes"
                            }
                        ))
                        .dark_gray(),
                        Span::raw(format!(
                            "{} · {} · {}",
                            counted(of(&wide.assignment), "claim"),
                            counted(of(&wide.accept), "accept"),
                            counted(of(&wide.reject), "reject")
                        )),
                        Span::raw(if self.read.person.as_ref() == Some(machine) {
                            "  yours"
                        } else {
                            ""
                        })
                        .magenta(),
                    ]))
                }))
                .highlight_style(Style::new().add_modifier(Modifier::REVERSED)),
                list,
                buf,
                &mut ListState::default().with_selected(under.as_ref().map(|(at, _)| *at)),
            ),
            Drawn::Failed(error) => Paragraph::new(error.as_str())
                .red()
                .wrap(Wrap { trim: false })
                .render(list, buf),
            Drawn::Rows(rows) if rows.is_empty() => empty.render(list, buf),
            Drawn::Layers(layers) if layers.placed.is_empty() => empty.render(list, buf),
            Drawn::Layers(layers) => {
                let cursor = screen.claim();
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
                        let label = Line::from(Span::styled(
                            format!(" {} ", crate::label(reconciliation, &placed.claim)),
                            Style::new().fg([
                                ("replaced", Color::DarkGray),
                                ("contradiction", Color::Red),
                                ("contested", Color::Yellow),
                                ("accepted", Color::Green),
                            ]
                            .into_iter()
                            .find(|(set, _)| member(set, &placed.claim))
                            .map_or(Color::Reset, |(_, color)| color)),
                        ));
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
            Drawn::Rows(rows) => StatefulWidget::render(
                List::new(rows.iter().map(|row| {
                    let claim = &row.claim;
                    ListItem::new(Line::from(
                        [Span::raw(row.before.clone()).dark_gray()]
                            .into_iter()
                            .chain(words(self, claim).into_iter().enumerate().flat_map(
                                |(index, state)| {
                                    [
                                        match (state, index) {
                                            ("leased", _) => Span::styled(
                                                SPINNER
                                                    .get(self.tick % SPINNER.len())
                                                    .copied()
                                                    .unwrap_or(" "),
                                                Style::new().cyan(),
                                            ),
                                            ("not accepted", _) => Span::raw(" ".repeat(8)),
                                            (_, 0) => word(format!("{state:<8}"), Style::new()),
                                            (_, _) => word(state.to_owned(), Style::new()),
                                        },
                                        Span::raw(" "),
                                    ]
                                },
                            ))
                            .chain([
                                Span::raw(format!("{} ", crate::label(reconciliation, claim)))
                                    .dark_gray(),
                                Span::raw(
                                    super::stated(reconciliation, claim)
                                        .lines()
                                        .next()
                                        .unwrap_or_default()
                                        .to_owned(),
                                ),
                            ])
                            .collect::<Vec<_>>(),
                    ))
                }))
                .highlight_style(Style::new().add_modifier(Modifier::REVERSED)),
                list,
                buf,
                &mut ListState::default().with_selected(
                    screen
                        .selected
                        .and_then(|index| screen.nodes.get(index))
                        .map(|(row, _)| *row),
                ),
            ),
        }

        let pane = Block::new()
            .borders(Borders::LEFT)
            .border_style(Style::new().dark_gray());
        let ring = pane.inner(side);
        pane.render(side, buf);
        if self.pane != Pane::Machines
            && screen.claim().is_some_and(|claim| member("leased", &claim))
        {
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(
                    Style::new().fg(FLIGHT
                        .get(self.tick % FLIGHT.len())
                        .copied()
                        .unwrap_or(Color::Cyan)),
                )
                .title(format!(
                    " {} leased ",
                    SPINNER
                        .get(self.tick % SPINNER.len())
                        .copied()
                        .unwrap_or(" ")
                ))
                .render(ring, buf);
        }
        let details = match (self.pane, &under) {
            (Pane::Machines, None) => Vec::new(),
            (Pane::Machines, Some((_, machine))) => {
                let line = |line: Line<'static>| Detail {
                    line,
                    kind: Kind::Text,
                };
                let judged: Vec<&(String, String)> = wide
                    .assignment
                    .union(&wide.accept)
                    .chain(&wide.reject)
                    .filter(|(_, by)| by == machine)
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                [
                    line(Line::from(
                        [
                            Some(Span::raw(crate::short(machine)).bold()),
                            Some(Span::raw("  ")),
                            Some(if reconciliation.machines.contains(machine) {
                                word("trusted".to_owned(), Style::new())
                            } else {
                                Span::raw("not trusted").dark_gray()
                            }),
                            Some(Span::raw(format!(" in the tag {}", self.tag)).dark_gray()),
                            (self.read.person.as_ref() == Some(machine))
                                .then(|| Span::raw(" · yours").magenta()),
                        ]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>(),
                    )),
                    line(Line::from("")),
                    line(Line::from("hash").dark_gray()),
                    line(Line::from(machine.clone())),
                    line(Line::from("")),
                    line(Line::from("bytes").dark_gray()),
                    line(Line::from(if wide.bytes.contains_key(machine) {
                        "in the store: a worker that trusts the machine runs it"
                    } else {
                        "not in the store: no worker runs it; P brings its file in"
                    })),
                    line(Line::from("")),
                    line(
                        Line::from(format!(
                            "{}, read with the tag's keys",
                            counted(judged.len(), "claim")
                        ))
                        .bold(),
                    ),
                ]
                .into_iter()
                .chain(wide.order.iter().filter_map(|claim| {
                    judged.iter().find(|(on, _)| on == claim).map(|pair| {
                        line(Line::from(vec![
                            Span::raw(format!("{:<6} ", crate::label(reconciliation, claim)))
                                .dark_gray(),
                            word(format!("{:<9} ", signed(wide, pair)), Style::new()),
                            Span::raw(
                                super::stated(reconciliation, claim)
                                    .lines()
                                    .next()
                                    .unwrap_or_default()
                                    .to_owned(),
                            ),
                        ]))
                    })
                }))
                .collect()
            }
            (Pane::List | Pane::Detail(_), _) => screen
                .claim()
                .map_or_else(Vec::new, |claim| detail(self, &claim)),
        };
        let inside = ring.inner(Margin {
            horizontal: 1,
            vertical: 1,
        });
        let cursor = match self.pane {
            Pane::Detail(row) => stop(&details, row),
            Pane::List | Pane::Machines => None,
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
                (None, Pane::List, _) => Line::from(
                    "Enter detail · Space focus · M assign · A judge · W work · m machines · ? keys",
                )
                .dark_gray(),
                (None, Pane::Detail(_), _) => Line::from("j k rows · Esc claims · ? keys").dark_gray(),
                (None, Pane::Machines, true) => Line::from(
                    "T trust or distrust · P trust a machine's file · Esc claims · ? keys",
                )
                .dark_gray(),
                (None, Pane::Machines, false) => Line::from(format!(
                    "Enter assigns {assigning} · T trust or distrust · P assign a machine's file · Esc claims"
                ))
                .dark_gray(),
            },
        }
        .render(status, buf);
        if matches!(self.mode, Mode::Normal) {
            let (at, of) = match self.pane {
                Pane::Machines => (under.as_ref().map(|(at, _)| *at), machines.len()),
                Pane::List | Pane::Detail(_) => (screen.selected, screen.nodes.len()),
            };
            Line::from(at.map_or_else(String::new, |at| format!("{} of {of}", at + 1)))
                .dark_gray()
                .right_aligned()
                .render(status, buf);
        }

        if self.help {
            let listed: Vec<_> =
                KEYS.iter()
                    .filter(|key| {
                        let typed_with_shift = key.codes.iter().any(|code| {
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
