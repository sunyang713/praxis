use palette::color_difference::{EuclideanDistance, Wcag21RelativeContrast};
use palette::convert::FromColorUnclamped;
use palette::white_point::D65;
use palette::{LinSrgb, Oklab, Oklch, Srgb, Xyz};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::process::ExitCode;

const USAGE: &str = "usage: colour TOKENS.css SHEET.css...";

const GAMUT: f64 = 0.0001;

const NOTICED: f64 = 0.02;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Ground,
    Tint,
    Text,
    Faint,
    Code,
    Mark,
    Hairline,
    Site,
}

const ROLES: [(&str, Role); 12] = [
    ("paper", Role::Ground),
    ("surface", Role::Ground),
    ("tint", Role::Tint),
    ("ink", Role::Text),
    ("muted", Role::Text),
    ("faint", Role::Faint),
    ("rule", Role::Hairline),
    ("no", Role::Code),
    ("mixed", Role::Mark),
    ("focus", Role::Mark),
    ("yes", Role::Site),
    ("you", Role::Site),
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Use {
    Text,
    Mark,
    Ground,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scheme {
    Light,
    Dark,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Contrast {
    Usual,
    More,
}

#[derive(Clone, Copy)]
enum Keywords {
    Author,
    Forced,
}

enum Permission {
    Allowed,
    Refused,
}

#[derive(Clone, Copy)]
struct Variant {
    name: &'static str,
    scheme: Scheme,
    contrast: Contrast,
}

const VARIANTS: [Variant; 4] = [
    Variant {
        name: "Light",
        scheme: Scheme::Light,
        contrast: Contrast::Usual,
    },
    Variant {
        name: "Dark",
        scheme: Scheme::Dark,
        contrast: Contrast::Usual,
    },
    Variant {
        name: "Light, more contrast",
        scheme: Scheme::Light,
        contrast: Contrast::More,
    },
    Variant {
        name: "Dark, more contrast",
        scheme: Scheme::Dark,
        contrast: Contrast::More,
    },
];

#[derive(Clone, Copy)]
enum Vision {
    Normal,
    Deficient([[f64; 3]; 3]),
    Greyscale,
}

const VISIONS: [(&str, Vision); 5] = [
    ("Normal vision", Vision::Normal),
    (
        "Protanopia",
        Vision::Deficient([
            [0.152286, 1.052583, -0.204868],
            [0.114503, 0.786281, 0.099216],
            [-0.003882, -0.048116, 1.051998],
        ]),
    ),
    (
        "Deuteranopia",
        Vision::Deficient([
            [0.367322, 0.860646, -0.227968],
            [0.280085, 0.672501, 0.047413],
            [-0.01182, 0.04294, 0.968881],
        ]),
    ),
    (
        "Tritanopia",
        Vision::Deficient([
            [1.255528, -0.076749, -0.178779],
            [-0.078411, 0.930809, 0.147602],
            [0.004733, 0.691367, 0.3039],
        ]),
    ),
    ("Greyscale", Vision::Greyscale),
];

const KEYWORDS: &[&str] = &[
    "inset",
    "none",
    "transparent",
    "currentcolor",
    "inherit",
    "initial",
    "unset",
    "revert",
    "solid",
    "dashed",
    "dotted",
    "double",
    "groove",
    "ridge",
    "outset",
    "hidden",
    "wavy",
    "underline",
    "overline",
    "line-through",
    "to",
    "left",
    "right",
    "top",
    "bottom",
    "center",
    "auto",
    "thin",
    "medium",
    "thick",
    "from-font",
];

const SYSTEM: &[&str] = &[
    "canvas",
    "canvastext",
    "linktext",
    "visitedtext",
    "activetext",
    "buttonface",
    "buttontext",
    "buttonborder",
    "field",
    "fieldtext",
    "highlight",
    "highlighttext",
    "selecteditem",
    "selecteditemtext",
    "mark",
    "marktext",
    "graytext",
    "accentcolor",
    "accentcolortext",
];

const FUNCTIONS: &[&str] = &[
    "var(",
    "calc(",
    "linear-gradient(",
    "repeating-linear-gradient(",
    "radial-gradient(",
];

const STATES: &[&str] = &[
    "open",
    "accepted",
    "derived",
    "aside",
    "contested",
    "contradiction",
    "not",
    "proved",
    "not-proved",
    "foreign",
    "focus",
];

#[derive(Clone, Copy, Debug)]
struct Token {
    l: f64,
    c: f64,
    h: f64,
}

struct Rule {
    context: String,
    selector: String,
    declarations: Vec<(String, String)>,
}

#[derive(Clone, Copy)]
struct Shown {
    srgb: Srgb<f64>,
    lin: LinSrgb<f64>,
    inside: bool,
}

fn role(name: &str) -> Option<Role> {
    ROLES
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, held)| *held)
}

fn word(held: Role) -> &'static str {
    match held {
        Role::Ground => "ground",
        Role::Tint => "tint",
        Role::Text => "text",
        Role::Faint => "faint",
        Role::Code => "code",
        Role::Mark => "mark",
        Role::Hairline => "hairline",
        Role::Site => "docs site",
    }
}

