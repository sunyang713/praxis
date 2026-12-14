use crate::flow::words;
use serde_json::Value;
use std::collections::BTreeMap;
use std::iter::{once, successors};

const PALETTE: [&str; 6] = [
    "var(--you)",
    "var(--mixed)",
    "var(--yes)",
    "var(--no)",
    "var(--ink)",
    "var(--faint)",
];
const KEYS: [&str; 12] = [
    "$schema",
    "description",
    "width",
    "height",
    "padding",
    "autosize",
    "title",
    "data",
    "scales",
    "axes",
    "legends",
    "marks",
];
const LEFT: f64 = 72.0;
const TOP: f64 = 36.0;
const BOTTOM: f64 = 52.0;
const RIGHT: f64 = 20.0;
const LEGEND: f64 = 150.0;

#[derive(Clone, Copy)]
enum Curve {
    Linear,
    Log,
}

enum Scale {
    Line {
        low: f64,
        high: f64,
        from: f64,
        to: f64,
        curve: Curve,
    },
    Steps {
        names: Vec<String>,
        from: f64,
        to: f64,
        share: f64,
    },
    Tones {
        names: Vec<String>,
        tones: Vec<String>,
    },
}

fn steps(names: Vec<String>, from: f64, to: f64, share: f64) -> Scale {
    Scale::Steps {
        names,
        from,
        to,
        share,
    }
}

enum Got {
    Number(f64),
    Text(String),
}

type Data = BTreeMap<String, Vec<Value>>;
type Scales = BTreeMap<String, Scale>;

fn num(count: usize) -> f64 {
    u32::try_from(count).map_or(0.0, f64::from)
}

