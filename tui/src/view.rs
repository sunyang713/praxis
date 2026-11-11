//! Drawing a `State`: the query bar, the list drawn in the active relation,
//! the detail pane on the cursor's claim, the status line, and the help pane.
//! A pure function of the state; the shell hands it a frame's buffer.

use crate::draw::{Drawing, Fold, Row};
use crate::{End, KEYS, Mode, Purpose, SHAPES, State, Time, active, screen, shapes};
use praxis_core::store::{Event, Snapshot};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, List, ListItem, ListState, Paragraph, StatefulWidget, Widget, Wrap,
};
use std::collections::BTreeSet;

// One glyph per dimension, candidates judged on screen (SPEC, TUI).
const OPEN: &str = "○";
const PROVED: &str = "◉";
const TRUE: &str = "●";
const SPINNER: [&str; 4] = ["◐", "◓", "◑", "◒"];
const STALE: &str = "↻";
const SUPERSEDED: &str = "⊘";
const FOCUS: &str = "◆";

// A blank takes no color: the cursor row's highlight reverses each cell's
// colors, and would paint a colored blank as a block.
fn flag(on: bool, glyph: &'static str, color: Color) -> Span<'static> {
    if on {
        Span::styled(glyph, Style::new().fg(color))
    } else {
        Span::raw(" ")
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
// claim they point at; a material's hash, abbreviated as git abbreviates one,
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
        Event::Prove { form } => form.get(..7).unwrap_or(form).to_owned(),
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
        let [list, detail] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(body);
        let screen = screen(self);
        let shapes = shapes(&self.world);
        let snapshot = &self.read.snapshot;
        let replaced: BTreeSet<&str> = snapshot
            .supersede
            .iter()
            .map(|(_, of)| of.as_str())
            .collect();

        // The query bar: the relations, the active one reversed, then the
        // query; at the right, the store's time, and in time mode the event
        // at N, what it changed.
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
                .chain([
                    Span::raw("  "),
                    Span::raw(self.query.term().to_string()).bold(),
                ])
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
                            Span::raw(format!(
                                " {}",
                                [entry.event.kind(), entry.claim.as_str(), change.as_str()]
                                    .into_iter()
                                    .filter(|word| !word.is_empty())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            ))
                        }),
                )
                .collect::<Vec<_>>(),
        );
        // The clock ends at the bar's right edge; a long one starts a space
        // after the query and loses its end, though never its badge.
        let width = |line: &Line| u16::try_from(line.width()).unwrap_or(u16::MAX);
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

        // The list: one row per claim or link, the cursor's reversed. In
        // lanes, every claim's flags and id start in one column: the widest
        // lane prefix's.
        let lanes = active(self).is_some_and(|(_, _, shape)| shape.drawing == Drawing::Lanes);
        let prefix = screen
            .rows
            .iter()
            .flatten()
            .fold(0, |widest, row| match row {
                Row::Node { before, after, .. } if lanes => {
                    widest.max(before.chars().count() + after.chars().count())
                }
                Row::Node { .. } | Row::Link { .. } => widest,
            });
        match &screen.rows {
            Err(error) => Paragraph::new(error.as_str())
                .red()
                .wrap(Wrap { trim: false })
                .render(list, buf),
            Ok(rows) if rows.is_empty() => Paragraph::new("No claims here. c makes one.")
                .dark_gray()
                .render(list, buf),
            Ok(rows) => StatefulWidget::render(
                List::new(rows.iter().map(|row| {
                    ListItem::new(match row {
                        Row::Link { lines } => Line::from(Span::raw(lines.clone()).dark_gray()),
                        Row::Node {
                            claim,
                            before,
                            after,
                            fold,
                        } => Line::from(vec![
                            Span::raw(before.clone()).dark_gray(),
                            match (
                                snapshot.truth.contains(claim),
                                snapshot.material.contains_key(claim),
                            ) {
                                (true, _) => Span::raw(TRUE).green(),
                                (false, true) => Span::raw(PROVED).yellow(),
                                (false, false) => Span::raw(OPEN),
                            },
                            Span::raw(format!(
                                "{after:<pad$}",
                                pad = prefix.saturating_sub(before.chars().count())
                            ))
                            .dark_gray(),
                            Span::raw(" "),
                            flag(
                                snapshot.leased.contains(claim),
                                SPINNER
                                    .get(self.tick % SPINNER.len())
                                    .copied()
                                    .unwrap_or(" "),
                                Color::Cyan,
                            ),
                            flag(snapshot.stale.contains(claim), STALE, Color::Yellow),
                            flag(replaced.contains(claim.as_str()), SUPERSEDED, Color::Red),
                            flag(self.read.focus.contains(claim), FOCUS, Color::Magenta),
                            Span::raw(match fold {
                                Fold::Leaf => " ",
                                Fold::Open => "▾",
                                Fold::Folded(_) => "▸",
                            }),
                            Span::raw(format!(" {claim} ")).dark_gray(),
                            Span::raw(
                                request(self, claim)
                                    .lines()
                                    .next()
                                    .unwrap_or_default()
                                    .to_owned(),
                            ),
                            Span::raw(match fold {
                                Fold::Folded(hidden) => format!(" (+{hidden})"),
                                Fold::Leaf | Fold::Open => String::new(),
                            })
                            .dark_gray(),
                        ]),
                    })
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

        // The detail pane, inbox style: the claim's states, request, edges
        // in each relation, material, and history.
        let until = match self.time {
            Time::Live => i64::MAX,
            Time::At(seq) => seq,
        };
        let heading = |text: &'static str| Line::from(Span::raw(text).bold());
        Paragraph::new(screen.claim().map_or_else(Vec::new, |claim| {
            let claim = claim.as_str();
            let proved = snapshot.material.contains_key(claim);
            let accepted = snapshot.truth.contains(claim);
            let words: Vec<&str> = [
                (accepted, "true"),
                (!accepted && proved, "proved"),
                (!accepted && !proved, "open"),
                (snapshot.stale.contains(claim), "stale"),
                (snapshot.leased.contains(claim), "in flight"),
                (replaced.contains(claim), "superseded"),
                (self.read.focus.contains(claim), "focus"),
            ]
            .into_iter()
            .filter(|(on, _)| *on)
            .map(|(_, word)| word)
            .collect();
            let created = snapshot
                .claims
                .iter()
                .find(|c| c.id == claim)
                .map_or_else(String::new, |c| age(self.now, &c.created));
            // The labels' column fits the longest label and a space; the
            // seq column, the log's last seq.
            let gutter = shapes
                .iter()
                .map(|(name, _)| name.to_string().chars().count())
                .chain(["created".len()])
                .max()
                .unwrap_or(0)
                + 1;
            let digits = self
                .read
                .log
                .last()
                .map_or(1, |entry| entry.seq.to_string().len());
            [
                Line::from(vec![
                    Span::raw(claim.to_owned()).bold(),
                    Span::raw("  "),
                    Span::raw(words.join(" · ")).dark_gray(),
                ]),
                Line::from(""),
            ]
            .into_iter()
            .chain(
                request(self, claim)
                    .lines()
                    .map(|line| Line::from(line.to_owned())),
            )
            .chain([
                Line::from(""),
                Line::from(vec![
                    Span::raw(format!("{:<gutter$}", "created")).dark_gray(),
                    Span::raw(created),
                ]),
            ])
            .chain(shapes.iter().map(|(name, shape)| {
                let pairs = self.world.relations.get(name);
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
                Line::from(vec![
                    Span::raw(format!("{:<gutter$}", name.to_string())).dark_gray(),
                    Span::raw(format!(
                        "{} {} · {} {}",
                        shape.forward,
                        ids(snapshot, &forward),
                        shape.backward,
                        ids(snapshot, &backward)
                    )),
                ])
            }))
            .chain([Line::from(""), heading("history")])
            .chain(
                self.read
                    .log
                    .iter()
                    .filter(|entry| entry.seq <= until && entry.names().contains(claim))
                    .map(|entry| {
                        let on = (entry.claim != claim)
                            .then(|| format!("on {} ", entry.claim))
                            .unwrap_or_default();
                        Line::from(vec![
                            Span::raw(format!("#{:<digits$} ", entry.seq)).dark_gray(),
                            // An age under 1000 days fits 4 characters.
                            Span::raw(format!("{:>4}  ", age(self.now, &entry.ts))).dark_gray(),
                            // The longest event type, `compose`, and a space.
                            Span::raw(format!("{:<8}", entry.event.kind())),
                            Span::raw(format!("{on}{}", change(&entry.event))),
                        ])
                    }),
            )
            // The material last, whole: the pane clips what does not fit.
            .chain([Line::from(""), heading("material")])
            .chain(self.read.materials.get(claim).map_or_else(
                || vec![Line::from("—").dark_gray()],
                |bytes| {
                    String::from_utf8_lossy(bytes)
                        .lines()
                        .map(|line| Line::from(line.to_owned()))
                        .collect()
                },
            ))
            .collect()
        }))
        .wrap(Wrap { trim: false })
        .block(
            Block::new()
                .borders(Borders::LEFT)
                .border_style(Style::new().dark_gray()),
        )
        .render(detail, buf);

        // The status line: the open prompt, or the last message.
        match &self.mode {
            Mode::Prompt(prompt) => Line::from(
                [
                    Span::raw(format!(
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
                            Purpose::Prove { claim } => format!("prove {claim} with"),
                        }
                    ))
                    .bold(),
                    Span::raw(prompt.text.clone()),
                    Span::raw("▏"),
                ]
                .into_iter()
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

        // The help pane, under the list and the detail pane: every key in the
        // table, down each column, then across.
        if self.help {
            let columns: Vec<Vec<Line<'static>>> = KEYS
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
                .title(" keys ");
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