fn least(held: Role, contrast: Contrast) -> Option<(f64, f64)> {
    match (held, contrast) {
        (Role::Text, Contrast::Usual) => Some((4.5, 75.0)),
        (Role::Text, Contrast::More) => Some((7.0, 75.0)),
        (Role::Code, Contrast::Usual) => Some((4.5, 15.0)),
        (Role::Code, Contrast::More) => Some((7.0, 15.0)),
        (Role::Faint | Role::Mark, Contrast::Usual) => Some((3.0, 15.0)),
        (Role::Faint | Role::Mark, Contrast::More) => Some((4.5, 15.0)),
        (Role::Ground | Role::Tint | Role::Hairline | Role::Site, _) => None,
    }
}

fn needed(held: Role) -> String {
    match (least(held, Contrast::Usual), least(held, Contrast::More)) {
        (Some((ratio, lc)), Some((more, _))) => {
            format!("{ratio} and Lc {lc}; {more} with more contrast")
        }
        _ => "none: it tells no state".to_owned(),
    }
}

fn permission(held: Role, kind: Use) -> Permission {
    match (held, kind) {
        (Role::Text | Role::Faint | Role::Code, Use::Text)
        | (
            Role::Text | Role::Faint | Role::Code | Role::Mark | Role::Hairline,
            Use::Mark,
        )
        | (Role::Ground | Role::Tint, Use::Ground) => Permission::Allowed,
        _ => Permission::Refused,
    }
}

fn theme(at: usize) -> &'static str {
    VARIANTS.get(at).map_or("", |variant| variant.name)
}

fn uncommented(text: &str) -> Result<String, String> {
    match text.split_once("/*") {
        None => Ok(text.to_owned()),
        Some((before, rest)) => rest
            .split_once("*/")
            .ok_or_else(|| "a comment that does not close".to_owned())
            .and_then(|(_, after)| uncommented(after))
            .map(|after| format!("{before} {after}")),
    }
}

fn closing(text: &str) -> Option<usize> {
    text.char_indices()
        .try_fold(0_usize, |depth, (at, c)| match (c, depth) {
            ('}', 0) => Err(at),
            ('}', _) => Ok(depth - 1),
            ('{', _) => Ok(depth + 1),
            _ => Ok(depth),
        })
        .err()
}

fn split(text: &str, at: char) -> Vec<&str> {
    let (cuts, _, _) = text.char_indices().fold(
        (Vec::new(), 0_usize, None),
        |(cuts, depth, quote): (Vec<usize>, usize, Option<char>), (index, c)| match (quote, c) {
            (Some(open), _) if c == open => (cuts, depth, None),
            (Some(_), _) => (cuts, depth, quote),
            (None, '"' | '\'') => (cuts, depth, Some(c)),
            (None, '(') => (cuts, depth + 1, None),
            (None, ')') => (cuts, depth.saturating_sub(1), None),
            (None, _) if c == at && depth == 0 => ([cuts, vec![index]].concat(), depth, None),
            (None, _) => (cuts, depth, None),
        },
    );
    std::iter::once(0)
        .chain(cuts.iter().map(|cut| cut + at.len_utf8()))
        .zip(cuts.iter().copied().chain(std::iter::once(text.len())))
        .map(|(start, end)| &text[start..end])
        .collect()
}

fn blocks(text: &str) -> Result<Vec<(String, String)>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let (prelude, rest) = text
        .split_once('{')
        .ok_or_else(|| format!("text outside a block: {text}"))?;
    let end = closing(rest).ok_or_else(|| format!("{}: the block does not close", prelude.trim()))?;
    let (body, after) = rest.split_at(end);
    blocks(after.strip_prefix('}').unwrap_or(after)).map(|more| {
        std::iter::once((prelude.trim().to_owned(), body.to_owned()))
            .chain(more)
            .collect()
    })
}

