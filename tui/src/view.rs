//! Drawing a `State`: the query bar, the list drawn in the active relation,
//! the detail pane on the cursor's claim, the status line, and the help pane.
//! A pure function of the state; the shell hands it a frame's buffer.

use crate::{Drawn, End, KEYS, Mode, Pane, Purpose, SHAPES, Shift, State, Time, screen, shapes};
use praxis_core::query::{self, Name, Part, Structure};
use praxis_core::store::{self, Event, Snapshot};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, List, ListItem, ListState, Paragraph, StatefulWidget, Widget, Wrap,
};
use std::collections::BTreeSet;

// One glyph per dimension, candidates judged on screen (SPEC, TUI).
const OPEN: &str = "○";
const PROVED: &str = "◉";
const TRUE: &str = "●";
const SPINNER: [&str; 4] = ["◐", "◓", "◑", "◒"];
// Queued and not yet leased (PD58): the circle the spinner turns in, empty.
const QUEUED: &str = "◌";
const STALE: &str = "↻";
const SUPERSEDED: &str = "⊘";
const FOCUS: &str = "◆";
// The frame around the detail pane of a claim in flight, one color per tick:
// it pulses at the tick's pace (PD20). A candidate, judged on screen.
const FLIGHT: [Color; 2] = [Color::Cyan, Color::DarkGray];

// The words that carry meaning, each in one color wherever the screen prints
// it (P52): a state takes its glyph's color, and an event or a run's end
// takes the color of the state it makes; red is loss, truth or a proof taken
// away, a claim replaced, a run that failed. Every other word stays plain.
// The terminal's own sixteen colors, so a theme sets them. Candidates, judged
// on screen.
const WORDS: [(&str, Color); 16] = [
    ("true", Color::Green),
    ("accept", Color::Green),
    ("proved", Color::Yellow),
    ("prove", Color::Yellow),
    ("answered", Color::Yellow),
    ("stale", Color::Yellow),
    ("revise", Color::Yellow),
    ("queued", Color::Blue),
    ("leased", Color::Cyan),
    ("in flight", Color::Cyan),
    ("focus", Color::Magenta),
    ("superseded", Color::Red),
    ("reject", Color::Red),
    ("exit", Color::Red),
    ("signal", Color::Red),
    ("timeout", Color::Red),
];

// The text in its word's color, when the text is the word, padded or not, or
// begins with it (`exit 1`); else in `otherwise`.
fn word(text: String, otherwise: Style) -> Span<'static> {
    let style = WORDS
        .iter()
        .find(|(word, _)| text.trim_end() == *word || text.starts_with(&format!("{word} ")))
        .map_or(otherwise, |(_, color)| Style::new().fg(*color));
    Span::styled(text, style)
}

// A query's text as `parts` cuts it: a name the world knows in its word's
// color (`WORDS`), one it lacks red, so a typo shows as it is typed; the rest
// plain.
fn colored(text: &str, world: &Structure) -> Vec<Span<'static>> {
    query::parts(text)
        .into_iter()
        .map(|(part, piece)| match part {
            Part::Name
                if piece.parse::<Name>().is_ok_and(|name| {
                    world.sets.contains_key(&name) || world.relations.contains_key(&name)
                }) =>
            {
                word(piece, Style::new())
            }
            Part::Name => Span::styled(piece, Style::new().red()),
            Part::Space | Part::Paren | Part::Keyword | Part::All | Part::Literal => {
                Span::raw(piece)
            }
        })
        .collect()
}

// A blank takes no color: the cursor row's highlight reverses each cell's
// colors, and would paint a colored blank as a block.
fn flag(on: bool, glyph: &'static str, color: Color) -> Span<'static> {
    if on {
        Span::styled(glyph, Style::new().fg(color))
    } else {
        Span::raw(" ")
    }
}

// A claim's truth glyph, in its color.
fn truth(snapshot: &Snapshot, claim: &str) -> Span<'static> {
    match (
        snapshot.truth.contains(claim),
        snapshot.proof.contains_key(claim),
    ) {
        (true, _) => Span::raw(TRUE).green(),
        (false, true) => Span::raw(PROVED).yellow(),
        (false, false) => Span::raw(OPEN),
    }
}

pub(crate) fn request<'s>(state: &'s State, claim: &str) -> &'s str {
    state
        .read
        .snapshot
        .claims
        .iter()
        .find(|c| c.id == claim)
        .map_or("", |c| c.request.as_str())
}

// How long ago a store timestamp, `YYYY-MM-DDTHH:MM:SS.sssZ` in UTC, was
// at `now` (Unix seconds). Days since the epoch are Hinnant's
// `days_from_civil` ("chrono-Compatible Low-Level Date Algorithms").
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

