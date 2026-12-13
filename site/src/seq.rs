use crate::flow::{extent, words, wrapped};
use std::iter::once;

const ROW: f64 = 18.0;
const SIDE: f64 = 28.0;

#[derive(Clone, Copy)]
enum Stroke {
    Solid,
    Dashed,
}

enum Step {
    Message {
        from: usize,
        to: usize,
        stroke: Stroke,
        lines: Vec<String>,
    },
    Open {
        lines: Vec<String>,
    },
    Else {
        lines: Vec<String>,
    },
    Close,
    Note {
        from: usize,
        to: usize,
        lines: Vec<String>,
    },
}

fn num(count: usize) -> f64 {
    u32::try_from(count).map_or(0.0, f64::from)
}

fn step(names: &[&str], line: &str) -> Result<Option<Step>, String> {
    let text = line.trim();
    let (first, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let named = |name: &str| {
        names
            .iter()
            .position(|known| *known == name.trim())
            .ok_or_else(|| format!("no participant {name} at: {text}"))
    };
    match first {
        "" | "participant" | "accTitle:" | "accDescr:" => Ok(None),
        "loop" | "alt" => Ok(Some(Step::Open {
            lines: wrapped(&format!("{first}: {rest}")),
        })),
        "else" => Ok(Some(Step::Else {
            lines: wrapped(&format!("else: {rest}")),
        })),
        "end" => Ok(Some(Step::Close)),
        "Note" => {
            let (over, said) = rest
                .trim()
                .strip_prefix("over ")
                .and_then(|after| after.split_once(':'))
                .ok_or_else(|| format!("not a note over participants: {text}"))?;
            let ends = over.split(',').map(named).collect::<Result<Vec<_>, _>>()?;
            Ok(Some(Step::Note {
                from: ends.iter().copied().min().unwrap_or(0),
                to: ends.iter().copied().max().unwrap_or(0),
                lines: wrapped(said),
            }))
        }
        _ => {
            let (ends, said) = text
                .split_once(':')
                .ok_or_else(|| format!("not a message: {text}"))?;
            let (from, to, stroke) = ends
                .split_once("-->>")
                .map(|(from, to)| (from, to, Stroke::Dashed))
                .or_else(|| {
                    ends.split_once("->>")
                        .map(|(from, to)| (from, to, Stroke::Solid))
                })
                .ok_or_else(|| format!("not a message: {text}"))?;
            Ok(Some(Step::Message {
                from: named(from)?,
                to: named(to)?,
                stroke,
                lines: wrapped(said),
            }))
        }
    }
}

pub fn drawn(text: &str) -> Result<String, String> {
    let people: Vec<(&str, Vec<String>)> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("participant "))
        .map(|rest| {
            let (name, label) = rest.split_once(" as ").unwrap_or((rest, rest));
            (name.trim(), wrapped(label))
        })
        .collect();
    let names: Vec<&str> = people.iter().map(|(name, _)| *name).collect();
    let steps: Vec<Step> = text
        .lines()
        .skip(1)
        .map(|line| step(&names, line))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect();
    let head = people
        .iter()
        .map(|(_, lines)| extent(lines))
        .fold((0.0_f64, 0.0_f64), |most, size| {
            (most.0.max(size.0 + 24.0), most.1.max(size.1 + 16.0))
        });
    let pitch = steps
        .iter()
        .map(|step| match step {
            Step::Message {
                from, to, lines, ..
            } => (extent(lines).0 + 32.0) / num(from.abs_diff(*to)).max(1.0),
            Step::Note {
                from, to, lines, ..
            } => (extent(lines).0 + 24.0) / num(from.abs_diff(*to)).max(1.0),
            Step::Open { .. } | Step::Else { .. } | Step::Close => 0.0,
        })
        .fold(head.0 + 24.0, f64::max);
    let wide = 2.0 * SIDE + head.0 + pitch * num(people.len().saturating_sub(1));
    let column = |person: usize| SIDE + head.0 / 2.0 + pitch * num(person);
    let heights: Vec<f64> = steps
        .iter()
        .map(|step| match step {
            Step::Message { lines, .. } => extent(lines).1 + 22.0,
            Step::Open { lines } | Step::Else { lines } => extent(lines).1 + 12.0,
            Step::Note { lines, .. } => extent(lines).1 + 28.0,
            Step::Close => 12.0,
        })
        .collect();
    let tops: Vec<f64> = heights.iter().fold(Vec::new(), |tops: Vec<f64>, _| {
        let next = tops
            .last()
            .zip(heights.get(tops.len().saturating_sub(1)))
            .map_or(head.1 + 2.0 * ROW, |(top, height)| top + height);
        tops.iter().copied().chain(once(next)).collect()
    });
    let high = tops
        .last()
        .zip(heights.last())
        .map_or(head.1 + 2.0 * ROW, |(top, height)| top + height)
        + ROW;
    let (frames, _) = steps.iter().enumerate().fold(
        (Vec::<(usize, usize, usize)>::new(), Vec::<usize>::new()),
        |(frames, open), (index, step)| match (step, open.last().copied()) {
            (Step::Open { .. }, _) => (frames, open.into_iter().chain(once(index)).collect()),
            (Step::Close, Some(start)) => (
                frames
                    .into_iter()
                    .chain(once((start, index, open.len().saturating_sub(1))))
                    .collect(),
                open.iter()
                    .take(open.len().saturating_sub(1))
                    .copied()
                    .collect(),
            ),
            _ => (frames, open),
        },
    );
    let span = |index: usize| {
        (
            tops.get(index).copied().unwrap_or(0.0),
            heights.get(index).copied().unwrap_or(0.0),
        )
    };
    let boxes: String = frames
        .iter()
        .map(|(start, end, depth)| {
            let inset = 6.0 + 6.0 * num(*depth);
            let (top, (last, tail)) = (span(*start).0, span(*end));
            format!(
                "<rect class=\"frame\" x=\"{inset:.1}\" y=\"{top:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3\"/>",
                wide - 2.0 * inset,
                last + tail - top
            )
        })
        .collect();
    let lanes: String = people
        .iter()
        .enumerate()
        .map(|(person, (_, lines))| {
            let x = column(person);
            format!(
                "<path class=\"lane\" d=\"M{x:.1} {:.1}V{:.1}\"/><g class=\"node\"><rect x=\"{:.1}\" y=\"{ROW:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3\"/>{}</g>",
                ROW + head.1,
                high - ROW / 2.0,
                x - head.0 / 2.0,
                head.0,
                head.1,
                words(lines, x, ROW + head.1 / 2.0, "middle", "")
            )
        })
        .collect();
    let rows: String = steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            let (top, height) = span(index);
            match step {
                Step::Message {
                    from,
                    to,
                    stroke,
                    lines,
                } => {
                    let (a, b, y) = (column(*from), column(*to), top + height - 6.0);
                    let back = b - (b - a).signum() * 8.0;
                    let dashed = match stroke {
                        Stroke::Dashed => " class=\"dashed\"",
                        Stroke::Solid => "",
                    };
                    format!(
                        "<g class=\"link\"><path{dashed} d=\"M{a:.1} {y:.1}H{b:.1}\"/><polygon points=\"{b:.1},{y:.1} {back:.1},{:.1} {back:.1},{:.1}\"/></g>{}",
                        y - 4.0,
                        y + 4.0,
                        words(
                            lines,
                            f64::midpoint(a, b),
                            top + (height - 16.0) / 2.0,
                            "middle",
                            ""
                        )
                    )
                }
                Step::Open { lines } => words(lines, 2.0 * SIDE / 3.0, top + height / 2.0, "start", "font-weight:600"),
                Step::Else { lines } => format!(
                    "<path class=\"lane\" d=\"M{:.1} {top:.1}H{:.1}\"/>{}",
                    SIDE / 2.0,
                    wide - SIDE / 2.0,
                    words(lines, 2.0 * SIDE / 3.0, top + height / 2.0, "start", "font-weight:600")
                ),
                Step::Note { from, to, lines } => {
                    let (a, b) = (column(*from), column(*to));
                    let half = (b - a).max(extent(lines).0) / 2.0 + 12.0;
                    format!(
                        "<g class=\"node note\"><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\"/>{}</g>",
                        f64::midpoint(a, b) - half,
                        top + 6.0,
                        2.0 * half,
                        height - 12.0,
                        words(lines, f64::midpoint(a, b), top + height / 2.0, "middle", "")
                    )
                }
                Step::Close => String::new(),
            }
        })
        .collect();
    Ok(format!(
        "<figure class=\"diagram\"><svg class=\"flow\" role=\"img\" viewBox=\"0 0 {wide:.1} {high:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\">{boxes}{lanes}{rows}</svg></figure>\n"
    ))
}