fn declarations(body: &str) -> Result<Vec<(String, String)>, String> {
    if body.contains('{') {
        return Err(format!("a block inside a rule: {}", body.trim()));
    }
    split(body, ';')
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .map(|part| {
            part.split_once(':')
                .map(|(property, value)| (property.trim().to_owned(), value.trim().to_owned()))
                .ok_or_else(|| format!("no property in {part}"))
        })
        .collect()
}

fn rules(text: &str) -> Result<Vec<Rule>, String> {
    blocks(&uncommented(text)?)?
        .into_iter()
        .map(|(prelude, body)| match prelude.split_whitespace().next() {
            Some("@media" | "@keyframes") => blocks(&body)?
                .into_iter()
                .map(|(selector, inner)| {
                    declarations(&inner).map(|declared| Rule {
                        context: prelude.clone(),
                        selector,
                        declarations: declared,
                    })
                })
                .collect::<Result<Vec<Rule>, String>>(),
            Some(at) if at.starts_with('@') => Err(format!(
                "{prelude}: colour reads @media and @keyframes alone"
            )),
            _ => declarations(&body).map(|declared| {
                vec![Rule {
                    context: String::new(),
                    selector: prelude.clone(),
                    declarations: declared,
                }]
            }),
        })
        .collect::<Result<Vec<Vec<Rule>>, String>>()
        .map(|nested| nested.into_iter().flatten().collect())
}

fn holds(context: &str, variant: Variant) -> Result<bool, String> {
    match context.strip_prefix("@media") {
        None if context.is_empty() => Ok(true),
        None => Err(format!(
            "{context}: state tokens at the top level or in @media"
        )),
        Some(query) => query
            .split(" and ")
            .map(|part| match part.trim() {
                "(prefers-color-scheme: dark)" => Ok(variant.scheme == Scheme::Dark),
                "(prefers-color-scheme: light)" => Ok(variant.scheme == Scheme::Light),
                "(prefers-contrast: more)" => Ok(variant.contrast == Contrast::More),
                other => Err(format!(
                    "{other}: the tokens vary by prefers-color-scheme and prefers-contrast: more \
                     alone"
                )),
            })
            .collect::<Result<Vec<bool>, String>>()
            .map(|parts| parts.iter().all(|part| *part)),
    }
}

fn stated(value: &str) -> Result<Option<Token>, String> {
    let literal = [
        "#",
        "rgb(",
        "rgba(",
        "hsl(",
        "hsla(",
        "hwb(",
        "lab(",
        "lch(",
        "color(",
        "color-mix(",
    ];
    match value
        .strip_prefix("oklch(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        Some(inner) => inner
            .split_whitespace()
            .map(str::parse::<f64>)
            .collect::<Result<Vec<f64>, _>>()
            .map_err(|e| format!("{value}: {e}"))
            .and_then(|parts| match parts.as_slice() {
                [l, c, h] if (0.0..=1.0).contains(l) && *c >= 0.0 => Ok(Some(Token {
                    l: *l,
                    c: *c,
                    h: *h,
                })),
                _ => Err(format!(
                    "{value}: state a colour token as oklch(L C H), with L from 0 to 1 and no \
                     alpha"
                )),
            }),
        None if literal.iter().any(|mark| value.contains(mark)) => Err(format!(
            "{value}: state each colour token in OKLCH, as oklch(L C H)"
        )),
        None => Ok(None),
    }
}

fn themed(defined: &[Rule], variant: Variant) -> Result<BTreeMap<String, Token>, String> {
    defined
        .iter()
        .filter(|rule| rule.selector == ":root")
        .map(|rule| holds(&rule.context, variant).map(|held| (held, rule)))
        .collect::<Result<Vec<(bool, &Rule)>, String>>()?
        .into_iter()
        .filter(|(held, _)| *held)
        .flat_map(|(_, rule)| rule.declarations.iter())
        .filter_map(|(property, value)| property.strip_prefix("--").map(|name| (name, value)))
        .map(|(name, value)| stated(value).map(|found| found.map(|token| (name.to_owned(), token))))
        .collect::<Result<Vec<Option<(String, Token)>>, String>>()
        .map(|found| {
            found.into_iter().flatten().fold(
                BTreeMap::new(),
                |held: BTreeMap<String, Token>, (name, token)| {
                    let others: Vec<(String, Token)> = held
                        .into_iter()
                        .filter(|(other, _)| *other != name)
                        .collect();
                    others
                        .into_iter()
                        .chain(std::iter::once((name, token)))
                        .collect()
                },
            )
        })
}