/// What a row of the detail pane is to its cursor (P48): a gap it passes
/// over (a blank, a heading, a dash for nothing), text, or a run of a
/// machine on the claim, with its trace's hash.
pub(crate) enum Kind {
    Gap,
    Text,
    Work(String),
}

/// A row of the detail pane: what it draws, and what it is.
pub(crate) struct Detail {
    pub(crate) line: Line<'static>,
    pub(crate) kind: Kind,
}

/// The detail pane's rows on `claim`, inbox style: its states, request,
/// age, edges in each relation, history, work, and proof.
pub(crate) fn detail(state: &State, claim: &str) -> Vec<Detail> {
    let snapshot = &state.read.snapshot;
    let shapes = shapes(&state.world);
    let replaced: BTreeSet<&str> = snapshot
        .supersede
        .iter()
        .map(|(_, of)| of.as_str())
        .collect();
    let until = match state.time {
        Time::Live => i64::MAX,
        Time::At(seq) => seq,
    };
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
    let proved = snapshot.proof.contains_key(claim);
    let accepted = snapshot.truth.contains(claim);
    let words: Vec<&str> = [
        (accepted, "true"),
        (!accepted && proved, "proved"),
        (!accepted && !proved, "open"),
        (snapshot.stale.contains(claim), "stale"),
        (
            snapshot.queued.iter().any(|queued| queued == claim),
            "queued",
        ),
        (snapshot.leased.contains(claim), "in flight"),
        (replaced.contains(claim), "superseded"),
        (state.read.focus.contains(claim), "focus"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, word)| word)
    .collect();
    let created = snapshot
        .claims
        .iter()
        .find(|c| c.id == claim)
        .map_or_else(String::new, |c| age(state.now, &c.created));
    // The labels' column fits the longest label and a space; the seq column,
    // the log's last seq; the work's id column, the last id's.
    let gutter = shapes
        .iter()
        .map(|(name, _)| name.to_string().chars().count())
        .chain(["created".len()])
        .max()
        .unwrap_or(0)
        + 1;
    let digits = state
        .read
        .log
        .last()
        .map_or(1, |entry| entry.seq.to_string().len());
    let id_digits = state
        .read
        .work
        .last()
        .map_or(1, |execution| execution.id.to_string().len());
    // The claim's states, each in its word's color, the rest dim.
    std::iter::once(text(Line::from(
        [Span::raw(claim.to_owned()).bold(), Span::raw("  ")]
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
        request(state, claim)
            .lines()
            .map(|line| text(Line::from(line.to_owned()))),
    )
    .chain([
        gap(Line::from("")),
        text(Line::from(vec![
            Span::raw(format!("{:<gutter$}", "created")).dark_gray(),
            Span::raw(created),
        ])),
    ])
    .chain(shapes.iter().map(|(name, shape)| {
        let pairs = state.world.relations.get(name);
        let forward: BTreeSet<&str> = pairs
            .into_iter()
            .flatten()
            .filter(|(from, _)| from == claim)
            .map(|(_, to)| to.as_str())
            .collect();
        let backward: BTreeSet<&str> = pairs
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
                ids(snapshot, &forward),
                shape.backward,
                ids(snapshot, &backward)
            )),
        ]))
    }))
    .chain(heading("history"))
    .chain(
        state
            .read
            .log
            .iter()
            .filter(|entry| entry.seq <= until && entry.names().contains(claim))
            .map(|entry| {
                let on = (entry.claim != claim)
                    .then(|| format!("on {} ", entry.claim))
                    .unwrap_or_default();
                text(Line::from(vec![
                    Span::raw(format!("#{:<digits$} ", entry.seq)).dark_gray(),
                    // An age under 1000 days fits 4 characters.
                    Span::raw(format!("{:>4}  ", age(state.now, &entry.ts))).dark_gray(),
                    // The longest event type, `compose`, and a space.
                    word(format!("{:<8}", entry.event.kind()), Style::new()),
                    Span::raw(format!("{on}{}", change(&entry.event))),
                ]))
            }),
    )
    // The claim's work, newest first, since the pane clips its foot: each
    // execution's id, its machine's abbrev (PD47), how long ago it ended,
    // and how. In time mode, what had ended by event N.
    .chain(heading("work"))
    .chain({
        let shown: Vec<Detail> = state
            .read
            .work
            .iter()
            .rev()
            .filter(|execution| execution.claim == claim)
            .filter(|execution| match state.time {
                Time::Live => true,
                Time::At(seq) => state
                    .read
                    .log
                    .iter()
                    .find(|entry| entry.seq == seq)
                    .is_some_and(|entry| execution.ended <= entry.ts),
            })
            .map(|execution| {
                let machine = &execution.work.machine;
                Detail {
                    line: Line::from(vec![
                        Span::raw(format!("#{:<id_digits$} ", execution.id)).dark_gray(),
                        Span::raw(format!("{} ", machine.get(..6).unwrap_or(machine))),
                        Span::raw(format!("{:>4}  ", age(state.now, &execution.ended))).dark_gray(),
                        word(
                            match execution.end {
                                store::End::Answered => "answered".to_owned(),
                                store::End::Exit(code) => format!("exit {code}"),
                                store::End::Signal(signal) => format!("signal {signal}"),
                                store::End::Timeout(code) => format!("timeout {code}"),
                            },
                            Style::new(),
                        ),
                    ]),
                    kind: Kind::Work(execution.work.trace.clone()),
                }
            })
            .collect();
        if shown.is_empty() {
            vec![nothing()]
        } else {
            shown
        }
    })
    // The proof last, whole.
    .chain(heading("proof"))
    .chain(state.read.proofs.get(claim).map_or_else(
        || vec![nothing()],
        |bytes| {
            String::from_utf8_lossy(bytes)
                .lines()
                .map(|line| text(Line::from(line.to_owned())))
                .collect()
        },
    ))
    .collect()
}

