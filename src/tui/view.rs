use super::{Drawn, KEYS, Mode, Pane, Purpose, Shift, State, Time, screen, shapes};
use praxis_core::{Act, Event, Graph};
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
    ("contested", Color::Yellow),
    ("revise", Color::Yellow),
    ("pending", Color::Blue),
    ("leased", Color::Cyan),
    ("in flight", Color::Cyan),
    ("focus", Color::Magenta),
    ("contradiction", Color::Red),
    ("in a contradiction", Color::Red),
    ("exit", Color::Red),
];

fn words(state: &State, claim: &str) -> Vec<&'static str> {
    let graph = &state.read.graph;
    let reading = graph.reading.get(claim);
    let member = |set: &str| {
        graph
            .sets
            .get(set)
            .is_some_and(|members| members.contains(claim))
    };
    let leased = member("leased");
    [
        (
            true,
            reading.map_or("replaced", |reading| {
                if reading.accepted {
                    "accepted"
                } else {
                    "not accepted"
                }
            }),
        ),
        (
            reading.is_some_and(|reading| reading.contested),
            "contested",
        ),
        (
            reading.is_some_and(|reading| reading.contradiction),
            "in a contradiction",
        ),
        (!leased && member("pending"), "pending"),
        (leased, "in flight"),
        (state.focused.contains(claim), "focus"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, word)| word)
    .collect()
}

fn ended(code: i32) -> String {
    if code == 0 {
        "accepted".to_owned()
    } else {
        format!("exit {code}")
    }
}

fn word(text: String, otherwise: Style) -> Span<'static> {
    let style = WORDS
        .iter()
        .find(|(word, _)| text.trim_end() == *word || text.starts_with(&format!("{word} ")))
        .map_or(otherwise, |(_, color)| Style::new().fg(*color));
    Span::styled(text, style)
}

fn age(now: i64, ts: &str) -> String {
    let field = |from: usize, to: usize| ts.get(from..to).and_then(|text| text.parse::<i64>().ok());
    let then = (|| {
        let (year, month, day) = (field(0, 4)?, field(5, 7)?, field(8, 10)?);
        let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
        let year = if month <= 2 { year - 1 } else { year };
        let era = year.div_euclid(400);
        let of_era = year - era * 400;
        let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
        Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
    })();
    then.map_or_else(
        || ts.to_owned(),
        |then| {
            let seconds = (now - then).max(0);
            [(86_400, "d"), (3_600, "h"), (60, "m")]
                .into_iter()
                .find(|(unit, _)| seconds >= *unit)
                .map_or_else(
                    || format!("{seconds}s"),
                    |(unit, suffix)| format!("{}{suffix}", seconds / unit),
                )
        },
    )
}

pub(crate) enum Kind {
    Gap,
    Text,
    Work(String),
}

pub(crate) struct Detail {
    pub(crate) line: Line<'static>,
    pub(crate) kind: Kind,
}