fn shown(token: Token) -> Shown {
    let exact = LinSrgb::<f64>::from_color_unclamped(Oklab::<f64>::from_color_unclamped(
        Oklch::<f64>::new(token.l, token.c, token.h),
    ));
    let channels = [exact.red, exact.green, exact.blue];
    let [red, green, blue] = channels.map(|channel| channel.clamp(0.0, 1.0));
    let encoded = Srgb::<f64>::from_linear(LinSrgb::<f64>::new(red, green, blue));
    let srgb = Srgb::<f64>::new(
        (encoded.red * 255.0).round() / 255.0,
        (encoded.green * 255.0).round() / 255.0,
        (encoded.blue * 255.0).round() / 255.0,
    );
    Shown {
        srgb,
        lin: srgb.into_linear(),
        inside: channels
            .iter()
            .all(|channel| (-GAMUT..=1.0 + GAMUT).contains(channel)),
    }
}

fn hex(srgb: Srgb<f64>) -> String {
    [srgb.red, srgb.green, srgb.blue]
        .iter()
        .map(|channel| format!("{:02x}", (channel * 255.0).round() as u8))
        .collect()
}

fn apca(text: Srgb<f64>, ground: Srgb<f64>) -> f64 {
    let luminance = |colour: Srgb<f64>| {
        let y = 0.2126729 * colour.red.powf(2.4)
            + 0.7151522 * colour.green.powf(2.4)
            + 0.072175 * colour.blue.powf(2.4);
        if y > 0.022 {
            y
        } else {
            y + (0.022 - y).powf(1.414)
        }
    };
    let (t, g) = (luminance(text), luminance(ground));
    let normal = g > t;
    let sapc = if normal {
        (g.powf(0.56) - t.powf(0.57)) * 1.14
    } else {
        (g.powf(0.65) - t.powf(0.62)) * 1.14
    };
    match ((g - t).abs() < 0.0005, normal) {
        (true, _) => 0.0,
        (false, true) if sapc < 0.1 => 0.0,
        (false, true) => (sapc - 0.027) * 100.0,
        (false, false) if sapc > -0.1 => 0.0,
        (false, false) => (sapc + 0.027) * 100.0,
    }
}

fn seen(vision: Vision, colour: Shown) -> Oklab<f64> {
    let lin = colour.lin;
    let simulated = match vision {
        Vision::Normal => lin,
        Vision::Deficient(matrix) => {
            let [red, green, blue] = matrix.map(|[r, g, b]| {
                (r * lin.red + g * lin.green + b * lin.blue).clamp(0.0, 1.0)
            });
            LinSrgb::<f64>::new(red, green, blue)
        }
        Vision::Greyscale => {
            let y = colour.srgb.relative_luminance().luma;
            LinSrgb::<f64>::new(y, y, y)
        }
    };
    Oklab::<f64>::from_color_unclamped(simulated)
}

fn upsilon(colour: Shown) -> f64 {
    let xyz = Xyz::<D65, f64>::from_color_unclamped(colour.lin);
    9.0 * xyz.y / (xyz.x + 15.0 * xyz.y + 3.0 * xyz.z)
}

fn painted(property: &str) -> Option<Use> {
    let marked = [
        "border",
        "outline",
        "text-decoration",
        "text-emphasis",
        "column-rule",
        "scrollbar",
    ]
    .iter()
    .any(|prefix| property.starts_with(prefix))
        && !["radius", "collapse", "spacing", "image"]
            .iter()
            .any(|part| property.contains(part));
    match property {
        "color" | "-webkit-text-stroke" | "-webkit-text-stroke-color" | "-webkit-text-fill-color" => {
            Some(Use::Text)
        }
        "background" | "background-color" | "background-image" => Some(Use::Ground),
        "box-shadow" | "text-shadow" | "caret-color" | "accent-color" | "fill" | "stroke"
        | "flood-color" | "lighting-color" | "stop-color" => Some(Use::Mark),
        _ if marked => Some(Use::Mark),
        _ => None,
    }
}