/// The row the detail pane's cursor stands on, given the row it was put on:
/// the last row at or before it that is no gap, else the first that is none;
/// none for rows of gaps alone.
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

// The claims in `set`, in creation order.
fn ids(snapshot: &Snapshot, set: &BTreeSet<&str>) -> String {
    let listed: Vec<&str> = snapshot
        .claims
        .iter()
        .map(|claim| claim.id.as_str())
        .filter(|id| set.contains(id))
        .collect();
    if listed.is_empty() {
        "—".to_owned()
    } else {
        listed.join(" ")
    }
}

// What an event changed, after its type and claim: a request's first line;
// a compose's new claims, then its edges, each relation's grouped by the
// claim they point at; a proof's answer's hash, abbreviated as git abbreviates one,
// to 7 digits (`core.abbrev`'s default).
fn change(event: &Event) -> String {
    match event {
        Event::Claim { request } | Event::Revise { request } => {
            request.lines().next().unwrap_or_default().to_owned()
        }
        Event::Compose {
            claims,
            parts,
            deps,
            supersedes,
        } => claims
            .first()
            .map(|_| {
                format!(
                    "+ {}",
                    claims
                        .iter()
                        .map(|(id, _)| id.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            })
            .into_iter()
            .chain(
                [("part", parts), ("dep", deps), ("supersede", supersedes)]
                    .into_iter()
                    .flat_map(|(name, edges)| {
                        let words = SHAPES
                            .iter()
                            .find(|shape| shape.name == name)
                            .map_or(name, |shape| shape.forward);
                        edges
                            .iter()
                            .fold(Vec::<&str>::new(), |seen, (_, to)| {
                                if seen.contains(&to.as_str()) {
                                    seen
                                } else {
                                    seen.into_iter().chain([to.as_str()]).collect()
                                }
                            })
                            .into_iter()
                            .map(move |to| {
                                format!(
                                    "{} {words} {to}",
                                    edges
                                        .iter()
                                        .filter(|(_, other)| other == to)
                                        .map(|(from, _)| from.as_str())
                                        .collect::<Vec<_>>()
                                        .join(" ")
                                )
                            })
                    }),
            )
            .collect::<Vec<_>>()
            .join(" · "),
        Event::Prove(work) => work.answer.get(..7).unwrap_or(&work.answer).to_owned(),
        Event::Accept | Event::Reject => String::new(),
    }
}

impl Widget for &State {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // The help pane's keys in columns of one width, as many as the screen
        // holds: a margin, the longest label and a space, the longest help
        // text, and a gap of two.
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
            // The pane's rows under its titled rule.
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
        let snapshot = &self.read.snapshot;
        let replaced: BTreeSet<&str> = snapshot
            .supersede
            .iter()
            .map(|(_, of)| of.as_str())
            .collect();
        let queued: BTreeSet<&str> = snapshot.queued.iter().map(String::as_str).collect();

        // The query bar: the relations, the active one reversed, then the
        // query; at the right, the store's folder when the bar has room for
        // it (PD53), the store's time, and in time mode the event at N, what
        // it changed.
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
                .chain([Span::raw("  ")])
                .chain(colored(&self.query.term().to_string(), &self.world))
                .collect::<Vec<_>>(),
        );
        let badge = match self.time {
            Time::Live => Span::raw(format!("live #{}", snapshot.seq)).dark_gray(),
            Time::At(seq) => Span::raw(format!(
                "at #{seq} of #{}, read-only",
                self.read.log.last().map_or(0, |entry| entry.seq)
            ))
            .black()
            .on_yellow(),
        };
        let clock = Line::from(
            [badge.clone()]
                .into_iter()
                .chain(
                    self.read
                        .log
                        .iter()
                        .find(|entry| Time::At(entry.seq) == self.time)
                        .map(|entry| {
                            let change = change(&entry.event);
                            [
                                Span::raw(" "),
                                word(entry.event.kind().to_owned(), Style::new()),
                                Span::raw(
                                    [entry.claim.as_str(), change.as_str()]
                                        .into_iter()
                                        .filter(|piece| !piece.is_empty())
                                        .map(|piece| format!(" {piece}"))
                                        .collect::<String>(),
                                ),
                            ]
                        })
                        .into_iter()
                        .flatten(),
                )
                .collect::<Vec<_>>(),
        );
        // The clock ends at the bar's right edge; a long one starts a space
        // after the query and loses its end, though never its badge.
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

        // The list: a tree, one row per claim, the cursor's reversed; or
        // layers, a window on them that keeps the cursor's box in view.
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
                // Where the layers outgrow the pane, the cursor's box sits
                // at its middle.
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
                // A box off the window's left edge is not drawn; its lines
                // are.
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
                        let label = Line::from(vec![
                            truth(snapshot, &placed.claim),
                            Span::raw(format!(" {}", placed.claim)),
                        ]);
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
                    ListItem::new(Line::from(vec![
                        Span::raw(row.before.clone()).dark_gray(),
                        truth(snapshot, claim),
                        Span::raw(" "),
                        // A run on a queued claim is in flight: the spinner.
                        if snapshot.leased.contains(claim) {
                            flag(
                                true,
                                SPINNER
                                    .get(self.tick % SPINNER.len())
                                    .copied()
                                    .unwrap_or(" "),
                                Color::Cyan,
                            )
                        } else {
                            flag(queued.contains(claim.as_str()), QUEUED, Color::Blue)
                        },
                        flag(snapshot.stale.contains(claim), STALE, Color::Yellow),
                        flag(replaced.contains(claim.as_str()), SUPERSEDED, Color::Red),
                        flag(self.read.focus.contains(claim), FOCUS, Color::Magenta),
                        Span::raw(format!(" {claim} ")).dark_gray(),
                        Span::raw(
                            request(self, claim)
                                .lines()
                                .next()
                                .unwrap_or_default()
                                .to_owned(),
                        ),
                    ]))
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

        // The detail pane (`detail`). The text sits a cell inside the pane's
        // rule on every side, always,
        // so the frame a claim in flight draws in that margin moves nothing
        // (P49): rounded, titled with the spinner, its color pulsing with the
        // tick.
        let pane = Block::new()
            .borders(Borders::LEFT)
            .border_style(Style::new().dark_gray());
        let ring = pane.inner(side);
        pane.render(side, buf);
        if screen
            .claim()
            .is_some_and(|claim| snapshot.leased.contains(&claim))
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
                    " {} in flight ",
                    SPINNER
                        .get(self.tick % SPINNER.len())
                        .copied()
                        .unwrap_or(" ")
                ))
                .render(ring, buf);
        }
        // The rows, from the first, or with the cursor in the pane (PD56), a
        // window whose middle holds the cursor's row, by each row's height
        // once wrapped, and that leaves no blank under the last row; the
        // cursor's row reversed.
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

        // The status line: the open prompt, or the last message.
        match &self.mode {
            Mode::Prompt(prompt) => Line::from(
                [Span::raw(format!(
                    "{}: ",
                    match &prompt.purpose {
                        Purpose::Query => "query".to_owned(),
                        Purpose::Search => "search".to_owned(),
                        Purpose::Claim => "new claim".to_owned(),
                        Purpose::Create { on, relation, end } => {
                            shapes.get(*relation).map_or_else(
                                || "new claim".to_owned(),
                                |(_, shape)| match end {
                                    End::Claim => format!("new claim, {} {on}", shape.forward),
                                    End::Other => {
                                        format!("new claim, {} {on}", shape.backward)
                                    }
                                },
                            )
                        }
                        Purpose::Revise { claim } => format!("revise {claim}"),
                        Purpose::Prove { claim, .. } => format!("prove {claim} with"),
                    }
                ))
                .bold()]
                .into_iter()
                // A query being typed is colored as the bar's is.
                .chain(match prompt.purpose {
                    Purpose::Query => colored(&prompt.text, &self.world),
                    Purpose::Search
                    | Purpose::Claim
                    | Purpose::Create { .. }
                    | Purpose::Revise { .. }
                    | Purpose::Prove { .. } => vec![Span::raw(prompt.text.clone())],
                })
                .chain([Span::raw("▏")])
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

        // The help pane, under the list and the detail pane: the keys Shift
        // picks (P57), down each column, then across, in the rows and columns
        // the whole table takes, so Shift changes the keys and moves nothing.
        // A key is typed with Shift when a code of it is a capital or
        // Shift-Tab.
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