pub(crate) fn detail(state: &State, claim: &str) -> Vec<Detail> {
    let graph = &state.read.graph;
    let shapes = shapes(&state.world);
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
    let statement = super::stated(graph, claim);
    let gutter = shapes
        .iter()
        .map(|(name, _)| name.to_string().chars().count())
        .chain(["pairs".len()])
        .max()
        .unwrap_or(0)
        + 1;
    let pairs: Vec<String> = graph
        .pairs
        .iter()
        .filter(|pair| pair.claim == claim)
        .map(|pair| crate::short(&pair.machine))
        .collect();
    std::iter::once(text(Line::from(
        [
            Span::raw(crate::label(graph, claim)).bold(),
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
        let related = state.world.relations.get(&name.to_string());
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
                ids(graph, &forward),
                shape.backward,
                ids(graph, &backward)
            )),
        ]))
    }))
    .chain([text(Line::from(vec![
        Span::raw(format!("{:<gutter$}", "pairs")).dark_gray(),
        Span::raw(if pairs.is_empty() {
            "—".to_owned()
        } else {
            pairs.join(" ")
        }),
    ]))])
    .chain(heading("history"))
    .chain(
        graph
            .events
            .iter()
            .filter(|event| match &event.act {
                Act::Claim { claim: made } => {
                    made == claim
                        || graph.claims.get(made).is_some_and(|parts| {
                            parts.premises.contains(claim)
                                || parts.conclusion.as_deref() == Some(claim)
                        })
                }
                Act::Revise { revision, of } => revision == claim || of == claim,
                Act::Execute { execution, .. } => graph
                    .executions
                    .iter()
                    .any(|done| done.id == *execution && done.claim == claim),
                Act::Assign { claim: on, .. } => on == claim,
                Act::Unassign { assigns } => graph.events.iter().any(|assigned| {
                    assigns.contains(&assigned.id)
                        && matches!(&assigned.act, Act::Assign { claim: on, .. } if on == claim)
                }),
                Act::Declare { .. } => false,
            })
            .map(|event| {
                text(Line::from(vec![
                    Span::raw(format!("{} ", crate::short(&event.id))).dark_gray(),
                    word(format!("{:<9}", event.act.word()), Style::new()),
                    Span::raw(change(graph, event, state.now)),
                ]))
            }),
    )
    .chain(heading("executions"))
    .chain({
        let shown: Vec<Detail> = graph
            .executions
            .iter()
            .rev()
            .filter(|execution| execution.claim == claim)
            .map(|execution| Detail {
                line: Line::from(vec![
                    Span::raw(format!("{} ", crate::short(&execution.machine))),
                    Span::raw(format!("{:>4}  ", age(state.now, &execution.time))).dark_gray(),
                    word(ended(execution.code), Style::new()),
                    if graph.counted.contains(&execution.id) {
                        Span::raw("")
                    } else {
                        Span::raw("  not counted here").dark_gray()
                    },
                ]),
                kind: Kind::Work(execution.id.clone()),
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

fn ids(graph: &Graph, set: &BTreeSet<&str>) -> String {
    let listed: Vec<String> = graph
        .order
        .iter()
        .filter(|id| set.contains(id.as_str()))
        .map(|id| crate::label(graph, id))
        .collect();
    if listed.is_empty() {
        "—".to_owned()
    } else {
        listed.join(" ")
    }
}

fn change(graph: &Graph, event: &Event, now: i64) -> String {
    match &event.act {
        Act::Claim { claim } => format!(
            "{} {}",
            crate::label(graph, claim),
            super::stated(graph, claim)
                .lines()
                .next()
                .unwrap_or_default()
        ),
        Act::Revise { revision, of } => format!(
            "{} of {}",
            crate::label(graph, revision),
            crate::label(graph, of)
        ),
        Act::Execute { execution, .. } => graph
            .executions
            .iter()
            .find(|done| done.id == *execution)
            .map_or_else(String::new, |done| {
                format!(
                    "{} {} {} {}",
                    crate::label(graph, &done.claim),
                    crate::short(&done.machine),
                    ended(done.code),
                    age(now, &done.time)
                )
            }),
        Act::Assign { claim, machine } => format!(
            "{} to {}",
            crate::label(graph, claim),
            crate::short(machine)
        ),
        Act::Unassign { assigns } => assigns
            .iter()
            .map(|assign| crate::short(assign))
            .collect::<Vec<_>>()
            .join(" "),
        Act::Declare { environment } => crate::short(environment),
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
        let shapes = shapes(&self.world);
        let graph = &self.read.graph;

        let current = self.relation.checked_rem(shapes.len());
        let query = Line::from(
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
        );
        let environment = graph.environment.as_deref().map_or_else(
            || "no environment".to_owned(),
            |environment| format!("env {}", crate::short(environment)),
        );
        let badge = match &self.time {
            Time::Live => Span::raw(format!(
                "{environment} · live {}",
                graph
                    .event
                    .as_deref()
                    .map_or_else(|| "empty".to_owned(), crate::short)
            ))
            .dark_gray(),
            Time::At(event) => Span::raw(format!(
                "{environment} · at {} of {}, read-only",
                crate::short(event),
                self.line
                    .last()
                    .map_or_else(String::new, |head| crate::short(head))
            ))
            .black()
            .on_yellow(),
        };
        let clock = Line::from(
            [badge.clone()]
                .into_iter()
                .chain(
                    graph
                        .events
                        .iter()
                        .find(|entry| Time::At(entry.id.clone()) == self.time)
                        .map(|entry| {
                            [
                                Span::raw(" "),
                                word(entry.act.word().to_owned(), Style::new()),
                                Span::raw(format!(" {}", change(graph, entry, self.now))),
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

        let empty = Paragraph::new("No claims here. C makes one.").dark_gray();
        match &screen.drawn {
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
                            format!(" {} ", crate::label(graph, &placed.claim)),
                            Style::new().fg(match graph.reading.get(&placed.claim) {
                                None => Color::DarkGray,
                                Some(reading) if reading.contradiction => Color::Red,
                                Some(reading) if reading.contested => Color::Yellow,
                                Some(reading) if reading.accepted => Color::Green,
                                Some(_) => Color::Reset,
                            }),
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
                                            ("in flight", _) => Span::styled(
                                                SPINNER
                                                    .get(self.tick % SPINNER.len())
                                                    .copied()
                                                    .unwrap_or(" "),
                                                Style::new().cyan(),
                                            ),
                                            (_, 0) => word(format!("{state:<12}"), Style::new()),
                                            (_, _) => word(state.to_owned(), Style::new()),
                                        },
                                        Span::raw(" "),
                                    ]
                                },
                            ))
                            .chain([
                                Span::raw(format!("{} ", crate::label(graph, claim))).dark_gray(),
                                Span::raw(
                                    super::stated(graph, claim)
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
        if screen.claim().is_some_and(|claim| {
            graph
                .sets
                .get("leased")
                .is_some_and(|leased| leased.contains(&claim))
        }) {
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(
                    Style::new().fg(FLIGHT
                        .get(self.tick % FLIGHT.len())
                        .copied()
                        .unwrap_or(Color::Cyan)),
                )
                .title(format!(
                    " {} in flight ",
                    SPINNER
                        .get(self.tick % SPINNER.len())
                        .copied()
                        .unwrap_or(" ")
                ))
                .render(ring, buf);
        }
        let details = screen
            .claim()
            .map_or_else(Vec::new, |claim| detail(self, &claim));
        let inside = ring.inner(Margin {
            horizontal: 1,
            vertical: 1,
        });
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

        match &self.mode {
            Mode::Prompt(prompt) => Line::from(
                [Span::raw(format!(
                    "{}: ",
                    match &prompt.purpose {
                        Purpose::Query => "query".to_owned(),
                        Purpose::Search => "search".to_owned(),
                        Purpose::Claim => "new claim".to_owned(),
                        Purpose::Revise { claim } => {
                            format!("revise {}", crate::label(graph, claim))
                        }
                        Purpose::Declare => "machine files, by path".to_owned(),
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
            Mode::Normal => self.message.as_ref().map_or_else(
                || Line::from("? keys").dark_gray(),
                |message| Line::from(message.clone()).red(),
            ),
        }
        .render(status, buf);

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