fn words(value: &str) -> Vec<String> {
    value
        .replace('(', "( ")
        .split(|c: char| c.is_whitespace() || c == ',' || c == ')')
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn strange(said: &str, keywords: Keywords, names: &BTreeSet<String>) -> Option<String> {
    let lower = said.to_lowercase();
    let numeric = said.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '+' | '!' | '"'))
        || (said.starts_with('-') && !said.starts_with("--"));
    match said.strip_prefix("--") {
        Some(name) if names.contains(name) => None,
        Some(name) => Some(format!("--{name} is no colour token")),
        None if FUNCTIONS.contains(&lower.as_str()) || numeric => None,
        None if KEYWORDS.contains(&lower.as_str())
            || (matches!(keywords, Keywords::Forced) && SYSTEM.contains(&lower.as_str())) =>
        {
            None
        }
        None => Some(format!("{said} states a colour that is no token")),
    }
}

fn declared(
    rule: &Rule,
    property: &str,
    value: &str,
    names: &BTreeSet<String>,
) -> (Vec<(String, Use)>, Vec<String>) {
    let place = format!("{} {{ {property}: {value} }}", rule.selector);
    let keywords = if rule.context.contains("forced-colors") {
        Keywords::Forced
    } else {
        Keywords::Author
    };
    let said = words(value);
    let tokens: Vec<String> = said
        .iter()
        .filter_map(|part| part.strip_prefix("--"))
        .filter(|name| names.contains(*name))
        .map(str::to_owned)
        .collect();
    match (property.starts_with("--"), painted(property)) {
        (true, _) => (
            Vec::new(),
            tokens
                .iter()
                .map(|name| {
                    format!("{place}: a custom property holds --{name}; draw with the token itself")
                })
                .collect(),
        ),
        (false, None) => (
            Vec::new(),
            tokens
                .iter()
                .map(|name| format!("{place}: --{name} in a property that colour does not read"))
                .collect(),
        ),
        (false, Some(kind)) => (
            tokens.iter().map(|name| (name.clone(), kind)).collect(),
            said.iter()
                .filter_map(|part| strange(part, keywords, names))
                .map(|why| format!("{place}: {why}"))
                .collect(),
        ),
    }
}

fn forced(rule: &Rule) -> Option<String> {
    let stated = rule.selector.split('.').skip(1).any(|part| {
        let class = part
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .next()
            .unwrap_or_default();
        STATES.contains(&class)
    });
    let lost = rule.declarations.iter().any(|(property, value)| {
        (property == "box-shadow" && value != "none") || value.contains("gradient(")
    });
    let kept = rule.declarations.iter().any(|(property, value)| {
        let drawn = ["outline", "border", "text-decoration"]
            .iter()
            .any(|prefix| property.starts_with(prefix))
            && !property.contains("radius")
            && !property.contains("offset");
        (drawn || property == "font-weight" || property == "content")
            && value != "none"
            && value != "0"
    });
    (stated && lost && !kept && !rule.context.contains("forced-colors")).then(|| {
        format!(
            "rule 21: {} draws a state with a box-shadow or a gradient alone, which forced \
             colours remove; draw it with an outline or a border as well",
            rule.selector
        )
    })
}

fn timed(rule: &Rule) -> Vec<String> {
    rule.declarations
        .iter()
        .flat_map(|(property, value)| {
            words(value)
                .into_iter()
                .filter_map(|part| {
                    part.strip_suffix("ms")
                        .and_then(|number| number.parse::<f64>().ok())
                        .or_else(|| {
                            part.strip_suffix('s')
                                .and_then(|number| number.parse::<f64>().ok())
                                .map(|seconds| seconds * 1000.0)
                        })
                })
                .filter(|ms| *ms > 0.0 && !(100.0..=300.0).contains(ms))
                .map(move |ms| {
                    format!(
                        "rule 27: {} {{ {property}: {value} }} lasts {ms} ms, outside 100 to 300 ms",
                        rule.selector
                    )
                })
                .collect::<Vec<String>>()
        })
        .collect()
}

fn repeated(rule: &Rule) -> Vec<String> {
    rule.declarations
        .iter()
        .filter(|(property, value)| {
            value.contains("infinite")
                || (property == "animation-iteration-count" && value != "1")
                || (property == "animation"
                    && split(value, ' ')
                        .iter()
                        .any(|part| part.parse::<f64>().is_ok() && *part != "1"))
        })
        .map(|(property, value)| {
            format!(
                "rule 28: {} {{ {property}: {value} }} repeats; play each change once",
                rule.selector
            )
        })
        .collect()
}

