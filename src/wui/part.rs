use super::{Word, line};
use leptos::prelude::*;
use praxis_core::View;

pub fn visible(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\n' | '\t' => c,
            c if c < ' ' => char::from_u32(0x2400 + u32::from(c)).unwrap_or(c),
            c => c,
        })
        .collect()
}

pub fn said(read: &View, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || format!("machine {}", crate::abbrev(id)),
        |entry| {
            let shape = visible(&line(read, id));
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => shape,
                (false, Some(conclusion)) => {
                    format!("{shape}: {}", visible(&line(read, conclusion)))
                }
                (false, None) => format!("{shape}: not all true"),
            }
        },
    )
}

const MARKS: [(&str, &str); 16] = [
    ("✓", "check"),
    ("✗", "x"),
    ("○", "circle"),
    ("◉", "radio-button"),
    ("⊘", "prohibit"),
    ("◐", "circle-half"),
    ("±", "plus-minus"),
    ("⧗", "hourglass"),
    ("↻", "arrow-clockwise"),
    ("✎", "pencil-simple"),
    ("→", "arrow-right"),
    ("▶", "play"),
    ("❚❚", "pause"),
    ("▸", "caret-right"),
    ("◌", "circle-dashed"),
    ("…", "dots-three"),
];

pub fn mark(icon: &str) -> AnyView {
    let drawn = MARKS
        .iter()
        .find(|(character, _)| *character == icon)
        .map_or_else(
            || icon.to_owned().into_any(),
            |(_, name)| {
                view! {
                    <svg viewBox="0 0 256 256" aria-hidden="true">
                        <use href=format!("#mark-{name}")/>
                    </svg>
                }
                .into_any()
            },
        );
    view! { <i>{drawn}</i> }.into_any()
}

pub fn badge((set, icon, words): Word) -> AnyView {
    view! { <span class=format!("badge {set}")>{mark(icon)}{words}</span> }.into_any()
}

#[derive(Clone)]
pub struct Still {
    pub found: std::sync::mpsc::Sender<String>,
    pub label: String,
    pub stores: std::sync::Arc<Vec<(String, String)>>,
    pub shelf: String,
    pub shift: String,
    pub first: String,
    pub positions: Positions,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Positions {
    Each,
    End,
}

#[derive(Clone)]
pub struct Up(pub String);

#[derive(Clone)]
pub struct Chosen(pub Vec<(&'static str, String)>);

pub fn chosen() -> String {
    use_context::<Chosen>()
        .map(|chosen| chosen.0)
        .unwrap_or_default()
        .iter()
        .map(|(name, value)| format!("&{name}={}", super::encode(value)))
        .collect()
}

pub fn hidden() -> Vec<AnyView> {
    use_context::<Chosen>()
        .map(|chosen| chosen.0)
        .unwrap_or_default()
        .into_iter()
        .map(|(name, value)| {
            view! { <input type="hidden" name=name value=visible(&value)/> }.into_any()
        })
        .collect()
}

pub fn safe(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || byte == b'-' {
                char::from(byte).to_string()
            } else {
                format!("_{byte:02x}")
            }
        })
        .collect()
}

pub fn asked(target: &str, name: &str) -> Option<String> {
    target
        .split_once('?')
        .map_or("", |(_, asked)| asked)
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(named, _)| *named == name)
        .map(|(_, value)| super::decode(value))
}

const SHIFTS: [&str; 4] = ["aside", "restore", "goal", "ungoal"];

const ROOTS: [&str; 1] = ["root"];

