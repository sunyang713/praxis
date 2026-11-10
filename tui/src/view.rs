//! Drawing a `State`: the query bar, the list drawn in the active relation,
//! the detail pane on the cursor's claim, the status line, and the help pane.
//! A pure function of the state; the shell hands it a frame's buffer.

use crate::draw::{Drawing, Fold, Row};
use crate::{End, KEYS, Mode, Purpose, State, Time, active, screen, shapes};
use praxis_core::store::Event;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Clear, List, ListItem, ListState, Paragraph, StatefulWidget, Widget, Wrap,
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

fn flag(on: bool, glyph: &'static str, color: Color) -> Span<'static> {
    Span::styled(if on { glyph } else { " " }, Style::new().fg(color))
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

fn ids(claims: &BTreeSet<&str>) -> String {
    if claims.is_empty() {
        "—".to_owned()
    } else {
        claims.iter().copied().collect::<Vec<_>>().join(" ")
    }
}

impl Widget for &State {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [bar, body, status] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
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
        // query; at the right, the store's time.
        let current = self.relation.checked_rem(shapes.len());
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
                .chain([
                    Span::raw("  "),
                    Span::raw(self.query.term().to_string()).bold(),
                ])
                .collect::<Vec<_>>(),
        )
        .render(bar, buf);
        match self.time {
            Time::Live => Line::from(format!("live #{}", snapshot.seq)).dark_gray(),
            Time::At(seq) => Line::from(format!(
                "at #{seq} of #{}, read-only",
                self.read.log.last().map_or(0, |entry| entry.seq)
            ))
            .black()
            .on_yellow(),
        }
        .right_aligned()
        .render(bar, buf);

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
                        ids(&forward),
                        shape.backward,
                        ids(&backward)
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
                            Span::raw(match &entry.event {
                                Event::Claim { .. } | Event::Accept | Event::Reject => on,
                                Event::Compose { claims, .. } => format!(
                                    "{on}+ {}",
                                    claims
                                        .iter()
                                        .map(|(id, _)| id.as_str())
                                        .collect::<Vec<_>>()
                                        .join(" ")
                                ),
                                Event::Revise { request } => format!("{on}{request}"),
                                // A hash abbreviated as git abbreviates one,
                                // to 7 digits (`core.abbrev`'s default).
                                Event::Prove { form } => {
                                    format!("{on}{}", form.get(..7).unwrap_or(form))
                                }
                            }),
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

        // The help pane: every key in the table, over the screen, in two
        // columns when one is taller than the screen.
        if self.help {
            let tall = usize::from(area.height).saturating_sub(2);
            let rows = if KEYS.len() <= tall {
                KEYS.len()
            } else {
                KEYS.len().div_ceil(2)
            };
            // A label takes the longest label's width and a space; a column,
            // a margin, the label, its longest help text, and a gap of two.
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
            let width = area
                .width
                .min(u16::try_from(column * columns.len() + 2).unwrap_or(u16::MAX));
            let height = area.height.min(u16::try_from(rows + 2).unwrap_or(u16::MAX));
            let pane = Rect {
                x: area.x + (area.width - width) / 2,
                y: area.y + (area.height - height) / 2,
                width,
                height,
            };
            let block = Block::bordered().title(" keys ");
            let inner = block.inner(pane);
            Clear.render(pane, buf);
            block.render(pane, buf);
            Layout::horizontal(columns.iter().map(|_| Constraint::Fill(1)))
                .split(inner)
                .iter()
                .zip(columns)
                .for_each(|(column, lines)| Paragraph::new(lines).render(*column, buf));
        }
    }
}