fn translucent(rule: &Rule) -> Vec<String> {
    rule.declarations
        .iter()
        .filter(|(property, value)| {
            property == "opacity"
                && !matches!(value.trim_end_matches("!important").trim(), "0" | "1")
        })
        .map(|(property, value)| {
            format!(
                "{} {{ {property}: {value} }}: an opacity other than 0 or 1 draws a colour that \
                 no token states; draw with a token",
                rule.selector
            )
        })
        .collect()
}

fn structure(palettes: &[BTreeMap<String, Token>], names: &BTreeSet<String>) -> Vec<String> {
    let unnamed = names
        .iter()
        .filter(|name| role(name).is_none())
        .map(|name| format!("--{name} has no role in colour/src/main.rs; give it one"));
    let undefined = ROLES
        .iter()
        .filter(|(name, _)| !names.contains(*name))
        .map(|(name, _)| format!("--{name} has a role and no value in the tokens' sheet"));
    let uneven = names.iter().filter_map(|name| {
        let values: Vec<Token> = palettes
            .iter()
            .filter_map(|held| held.get(name).copied())
            .collect();
        let first = values.first()?;
        let chromatic = values.iter().any(|token| token.c > 0.0);
        let partial = values.len() < palettes.len();
        let turned = chromatic
            && values
                .iter()
                .any(|token| token.c <= 0.0 || (token.h - first.h).abs() > 1e-9);
        let coloured = chromatic && role(name) == Some(Role::Ground);
        match (partial, turned, coloured) {
            (true, ..) => Some(format!("rule 18: --{name} has no value in every theme")),
            (_, true, _) => Some(format!(
                "rule 18: --{name} changes its hue, or its having one, between themes"
            )),
            (_, _, true) => Some(format!("rule 3: --{name} is a ground with chroma")),
            _ => None,
        }
    });
    let outside = palettes.iter().zip(VARIANTS).flat_map(|(held, variant)| {
        held.iter()
            .filter(|(_, token)| !shown(**token).inside)
            .map(move |(name, _)| {
                format!(
                    "rule 4: --{name} in the theme {} lies outside sRGB; lower its chroma",
                    variant.name
                )
            })
    });
    unnamed
        .chain(undefined)
        .chain(uneven)
        .chain(outside)
        .collect()
}

fn table(head: &[&str], rows: &[Vec<String>]) -> String {
    std::iter::once(format!("| {} |\n", head.join(" | ")))
        .chain(std::iter::once(format!("|{}\n", "---|".repeat(head.len()))))
        .chain(rows.iter().map(|row| format!("| {} |\n", row.join(" | "))))
        .collect()
}