fn said(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

fn shown(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}

fn safe(tone: &str) -> Result<String, String> {
    if tone
        .chars()
        .all(|c| c.is_alphanumeric() || "#(),.-% ".contains(c))
    {
        Ok(tone.to_owned())
    } else {
        Err(format!("not a color: {tone}"))
    }
}

fn distinct(values: &[Value]) -> Vec<String> {
    values.iter().map(said).fold(Vec::new(), |names, name| {
        if names.contains(&name) {
            names
        } else {
            names.into_iter().chain(once(name)).collect()
        }
    })
}

fn pace(low: f64, high: f64) -> f64 {
    let size = 10.0_f64.powf(((high - low).max(f64::MIN_POSITIVE) / 5.0).log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .iter()
        .map(|times| times * size)
        .find(|step| (high - low) / step <= 6.0)
        .unwrap_or(size * 10.0)
}

fn scale(def: &Value, data: &Data, wide: f64, high: f64) -> Result<(String, Scale), String> {
    let name = def
        .get("name")
        .and_then(Value::as_str)
        .ok_or("a scale has no name")?;
    let values: Vec<Value> = match def.get("domain") {
        Some(Value::Array(items)) => Ok(items.clone()),
        Some(Value::Object(from)) => {
            let rows = from
                .get("data")
                .and_then(Value::as_str)
                .and_then(|named| data.get(named))
                .ok_or_else(|| format!("the scale {name} names no data"))?;
            let field = from
                .get("field")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("the scale {name} names no field"))?;
            Ok(rows
                .iter()
                .filter_map(|row| row.get(field).cloned())
                .collect())
        }
        _ => Err(format!("the scale {name} has no domain in the subset")),
    }?;
    let ends = match def.get("range") {
        Some(Value::String(named)) if named == "width" => Some((0.0, wide)),
        Some(Value::String(named)) if named == "height" => Some((high, 0.0)),
        Some(Value::Array(pair)) => pair
            .first()
            .and_then(Value::as_f64)
            .zip(pair.get(1).and_then(Value::as_f64)),
        _ => None,
    };
    let numbers: Vec<f64> = values.iter().filter_map(Value::as_f64).collect();
    let least = numbers.iter().copied().fold(f64::INFINITY, f64::min);
    let most = numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let kind = def.get("type").and_then(Value::as_str).unwrap_or("linear");
    let made = match (kind, ends) {
        ("linear", Some((from, to))) if !numbers.is_empty() => {
            let floor = match def.get("zero") {
                Some(Value::Bool(false)) => least,
                _ => least.min(0.0),
            };
            let step = pace(floor, most.max(floor));
            Ok(Scale::Line {
                low: (floor / step).floor() * step,
                high: (most / step).ceil() * step,
                from,
                to,
                curve: Curve::Linear,
            })
        }
        ("log", Some((from, to))) if least > 0.0 => Ok(Scale::Line {
            low: 10.0_f64.powf(least.log10().floor()),
            high: 10.0_f64.powf(most.log10().ceil()),
            from,
            to,
            curve: Curve::Log,
        }),
        ("point", Some((from, to))) => Ok(steps(distinct(&values), from, to, 0.0)),
        ("band", Some((from, to))) => Ok(steps(
            distinct(&values),
            from,
            to,
            1.0 - def.get("padding").and_then(Value::as_f64).unwrap_or(0.1),
        )),
        ("ordinal", _) => {
            let names = distinct(&values);
            let tones = match def.get("range") {
                Some(Value::Array(tones)) => tones
                    .iter()
                    .map(|tone| safe(&said(tone)))
                    .collect::<Result<Vec<_>, _>>(),
                _ => Ok(PALETTE.iter().map(|tone| (*tone).to_owned()).collect()),
            }?;
            Ok(Scale::Tones { names, tones })
        }
        _ => Err(format!(
            "the scale {name} of type {kind} is outside the subset"
        )),
    }?;
    Ok((name.to_owned(), made))
}

fn placed(scale: &Scale, value: &Value) -> Option<f64> {
    match scale {
        Scale::Line {
            low,
            high,
            from,
            to,
            curve,
        } => {
            let bent = |number: f64| match curve {
                Curve::Linear => number,
                Curve::Log => number.max(f64::MIN_POSITIVE).log10(),
            };
            let share = (bent(value.as_f64()?) - bent(*low))
                / (bent(*high) - bent(*low)).max(f64::MIN_POSITIVE);
            Some(from + share * (to - from))
        }
        Scale::Steps {
            names,
            from,
            to,
            share,
        } => {
            let index = names.iter().position(|name| *name == said(value))?;
            Some(from + (to - from) * (num(index) + 0.5 - share / 2.0) / num(names.len()).max(1.0))
        }
        Scale::Tones { .. } => None,
    }
}

fn ticks(scale: &Scale) -> Vec<(f64, String)> {
    match scale {
        Scale::Line {
            low, high, curve, ..
        } => {
            let step = pace(*low, *high);
            let stops: Vec<f64> = match curve {
                Curve::Linear => successors(Some(*low), |stop| Some(stop + step))
                    .take_while(|stop| *stop <= high + step / 1000.0)
                    .collect(),
                Curve::Log => successors(Some(*low), |stop| Some(stop * 10.0))
                    .take_while(|stop| *stop <= high * 1.001)
                    .collect(),
            };
            stops
                .iter()
                .filter_map(|stop| {
                    placed(scale, &Value::from(*stop)).map(|spot| (spot, shown(*stop)))
                })
                .collect()
        }
        Scale::Steps {
            names,
            from,
            to,
            share,
        } => names
            .iter()
            .filter_map(|name| {
                placed(scale, &Value::from(name.as_str())).map(|spot| {
                    (
                        spot + (to - from) * share / 2.0 / num(names.len()).max(1.0),
                        name.clone(),
                    )
                })
            })
            .collect(),
        Scale::Tones { .. } => Vec::new(),
    }
}

fn channel(
    mark: &Value,
    name: &str,
    datum: &Value,
    scales: &Scales,
) -> Result<Option<Got>, String> {
    let found = ["update", "enter"]
        .iter()
        .find_map(|set| mark.get("encode")?.get(set)?.get(name));
    let Some(def) = found else {
        return Ok(None);
    };
    if def.get("signal").is_some() {
        return Err(format!("the channel {name} uses a signal"));
    }
    let raw = def
        .get("value")
        .or_else(|| {
            def.get("field")
                .and_then(Value::as_str)
                .and_then(|field| datum.get(field))
        })
        .cloned()
        .unwrap_or(Value::Null);
    let offset = def.get("offset").and_then(Value::as_f64).unwrap_or(0.0);
    match def.get("scale").and_then(Value::as_str) {
        None => Ok(raw
            .as_f64()
            .map(|number| Got::Number(number + offset))
            .or_else(|| raw.as_str().map(|text| Got::Text(text.to_owned())))),
        Some(named) => {
            let scale = scales
                .get(named)
                .ok_or_else(|| format!("the channel {name} names no scale: {named}"))?;
            Ok(match (scale, def.get("band")) {
                (
                    Scale::Steps {
                        names,
                        from,
                        to,
                        share,
                    },
                    Some(part),
                ) => Some(Got::Number(
                    placed(scale, &raw).map_or(0.0, |spot| spot + offset)
                        + (to - from).abs() / num(names.len()).max(1.0)
                            * share
                            * part.as_f64().unwrap_or(1.0),
                )),
                (Scale::Tones { names, tones }, _) => names
                    .iter()
                    .position(|known| *known == said(&raw))
                    .and_then(|index| tones.get(index % tones.len().max(1)))
                    .map(|tone| Got::Text(tone.clone())),
                (Scale::Line { .. } | Scale::Steps { .. }, _) => {
                    placed(scale, &raw).map(|spot| Got::Number(spot + offset))
                }
            })
        }
    }
}

fn drawn_mark(mark: &Value, data: &Data, scales: &Scales) -> Result<String, String> {
    let kind = mark.get("type").and_then(Value::as_str).unwrap_or("");
    let none = vec![Value::Null];
    let rows = mark
        .get("from")
        .and_then(|from| from.get("data"))
        .and_then(Value::as_str)
        .map_or(Ok(&none), |named| {
            data.get(named)
                .ok_or_else(|| format!("a {kind} mark names no data: {named}"))
        })?;
    let number = |name: &str, row: &Value| -> Result<Option<f64>, String> {
        Ok(match channel(mark, name, row, scales)? {
            Some(Got::Number(number)) => Some(number),
            Some(Got::Text(_)) | None => None,
        })
    };
    let tone = |names: [&str; 2], row: &Value| -> Result<String, String> {
        names
            .iter()
            .map(|name| channel(mark, name, row, scales))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .find_map(|got| match got {
                Some(Got::Text(tone)) => Some(safe(&tone)),
                Some(Got::Number(_)) | None => None,
            })
            .unwrap_or_else(|| Ok("var(--ink)".to_owned()))
    };
    let spots = rows
        .iter()
        .map(|row| Ok((row, number("x", row)?.zip(number("y", row)?))))
        .collect::<Result<Vec<(&Value, Option<(f64, f64)>)>, String>>()?;
    match kind {
        "line" => {
            let path: String = spots
                .iter()
                .filter_map(|(_, spot)| *spot)
                .enumerate()
                .map(|(index, (x, y))| {
                    format!("{}{x:.1} {y:.1}", if index == 0 { "M" } else { "L" })
                })
                .collect();
            let stroke = tone(["stroke", "fill"], rows.first().unwrap_or(&Value::Null))?;
            Ok(format!(
                "<path d=\"{path}\" style=\"fill:none;stroke:{stroke};stroke-width:2\"/>"
            ))
        }
        "symbol" => spots
            .iter()
            .filter_map(|(row, spot)| spot.map(|spot| (row, spot)))
            .map(|(row, (x, y))| {
                Ok(format!(
                    "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"3\" style=\"fill:{}\"/>",
                    tone(["fill", "stroke"], row)?
                ))
            })
            .collect(),
        "rect" => rows
            .iter()
            .map(|row| {
                let side = |start: &str, end: &str, size: &str| -> Result<(f64, f64), String> {
                    let first = number(start, row)?.unwrap_or(0.0);
                    let second = match number(end, row)? {
                        Some(end) => end,
                        None => first + number(size, row)?.unwrap_or(0.0),
                    };
                    Ok((first.min(second), (first - second).abs()))
                };
                let ((x, wide), (y, high)) =
                    (side("x", "x2", "width")?, side("y", "y2", "height")?);
                Ok(format!(
                    "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{wide:.1}\" height=\"{high:.1}\" style=\"fill:{}\"/>",
                    tone(["fill", "stroke"], row)?
                ))
            })
            .collect(),
        "text" => spots
            .iter()
            .filter_map(|(row, spot)| spot.map(|spot| (row, spot)))
            .map(|(row, (x, y))| {
                let text = match channel(mark, "text", row, scales)? {
                    Some(Got::Text(text)) => text,
                    Some(Got::Number(number)) => shown(number),
                    None => String::new(),
                };
                let anchor = match channel(mark, "align", row, scales)? {
                    Some(Got::Text(side)) if side == "center" => "middle",
                    Some(Got::Text(side)) if side == "right" => "end",
                    _ => "start",
                };
                Ok(words(&[text], x, y, anchor, ""))
            })
            .collect(),
        _ => Err(format!("a mark of type {kind} is outside the subset")),
    }
}

pub fn drawn(text: &str) -> Result<String, String> {
    let spec: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let top = spec.as_object().ok_or("the chart is not an object")?;
    top.keys()
        .find(|key| !KEYS.contains(&key.as_str()))
        .map_or(Ok(()), |key| Err(format!("{key} is outside the subset")))?;
    let list = |name: &str| -> Vec<Value> {
        spec.get(name)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let wide = spec.get("width").and_then(Value::as_f64).unwrap_or(400.0);
    let high = spec.get("height").and_then(Value::as_f64).unwrap_or(220.0);
    let data: Data = list("data")
        .iter()
        .map(|set| {
            set.get("name")
                .and_then(Value::as_str)
                .zip(set.get("values").and_then(Value::as_array))
                .filter(|_| set.as_object().is_some_and(|keys| keys.len() == 2))
                .map(|(name, rows)| (name.to_owned(), rows.clone()))
                .ok_or_else(|| "a data set is not a name and inline values".to_owned())
        })
        .collect::<Result<_, _>>()?;
    let scales: Scales = list("scales")
        .iter()
        .map(|def| scale(def, &data, wide, high))
        .collect::<Result<_, _>>()?;
    let marks: String = list("marks")
        .iter()
        .map(
            |mark| match mark.get("from").and_then(|from| from.get("facet")) {
                None => drawn_mark(mark, &data, &scales),
                Some(facet) => {
                    let part = |name: &str| {
                        facet
                            .get(name)
                            .and_then(Value::as_str)
                            .ok_or_else(|| format!("a facet has no {name}"))
                    };
                    let (name, by) = (part("name")?, part("groupby")?);
                    let rows = data.get(part("data")?).ok_or("a facet names no data")?;
                    let keys = distinct(
                        &rows
                            .iter()
                            .filter_map(|row| row.get(by).cloned())
                            .collect::<Vec<_>>(),
                    );
                    keys.iter()
                        .flat_map(|key| {
                            let within: Data = data
                                .iter()
                                .map(|(name, rows)| (name.clone(), rows.clone()))
                                .chain(once((
                                    name.to_owned(),
                                    rows.iter()
                                        .filter(|row| {
                                            row.get(by).is_some_and(|value| said(value) == *key)
                                        })
                                        .cloned()
                                        .collect(),
                                )))
                                .collect();
                            mark.get("marks")
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default()
                                .into_iter()
                                .map(|inner| drawn_mark(&inner, &within, &scales))
                                .collect::<Vec<_>>()
                        })
                        .collect()
                }
            },
        )
        .collect::<Result<_, _>>()?;
    let axes: String = list("axes")
        .iter()
        .map(|axis| {
            let scale = axis
                .get("scale")
                .and_then(Value::as_str)
                .and_then(|named| scales.get(named))
                .ok_or("an axis names no scale")?;
            let title = axis
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            match axis.get("orient").and_then(Value::as_str) {
                Some("bottom") => Ok(format!(
                    "<path class=\"axis\" d=\"M0 {high:.1}H{wide:.1}{}\"/>{}{}",
                    ticks(scale)
                        .iter()
                        .map(|(x, _)| format!("M{x:.1} {high:.1}v5"))
                        .collect::<String>(),
                    ticks(scale)
                        .iter()
                        .map(|(x, label)| words(
                            std::slice::from_ref(label),
                            *x,
                            high + 18.0,
                            "middle",
                            ""
                        ))
                        .collect::<String>(),
                    words(&[title], wide / 2.0, high + 40.0, "middle", "")
                )),
                Some("left") => Ok(format!(
                    "<path class=\"axis\" d=\"M0 0V{high:.1}{}\"/>{}<g transform=\"translate(-56 {:.1}) rotate(-90)\">{}</g>",
                    ticks(scale)
                        .iter()
                        .map(|(y, _)| format!("M0 {y:.1}h-5"))
                        .collect::<String>(),
                    ticks(scale)
                        .iter()
                        .map(|(y, label)| words(
                            std::slice::from_ref(label),
                            -9.0,
                            *y,
                            "end",
                            ""
                        ))
                        .collect::<String>(),
                    high / 2.0,
                    words(&[title], 0.0, 0.0, "middle", "")
                )),
                _ => Err("an axis is not at the bottom or the left".to_owned()),
            }
        })
        .collect::<Result<_, String>>()?;
    let legends = list("legends");
    let legend: String = legends
        .iter()
        .map(|legend| {
            let named = ["stroke", "fill"]
                .iter()
                .find_map(|name| legend.get(name).and_then(Value::as_str))
                .and_then(|named| scales.get(named));
            let Some(Scale::Tones { names, tones }) = named else {
                return Err("a legend names no ordinal scale".to_owned());
            };
            let title = legend.get("title").and_then(Value::as_str).unwrap_or("");
            Ok(format!(
                "<g transform=\"translate({:.1} 0)\">{}{}</g>",
                wide + 24.0,
                words(&[title.to_owned()], 0.0, 4.0, "start", "font-weight:600"),
                names
                    .iter()
                    .enumerate()
                    .map(|(index, name)| {
                        let y = 26.0 + 20.0 * num(index);
                        format!(
                            "<rect x=\"0\" y=\"{:.1}\" width=\"12\" height=\"12\" style=\"fill:{}\"/>{}",
                            y - 6.0,
                            tones
                                .get(index % tones.len().max(1))
                                .map_or("var(--ink)", String::as_str),
                            words(std::slice::from_ref(name), 20.0, y, "start", "")
                        )
                    })
                    .collect::<String>()
            ))
        })
        .collect::<Result<_, String>>()?;
    let title = match spec.get("title") {
        Some(Value::String(title)) => title.clone(),
        Some(title) => title
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        None => String::new(),
    };
    let across = LEFT + wide + RIGHT + if legends.is_empty() { 0.0 } else { LEGEND };
    let down = TOP + high + BOTTOM;
    Ok(format!(
        "<figure class=\"diagram\"><svg class=\"flow chart\" role=\"img\" viewBox=\"0 0 {across:.1} {down:.1}\" width=\"{across:.1}\" height=\"{down:.1}\">{}<g transform=\"translate({LEFT:.1} {TOP:.1})\">{axes}{marks}{legend}</g></svg></figure>\n",
        words(
            &[title],
            LEFT + wide / 2.0,
            14.0,
            "middle",
            "font-weight:600"
        )
    ))
}
