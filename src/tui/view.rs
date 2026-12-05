use super::{
    Drawn, KEYS, Mode, Pane, Purpose, RENDERINGS, SHAPES, Shift, State, Time, active, rendering,
    screen, shapes,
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

pub(crate) fn reference(state: &State, member: &str, before: &str) -> Vec<Span<'static>> {
    let reconciliation = &state.read.reconciliation;
    let wide = &state.read.wide;
    let among = |set: &str| {
        reconciliation
            .sets
            .get(set)
            .is_some_and(|members| members.contains(member))
    };
    let first = TRUTH.iter().map(|(word, _)| word.len()).max().unwrap_or(0);
    let second = WORK.iter().map(|word| word.len()).max().unwrap_or(0);
    let counted = |pairs: &BTreeSet<(String, String)>, noun: &str| {
        let count = pairs.iter().filter(|(_, by)| by == member).count();
        if count == 1 {
            format!("1 {noun}")
        } else {
            format!("{count} {noun}s")
        }
    };
    if reconciliation.claims.contains_key(member) {
        let truth = TRUTH.iter().find(|(set, _)| among(set));
        vec![
            Span::styled(
                format!("{:<first$} ", truth.map_or("", |(word, _)| word)),
                Style::new().fg(truth.map_or(Color::Reset, |(_, color)| *color)),
            ),
            Span::raw(format!(
                "{:<second$} ",
                WORK.iter().find(|set| among(set)).copied().unwrap_or("")
            )),
            Span::raw(before.to_owned()).dark_gray(),
            mark(
                state,
                member,
                format!("{} ", crate::label(reconciliation, member)),
            ),
            Span::raw(
                super::stated(reconciliation, member)
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
            ),
        ]
    } else {
        vec![
            Span::raw(format!(
                "{:<first$} ",
                if reconciliation.machines.contains(member) {
                    "trusted"
                } else {
                    ""
                }
            )),
            Span::raw(format!(
                "{:<second$} ",
                if wide.bytes.contains_key(member) {
                    "bytes"
                } else {
                    "no bytes"
                }
            )),
            Span::raw(before.to_owned()).dark_gray(),
            mark(state, member, format!("{} ", crate::abbrev(member))),
            Span::raw(format!(
                "{}{} {} {}",
                if state.read.person.as_deref() == Some(member) {
                    "yours "
                } else {
                    ""
                },
                counted(&wide.assignment, "claim"),
                counted(&wide.accept, "accept"),
                counted(&wide.reject, "reject")
            )),
        ]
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
    let refer = |to: &str, lead: Vec<Span<'static>>| Detail {
        line: Line::from(
            lead.into_iter()
                .chain(reference(state, to, ""))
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
    let paired = |pair: &(String, String)| {
        Span::raw(format!(
            "{:<9} ",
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
        ))
    };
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
                    .flat_map(|(name, shape)| {
                        let ends = |end: fn(&(String, String)) -> (&String, &String)| {
                            let far: BTreeSet<&String> = reconciliation
                                .relation(&name.to_string())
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
                    .map(|pair| refer(&pair.1, vec![paired(pair)]))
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
                    .map(|pair| refer(&pair.0, vec![paired(pair)]))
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
        let screen = screen(self);
        let reconciliation = &self.read.reconciliation;
        let shown = active(self);
        let sides: BTreeSet<&str> = [self.here.name, self.there.name].into();
        let query = Line::from(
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
                        .map(|(index, (name, _))| {
                            let span = Span::raw(format!(" {name} "));
                            if shown.as_ref().is_some_and(|(at, _, _)| *at == index) {
                                span.bold()
                            } else {
                                span.dark_gray()
                            }
                        }),
                )
                .chain([
                    Span::raw(format!(
                        " · {}   ",
                        shown
                            .as_ref()
                            .and_then(|(_, _, shape)| RENDERINGS.get(rendering(&self.here, shape)))
                            .map_or("", |rendering| rendering.name)
                    )),
                    Span::raw(self.here.query.term().to_string()),
                ])
                .collect::<Vec<_>>(),
        );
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

        let empty = Paragraph::new("Nothing here. C makes a claim.").dark_gray();
        match &screen.drawn {
            Drawn::Failed(error) => Paragraph::new(error.as_str())
                .red()
                .wrap(Wrap { trim: false })
                .render(list, buf),
            Drawn::Rows(rows) if rows.is_empty() => empty.render(list, buf),
            Drawn::Layers(layers) if layers.placed.is_empty() => empty.render(list, buf),
            Drawn::Layers(layers) => {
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
            Drawn::Rows(rows) => StatefulWidget::render(
                List::new(rows.iter().map(|row| {
                    ListItem::new(Line::from(reference(self, &row.claim, &row.before)))
                }))
                .highlight_style(Style::new().add_modifier(Modifier::REVERSED)),
                list,
                buf,
                &mut ListState::default().with_selected(screen.selected),
            ),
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
            Line::from(screen.selected.map_or_else(String::new, |at| {
                format!("{} of {}", at + 1, screen.nodes.len())
            }))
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