fn run(args: &[String]) -> Result<(String, Vec<String>), String> {
    let (tokens, sheets) = match args {
        [tokens, sheets @ ..] if !sheets.is_empty() => (tokens, sheets),
        _ => return Err(USAGE.to_owned()),
    };
    let read = |path: &String| -> Result<Vec<Rule>, String> {
        std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| rules(&text))
            .map_err(|e| format!("{path}: {e}"))
    };
    let defined = read(tokens)?;
    let drawn: Vec<Rule> = sheets
        .iter()
        .map(read)
        .collect::<Result<Vec<Vec<Rule>>, String>>()?
        .into_iter()
        .flatten()
        .collect();
    let palettes = VARIANTS
        .iter()
        .map(|variant| themed(&defined, *variant))
        .collect::<Result<Vec<BTreeMap<String, Token>>, String>>()?;
    let names: BTreeSet<String> = palettes
        .iter()
        .flat_map(|held| held.keys().cloned())
        .collect();
    let known = &names;
    let painting: Vec<&Rule> = defined
        .iter()
        .filter(|rule| rule.selector != ":root")
        .chain(&drawn)
        .collect();
    let (uses, misused) = painting
        .iter()
        .flat_map(|rule| {
            rule.declarations
                .iter()
                .map(move |(property, value)| declared(rule, property, value, known))
        })
        .fold(
            (BTreeSet::new(), Vec::new()),
            |(uses, misses): (BTreeSet<(String, Use)>, Vec<String>), (more, wrong)| {
                (uses.into_iter().chain(more).collect(), [misses, wrong].concat())
            },
        );
    let shown_in: Vec<BTreeMap<String, Shown>> = palettes
        .iter()
        .map(|held| {
            held.iter()
                .map(|(name, token)| (name.clone(), shown(*token)))
                .collect()
        })
        .collect();
    let cell = |at: usize, name: &str| -> Option<Shown> {
        shown_in.get(at).and_then(|held| held.get(name)).copied()
    };
    let ordered = |wanted: fn(Use) -> bool| -> Vec<(&'static str, Role)> {
        ROLES
            .iter()
            .copied()
            .filter(|(name, _)| uses.iter().any(|(used, how)| used == name && wanted(*how)))
            .collect()
    };
    let fronts = ordered(|how| how != Use::Ground);
    let grounds = ordered(|how| how == Use::Ground);
    let unpermitted: Vec<String> = uses
        .iter()
        .filter(|(name, how)| {
            role(name).is_none_or(|held| matches!(permission(held, *how), Permission::Refused))
        })
        .map(|(name, how)| {
            format!(
                "--{name} draws {} in a sheet, which its role, {}, does not allow",
                match how {
                    Use::Text => "text",
                    Use::Mark => "a mark",
                    Use::Ground => "a ground",
                },
                role(name).map_or("none", word)
            )
        })
        .collect();
    let measured = |front: &str, ground: &str| -> Vec<Option<(f64, f64)>> {
        (0..VARIANTS.len())
            .map(|at| {
                cell(at, front).zip(cell(at, ground)).map(|(one, other)| {
                    (
                        one.srgb.relative_contrast(other.srgb),
                        apca(one.srgb, other.srgb),
                    )
                })
            })
            .collect()
    };
    let contrasts: Vec<(Vec<String>, Vec<String>)> = fronts
        .iter()
        .flat_map(|front| grounds.iter().map(move |ground| (*front, *ground)))
        .map(|((front, kind), (ground, _))| {
            let figures = measured(front, ground);
            let row: Vec<String> = std::iter::once(format!("`--{front}` on `--{ground}`"))
                .chain(figures.iter().map(|figure| {
                    figure.map_or_else(String::new, |(ratio, lc)| {
                        format!("{ratio:.2}, Lc {lc:.1}")
                    })
                }))
                .chain(std::iter::once(needed(kind)))
                .collect();
            let missed: Vec<String> = VARIANTS
                .iter()
                .zip(&figures)
                .filter_map(|(variant, figure)| {
                    let (ratio, lc) = (*figure)?;
                    let (ratio_least, lc_least) = least(kind, variant.contrast)?;
                    (ratio < ratio_least || lc.abs() < lc_least).then(|| {
                        format!(
                            "rules 1 and 2: --{front} on --{ground} in the theme {} has \
                             {ratio:.2} and Lc {lc:.1}, under {ratio_least} and Lc {lc_least}",
                            variant.name
                        )
                    })
                })
                .collect();
            (row, missed)
        })
        .collect();
    let states: Vec<&'static str> = fronts
        .iter()
        .filter(|(_, kind)| matches!(kind, Role::Text | Role::Faint | Role::Code | Role::Mark))
        .map(|(name, _)| *name)
        .collect();
    let couples: Vec<(&'static str, &'static str)> = states
        .iter()
        .enumerate()
        .flat_map(|(at, one)| {
            states
                .iter()
                .skip(at + 1)
                .map(move |other| (*one, *other))
        })
        .collect();
    let closest = |vision: Vision, at: usize| -> Option<(f64, &'static str, &'static str)> {
        couples
            .iter()
            .filter_map(|(one, other)| {
                cell(at, one).zip(cell(at, other)).map(|(a, b)| {
                    (seen(vision, a).distance(seen(vision, b)), *one, *other)
                })
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
    };
    let vision_rows: Vec<Vec<String>> = VISIONS
        .iter()
        .map(|(label, vision)| {
            std::iter::once((*label).to_owned())
                .chain((0..VARIANTS.len()).map(|at| {
                    closest(*vision, at).map_or_else(String::new, |(distance, one, other)| {
                        format!("`--{one}` and `--{other}`, {distance:.3}")
                    })
                }))
                .collect()
        })
        .collect();
    let unnoticed: Vec<String> = (0..VARIANTS.len())
        .filter_map(|at| {
            closest(Vision::Normal, at)
                .filter(|(distance, ..)| *distance < NOTICED)
                .map(|(distance, one, other)| {
                    format!(
                        "--{one} and --{other} in the theme {} differ by {distance:.3} in Oklab, \
                         under the 0.02 that CSS Color 4 takes as just noticeable",
                        theme(at)
                    )
                })
        })
        .collect();
    let chromatic: Vec<&'static str> = fronts
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| {
            palettes
                .iter()
                .any(|held| held.get(*name).is_some_and(|token| token.c > 0.0))
        })
        .collect();
    let upsilons = |name: &str, at: usize| cell(at, name).map(upsilon);
    let hue_rows: Vec<Vec<String>> = chromatic
        .iter()
        .map(|name| {
            let hue = palettes
                .first()
                .and_then(|held| held.get(*name))
                .map_or(0.0, |token| token.h);
            let figure = |at: usize| {
                upsilons(name, at).map_or_else(String::new, |value| format!("{value:.3}"))
            };
            vec![
                format!("`--{name}`"),
                format!("{hue}°"),
                figure(1),
                figure(3),
            ]
        })
        .collect();
    let blue: Vec<String> = chromatic
        .iter()
        .flat_map(|name| [1, 3].map(|at| (*name, at)))
        .filter_map(|(name, at)| {
            upsilons(name, at).filter(|value| *value < 0.2).map(|value| {
                format!(
                    "rule 9: --{name} in the theme {} has a v′ of {value:.3}, under 0.2",
                    theme(at)
                )
            })
        })
        .collect();
    let tinted: Vec<String> = chromatic
        .iter()
        .flat_map(|name| [(0, 1), (2, 3)].map(|(light, dark)| (*name, light, dark)))
        .filter_map(|(name, light, dark)| {
            let lit = palettes.get(light)?.get(name)?;
            let unlit = palettes.get(dark)?.get(name)?;
            (unlit.l <= lit.l || unlit.c > lit.c).then(|| {
                format!(
                    "rule 20: --{name} is not lighter and less saturated in the theme {} than \
                     in the theme {}",
                    theme(dark),
                    theme(light)
                )
            })
        })
        .collect();
    let hues: BTreeSet<String> = chromatic
        .iter()
        .filter_map(|name| palettes.first()?.get(*name))
        .map(|token| token.h.to_string())
        .collect();
    let many: Vec<String> = (hues.len() > 7)
        .then(|| format!("rule 7: the sheets use {} hues, more than seven", hues.len()))
        .into_iter()
        .collect();
    let token_rows: Vec<Vec<String>> = ROLES
        .iter()
        .filter(|(name, _)| names.contains(*name))
        .map(|(name, kind)| {
            [format!("`--{name}`"), word(*kind).to_owned()]
                .into_iter()
                .chain(palettes.iter().zip(&shown_in).map(|(held, colours)| {
                    held.get(*name).zip(colours.get(*name)).map_or_else(
                        String::new,
                        |(token, colour)| {
                            format!(
                                "`oklch({} {} {})` `#{}`",
                                token.l,
                                token.c,
                                token.h,
                                hex(colour.srgb)
                            )
                        },
                    )
                }))
                .collect()
        })
        .collect();
    let contrast_rows: Vec<Vec<String>> = contrasts.iter().map(|(row, _)| row.clone()).collect();
    let printed = [
        table(
            &[
                "Token",
                "Role",
                "Light",
                "Dark",
                "Light, more contrast",
                "Dark, more contrast",
            ],
            &token_rows,
        ),
        table(
            &[
                "Token on ground",
                "Light",
                "Dark",
                "Light, more contrast",
                "Dark, more contrast",
                "Least, by rules 1 and 2",
            ],
            &contrast_rows,
        ),
        table(
            &[
                "Vision",
                "Light",
                "Dark",
                "Light, more contrast",
                "Dark, more contrast",
            ],
            &vision_rows,
        ),
        table(
            &[
                "Hue",
                "OKLCH hue",
                "v′, dark",
                "v′, dark with more contrast",
            ],
            &hue_rows,
        ),
    ]
    .join("\n");
    let sheeted: Vec<String> = painting
        .iter()
        .flat_map(|rule| {
            timed(rule)
                .into_iter()
                .chain(repeated(rule))
                .chain(translucent(rule))
                .chain(forced(rule))
        })
        .collect();
    let misses = [
        structure(&palettes, &names),
        misused,
        unpermitted,
        contrasts
            .into_iter()
            .flat_map(|(_, missed)| missed)
            .collect(),
        unnoticed,
        blue,
        tinted,
        many,
        sheeted,
    ]
    .concat();
    Ok((printed, misses))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok((printed, misses)) => {
            print!("{printed}");
            misses
                .iter()
                .for_each(|miss| eprintln!("colour: {miss}"));
            if misses.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("colour: {e}");
            ExitCode::FAILURE
        }
    }
}
