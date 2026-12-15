use crate::camera::{self, Camera, Flight, MOVE};
use crate::dom::{
    Done, Rect, all, animate, body, classed, data, fetched, find, now, one, rect, report, room,
    span, styled,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Animation, Element, HtmlElement, HtmlInputElement, Node, Url};

const EASE: &str = "cubic-bezier(.62, 0, .22, 1)";
const FADE: &str = r#"[{"opacity":0},{"opacity":1}]"#;
const LEAVE: f64 = 350.0;
const SWAPPED: [&str; 9] = [
    "header .brand",
    "header .stores",
    "header .themes",
    "header .tabs",
    "header .named-views",
    ".tiles",
    ".trail",
    ".inspector",
    ".strip",
];
const TOUCHED: [&str; 4] = ["header .named-views", ".tiles", ".inspector", ".scrub .at"];

#[derive(Clone, Copy, Debug)]
pub enum Entry {
    Push,
    Replace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Playing {
    Paused,
    Playing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Peek {
    pub text: String,
    pub left: f64,
    pub top: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Drag {
    pub start: Camera,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy)]
pub struct State {
    pub camera: RwSignal<Camera>,
    pub flight: RwSignal<u32>,
    pub peek: RwSignal<Option<Peek>>,
    pub drag: RwSignal<Option<Drag>>,
    pub pick: RwSignal<String>,
    pub spread: RwSignal<String>,
    pub closing: RwSignal<Option<TimeoutHandle>>,
    pub drawn: RwSignal<String>,
    pub drawing: RwSignal<String>,
    pub playing: RwSignal<Playing>,
    pub aimed: RwSignal<String>,
}

pub fn stage() -> Result<(Element, Element), JsValue> {
    let canvas = find(&body()?, ".canvas")?;
    let plane = find(&canvas, ".plane")?;
    Ok((canvas, plane))
}

fn boxes(plane: &Element) -> Vec<Rect> {
    all(plane, ".spot").iter().map(rect).collect()
}

pub fn whole(canvas: &Element, plane: &Element) -> Camera {
    let size = rect(plane);
    camera::whole(&boxes(plane), (size.w, size.h), room(canvas))
}

pub fn aim(state: State, canvas: &Element, plane: &Element) -> Option<Camera> {
    one(plane, ".spot.focus").map(|focus| {
        camera::over(
            &boxes(plane),
            rect(&focus),
            room(canvas),
            state.camera.get_untracked().s,
        )
    })
}

pub fn show(at: Camera) -> Done {
    let (canvas, plane) = stage()?;
    let (width, height) = room(&canvas);
    let dx = width / 2.0 - at.x * at.s;
    let dy = height / 2.0 - at.y * at.s;
    let grid = camera::grid(at.s);
    styled(
        &plane,
        "transform",
        &format!("translate({dx}px, {dy}px) scale({})", at.s),
    )?;
    styled(&plane, "--s", &camera::scale(at.s).to_string())?;
    classed(&plane, "far", (at.s < camera::FAR + 0.05).then_some(()))?;
    styled(&canvas, "background-size", &format!("{grid}px {grid}px"))?;
    styled(&canvas, "background-position", &format!("{dx}px {dy}px"))
}

fn glide(state: State, flight: Flight, start: f64, token: u32) {
    let t = if flight.duration > 0.0 {
        ((now() - start) / flight.duration).min(1.0)
    } else {
        1.0
    };
    state.camera.set(camera::along(&flight, t));
    if t < 1.0 && state.flight.get_untracked() == token {
        request_animation_frame(move || glide(state, flight, start, token));
    }
}

pub fn fly(state: State, canvas: &Element, to: Camera) {
    let token = state.flight.get_untracked().wrapping_add(1);
    let planned = camera::flight(state.camera.get_untracked(), to, room(canvas));
    let flight = Flight {
        duration: span(planned.duration),
        ..planned
    };
    let start = now();
    state.flight.set(token);
    request_animation_frame(move || glide(state, flight, start, token));
}

fn appear(node: &Element, delay: f64) -> Done {
    animate(
        node,
        r#"[{"opacity":0,"transform":"scale(.8)"},{"opacity":1,"transform":"scale(1)"}]"#,
        &format!(
            r#"{{"duration":{},"delay":{},"easing":"{EASE}","fill":"backwards"}}"#,
            span(600.0),
            span(delay)
        ),
    )
    .map(|_| ())
}

fn fade(node: &Element, delay: f64) -> Done {
    animate(
        node,
        FADE,
        &format!(
            r#"{{"duration":{},"delay":{},"fill":"backwards"}}"#,
            span(500.0),
            span(delay)
        ),
    )
    .map(|_| ())
}

fn place(at: Rect) -> String {
    format!(
        r#"{{"left":"{}px","top":"{}px","width":"{}px","height":"{}px"}}"#,
        at.x, at.y, at.w, at.h
    )
}

fn vanish(plane: &Element, ghost: Element, from: Rect) -> Done {
    [
        ("left", from.x),
        ("top", from.y),
        ("width", from.w),
        ("height", from.h),
    ]
    .iter()
    .try_for_each(|(name, value)| styled(&ghost, name, &format!("{value}px")))?;
    styled(&ghost, "pointer-events", "none")?;
    ghost.class_list().add_1("ghost")?;
    plane.append_child(&ghost)?;
    let gone = animate(
        &ghost,
        r#"[{"opacity":1,"transform":"scale(1)"},{"opacity":0,"transform":"scale(.85)"}]"#,
        &format!(
            r#"{{"duration":{},"easing":"{EASE}","fill":"forwards"}}"#,
            span(LEAVE)
        ),
    )?
    .finished()?;
    spawn_local(async move {
        report(JsFuture::from(gone).await.map(|_| ghost.remove()));
    });
    Ok(())
}

fn swap(page: &Element, next: &Element, selector: &str) -> Done {
    match (one(page, selector), one(next, selector)) {
        (Some(now), Some(then)) => now.replace_with_with_node_1(&document().adopt_node(&then)?),
        _ => Ok(()),
    }
}

fn adopted(from: &Element) -> Result<js_sys::Array, JsValue> {
    let nodes = from.child_nodes();
    let children: Vec<Node> = (0..nodes.length())
        .filter_map(|index| nodes.item(index))
        .collect();
    children
        .iter()
        .map(|child| document().adopt_node(child))
        .collect()
}

fn range() -> Option<HtmlInputElement> {
    body()
        .ok()
        .and_then(|page| one(&page, ".scrub input"))
        .and_then(|slider| slider.dyn_into().ok())
}

fn number(text: &str) -> f64 {
    text.parse().unwrap_or(0.0)
}

fn address(at: &str) -> Result<String, JsValue> {
    let url = Url::new(&window().location().href()?)?;
    url.search_params().set("at", at);
    Ok(format!("{}{}", url.pathname(), url.search()))
}

fn played(state: State) -> Done {
    body()
        .ok()
        .and_then(|page| one(&page, ".scrub .play"))
        .map_or(Ok(()), |play| {
            let (on, words) = match state.playing.get_untracked() {
                Playing::Playing => ("1", "❚❚ pause"),
                Playing::Paused => ("", "▶ play"),
            };
            play.set_text_content(Some(words));
            play.set_attribute("data-on", on)
        })
}

pub fn stop(state: State) -> Done {
    state.playing.set(Playing::Paused);
    played(state)
}

fn wire(line: &Element) -> String {
    format!("{} {}", data(line, "a"), data(line, "b"))
}

pub fn pick(state: State) -> Done {
    let page = body()?;
    let plane = find(&page, ".plane")?;
    let set = state.pick.get_untracked();
    let chosen = (!set.is_empty()).then_some(());
    let spots = all(&plane, ".spot");
    let lines = all(&plane, ".line");
    classed(&plane, "picking", chosen)?;
    spots.iter().try_for_each(|spot| {
        classed(
            spot,
            "picked",
            chosen.filter(|()| data(spot, "sets").split(' ').any(|other| other == set)),
        )
    })?;
    let lit: BTreeSet<String> = all(&plane, ".spot.picked")
        .iter()
        .map(|spot| data(spot, "key"))
        .collect();
    lines.iter().try_for_each(|line| {
        let ends = [
            lit.contains(&data(line, "a")),
            lit.contains(&data(line, "b")),
        ];
        let refuting = line.class_list().contains("contradiction") && (ends[0] || ends[1]);
        classed(
            line,
            "lit",
            ((ends[0] && ends[1]) || refuting).then_some(()),
        )
    })?;
    let near: BTreeSet<String> = lines
        .iter()
        .filter(|line| line.class_list().contains("lit"))
        .flat_map(|line| [data(line, "a"), data(line, "b")])
        .collect();
    spots.iter().try_for_each(|spot| {
        let key = data(spot, "key");
        classed(
            spot,
            "near",
            (near.contains(&key) && !lit.contains(&key)).then_some(()),
        )
    })?;
    all(&page, ".tile").iter().try_for_each(|tile| {
        classed(
            tile,
            "picked",
            chosen.filter(|()| tile.class_list().contains(&set)),
        )
    })
}

pub fn spread(state: State, plane: &Element) -> Result<BTreeSet<String>, JsValue> {
    let keys: BTreeSet<String> = one(
        plane,
        &format!(
            ".bundle[data-key=\"{}\"]",
            web_sys::css::escape(&state.spread.get_untracked())
        ),
    )
    .map(|bundle| {
        [data(&bundle, "key")]
            .into_iter()
            .chain(data(&bundle, "members").split(' ').map(str::to_owned))
            .collect()
    })
    .unwrap_or_default();
    all(plane, ".bundle, .bundled, .tie")
        .iter()
        .try_for_each(|node| {
            classed(
                node,
                "spread",
                (keys.contains(&data(node, "key")) || keys.contains(&data(node, "bundle")))
                    .then_some(()),
            )
        })?;
    Ok(keys)
}

pub fn light(key: &str) -> Done {
    let (_, plane) = stage()?;
    all(&plane, ".beacon")
        .iter()
        .try_for_each(|node| node.class_list().remove_1("beacon"))?;
    all(
        &plane,
        &format!("[data-key=\"{}\"]", web_sys::css::escape(key)),
    )
    .iter()
    .try_for_each(|node| node.class_list().add_1("beacon"))?;
    one(&plane, ".lines").map_or(Ok(()), |wires| {
        classed(&wires, "hovering", (!key.is_empty()).then_some(()))?;
        all(&wires, ".line").iter().try_for_each(|line| {
            classed(
                line,
                "lit",
                (data(line, "a") == key || data(line, "b") == key).then_some(()),
            )
        })
    })
}

pub fn scrubbing(state: State) -> Done {
    range().map_or(Ok(()), |slider| {
        state.drawn.set(slider.value());
        state.drawing.set(slider.value());
        pick(state)
    })
}

async fn visit(state: State, url: &str, entry: Entry) -> Done {
    let (next, fresh_page) = fetched(url).await?;
    let page = body()?;
    let canvas = find(&page, ".canvas")?;
    let (Some(plane), Some(fresh)) = (one(&canvas, ".plane"), one(&fresh_page, ".plane")) else {
        return window().location().assign(url);
    };
    document()
        .get_animations()
        .iter()
        .filter_map(|animation| animation.dyn_into::<Animation>().ok())
        .filter(|animation| {
            animation
                .effect()
                .and_then(|effect| effect.get_computed_timing().get_end_time())
                .is_some_and(f64::is_finite)
        })
        .try_for_each(|animation| animation.finish())?;
    all(&plane, ".ghost").iter().for_each(Element::remove);
    let was: BTreeMap<String, (Element, Rect)> = all(&plane, ".spot")
        .into_iter()
        .map(|node| (data(&node, "key"), (node.clone(), rect(&node))))
        .collect();
    let drawn: BTreeSet<String> = all(&plane, ".line").iter().map(wire).collect();
    SWAPPED
        .iter()
        .try_for_each(|selector| swap(&page, &fresh_page, selector))?;
    played(state)?;
    page.set_class_name(&fresh_page.class_name());
    document().set_title(&next.title());
    page.set_attribute("data-last", &data(&fresh_page, "last"))?;
    if let Some(sized) = fresh.dyn_ref::<HtmlElement>() {
        ["width", "height"]
            .iter()
            .try_for_each(|name| styled(&plane, name, &sized.style().get_property_value(name)?))?;
    }
    plane.replace_children_with_node(&adopted(&fresh)?);
    state.spread.set(String::new());
    let history = window().history()?;
    match entry {
        Entry::Push => history.push_state_with_url(&JsValue::NULL, "", Some(url)),
        Entry::Replace => history.replace_state_with_url(&JsValue::NULL, "", Some(url)),
    }?;
    let arrived = all(&plane, ".spot");
    let keys: BTreeSet<String> = arrived.iter().map(|node| data(node, "key")).collect();
    let moved = |node: &Element| {
        was.get(&data(node, "key"))
            .map(|(_, from)| *from)
            .filter(|from| *from != rect(node))
    };
    let leave = if was.keys().all(|key| keys.contains(key)) {
        0.0
    } else {
        LEAVE
    };
    let enter = leave
        + if arrived.iter().any(|node| moved(node).is_some()) {
            MOVE
        } else {
            0.0
        };
    arrived
        .iter()
        .try_for_each(|node| match (was.get(&data(node, "key")), moved(node)) {
            (None, _) => appear(node, enter),
            (Some(_), Some(from)) => animate(
                node,
                &format!("[{},{}]", place(from), place(rect(node))),
                &format!(
                    r#"{{"duration":{},"delay":{},"easing":"{EASE}","fill":"backwards"}}"#,
                    span(MOVE),
                    span(leave)
                ),
            )
            .map(|_| ()),
            (Some(_), None) => Ok(()),
        })?;
    was.iter()
        .filter(|(key, _)| !keys.contains(*key))
        .try_for_each(|(_, (node, from))| vanish(&plane, node.clone(), *from))?;
    let fresher: Vec<Element> = all(&plane, ".line")
        .into_iter()
        .filter(|line| !drawn.contains(&wire(line)))
        .collect();
    if fresher.len() > 120 {
        one(&plane, ".lines").map_or(Ok(()), |lines| fade(&lines, enter))?;
    } else {
        fresher.iter().try_for_each(|line| fade(line, enter))?;
    }
    scrubbing(state)?;
    crate::page::fill().await
}

pub async fn go(state: State, url: String, entry: Entry) {
    if visit(state, &url, entry).await.is_err() {
        report(window().location().assign(&url));
    }
}

async fn retouch(state: State, url: &str, at: String) -> Done {
    let (next, fresh_page) = fetched(url).await?;
    let page = body()?;
    let plane = find(&page, ".plane")?;
    let keyed: BTreeMap<String, Element> = all(&plane, ".spot, .line")
        .into_iter()
        .map(|node| (data(&node, "key"), node))
        .collect();
    all(&fresh_page, ".plane .spot, .plane .line")
        .iter()
        .try_for_each(|fresh| {
            keyed
                .get(&data(fresh, "key"))
                .map_or(Ok::<(), JsValue>(()), |old| {
                    old.set_attribute("class", &fresh.get_attribute("class").unwrap_or_default())?;
                    fresh
                        .get_attribute("data-sets")
                        .map_or(Ok(()), |sets| old.set_attribute("data-sets", &sets))?;
                    if ["bundle", "claim"]
                        .iter()
                        .any(|held| fresh.class_list().contains(held))
                    {
                        old.replace_children_with_node(&adopted(fresh)?);
                    }
                    Ok(())
                })
        })?;
    spread(state, &plane)?;
    TOUCHED
        .iter()
        .try_for_each(|selector| swap(&page, &fresh_page, selector))?;
    pick(state)?;
    document().set_title(&next.title());
    window()
        .history()?
        .replace_state_with_url(&JsValue::NULL, "", Some(url))?;
    state.drawn.set(at);
    crate::page::fill().await?;
    set_timeout(
        move || report(advance(state)),
        Duration::from_secs_f64(span(150.0) / 1000.0),
    );
    sync(state)
}

pub fn sync(state: State) -> Done {
    let drawn = state.drawn.get_untracked();
    let at = range().map_or_else(|| drawn.clone(), |slider| slider.value());
    if state.drawing.get_untracked() == drawn && at != drawn {
        let url = address(&at)?;
        state.drawing.set(at.clone());
        spawn_local(async move {
            if retouch(state, &url, at).await.is_err() {
                report(window().location().assign(&url));
            }
        });
    }
    Ok(())
}

fn advance(state: State) -> Done {
    match range() {
        Some(slider)
            if state.playing.get_untracked() == Playing::Playing
                && slider.value() == state.drawn.get_untracked() =>
        {
            let (value, low, high) = (
                number(&slider.value()),
                number(&slider.min()),
                number(&slider.max()),
            );
            if value < high {
                let stride = ((high - low) / 240.0).round().max(1.0);
                slider.set_value(&high.min(value + stride).to_string());
                sync(state)
            } else {
                stop(state)
            }
        }
        _ => Ok(()),
    }
}

pub fn toggle(state: State) -> Done {
    match (state.playing.get_untracked(), range()) {
        (Playing::Playing, _) => stop(state),
        (Playing::Paused, Some(slider)) => {
            if slider.value() == slider.max() {
                slider.set_value(&slider.min());
            }
            state.playing.set(Playing::Playing);
            played(state)?;
            sync(state)?;
            advance(state)
        }
        (Playing::Paused, None) => Ok(()),
    }
}

pub fn step(state: State, by: f64) -> Done {
    stop(state)?;
    range().map_or(Ok(()), |slider| {
        slider.set_value(
            &camera::clamp(
                number(&slider.min()),
                number(&slider.max()),
                number(&slider.value()) + by,
            )
            .to_string(),
        );
        sync(state)
    })
}

pub fn seek(state: State, at: &str) -> Done {
    stop(state)?;
    range().map_or(Ok(()), |slider| {
        slider.set_value(at);
        sync(state)
    })
}

pub fn behind() -> Option<String> {
    range()
        .filter(|slider| slider.value() != slider.max())
        .map(|slider| slider.value())
}