fn moved(target: &str, names: &[&'static str]) -> Vec<(&'static str, String)> {
    names
        .iter()
        .filter_map(|name| {
            asked(target, name)
                .filter(|value| !value.is_empty())
                .map(|value| (*name, value))
        })
        .collect()
}

pub fn shift(target: &str) -> String {
    let pairs: Vec<String> = moved(target, &SHIFTS)
        .iter()
        .map(|(name, value)| format!("{name}={}", super::encode(value)))
        .collect();
    if pairs.is_empty() {
        String::new()
    } else {
        format!("?{}", pairs.join("&"))
    }
}

pub fn filed(target: &str) -> (String, Vec<String>) {
    let first = use_context::<Still>().map_or_else(|| "list".to_owned(), |still| still.first);
    placed(target, &first)
}

pub fn placed(target: &str, first: &str) -> (String, Vec<String>) {
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    let view = asked(target, "view")
        .filter(|view| !view.is_empty())
        .unwrap_or_else(|| first.to_owned());
    let own = path == "/" && super::GENERIC.iter().all(|(name, _)| *name != view);
    let term = asked(target, "q")
        .filter(|term| path == "/" && view == "list" && !term.trim().is_empty());
    let at = asked(target, "at").filter(|at| {
        (own || (path == "/" && (view == "graph" || (view == first && term.is_none()))))
            && at.bytes().all(|byte| byte.is_ascii_digit())
    });
    let shifted: Vec<(&str, String)> = moved(target, &SHIFTS)
        .into_iter()
        .filter(|_| own || path.starts_with("/pane/"))
        .collect();
    let rooted: Vec<(&str, String)> = moved(target, &ROOTS)
        .into_iter()
        .filter(|_| own)
        .collect();
    let kept: Vec<String> = shifted
        .iter()
        .chain(&rooted)
        .map(|(name, value)| format!("{name}={}", super::encode(value)))
        .chain((path == "/").then(|| format!("view={}", super::encode(&view))))
        .chain(term.iter().map(|term| format!("q={}", super::encode(term))))
        .chain(at.iter().map(|at| format!("at={at}")))
        .collect();
    let request = if kept.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{}", kept.join("&"))
    };
    let folders = shifted
        .iter()
        .chain(&rooted)
        .flat_map(|(name, value)| [(*name).to_owned(), safe(value)])
        .chain((path == "/" && view != first).then(|| safe(&view)))
        .chain(
            path.split('/')
                .filter(|folder| !folder.is_empty())
                .map(|folder| safe(&super::decode(folder))),
        )
        .chain(term.iter().flat_map(|term| ["q".to_owned(), safe(term)]))
        .chain(at.iter().flat_map(|at| ["at".to_owned(), at.clone()]))
        .collect();
    (request, folders)
}

pub fn positions(target: &str, first: &str) -> Positions {
    let view = asked(target, "view")
        .filter(|view| !view.is_empty())
        .unwrap_or_else(|| first.to_owned());
    if target.split_once('?').map_or(target, |(path, _)| path) == "/"
        && (view == "graph" || view == first)
        && moved(target, &SHIFTS).is_empty()
        && moved(target, &ROOTS).is_empty()
        && asked(target, "q").is_none_or(|term| term.trim().is_empty())
    {
        Positions::Each
    } else {
        Positions::End
    }
}

pub fn written(target: &str) -> String {
    use_context::<Up>()
        .map(|up| up.0)
        .into_iter()
        .chain(filed(target).1.iter().map(|folder| format!("{folder}/")))
        .collect()
}

pub fn to(target: String) -> String {
    match (use_context::<Still>(), target.starts_with('/')) {
        (Some(still), true) => {
            let (request, _) = filed(&target);
            let path = written(&target);
            let focus = asked(&target, "focus").map(|focus| super::encode(&focus));
            let room = shift(&request);
            std::iter::once(request)
                .chain(focus.iter().map(|focus| format!("/pane/{focus}{room}")))
                .try_for_each(|request| still.found.send(request))
                .map_or_else(
                    |e| e.to_string(),
                    |()| {
                        format!(
                            "{}{}",
                            if path.is_empty() { "./" } else { &path },
                            focus.map_or_else(String::new, |focus| format!("?focus={focus}")),
                        )
                    },
                )
        }
        (Some(_), false) => target,
        (None, _) => {
            let args: String = use_context::<Chosen>()
                .map(|chosen| chosen.0)
                .unwrap_or_default()
                .iter()
                .filter(|(name, _)| asked(&target, name).is_none())
                .map(|(name, value)| format!("&{name}={}", super::encode(value)))
                .collect();
            match (args.is_empty(), target.contains('?')) {
                (true, _) => target,
                (false, true) => format!("{target}{args}"),
                (false, false) => format!("{target}?{}", args.trim_start_matches('&')),
            }
        }
    }
}

pub fn unfocused(target: String) -> String {
    let args: String = use_context::<Chosen>()
        .map(|chosen| chosen.0)
        .unwrap_or_default()
        .iter()
        .filter(|(name, _)| *name != "focus" && asked(&target, name).is_none())
        .map(|(name, value)| format!("&{name}={}", super::encode(value)))
        .collect();
    format!("{target}{args}")
}

pub fn joined(items: Vec<AnyView>, mark: &'static str) -> Vec<AnyView> {
    items
        .into_iter()
        .enumerate()
        .map(|(at, item)| {
            view! {
                {(at > 0).then_some(mark)}
                {item}
            }
            .into_any()
        })
        .collect()
}
